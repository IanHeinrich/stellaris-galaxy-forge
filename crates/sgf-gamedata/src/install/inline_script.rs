//! `inline_script` calls read as the game reads them: the script's text from
//! `common/inline_scripts`, its parameters put in, in place of the call.

use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use sgf_core::cst::{self, Node};

use crate::install::layers::Layout;
use crate::install::script::{Def, written};

/// How deep [`expand`] follows a script that calls another.
pub(crate) const MAX_DEPTH: usize = 4;

/// The scripts of `common/inline_scripts`, each read once however many calls name it.
pub(crate) struct ScriptFiles<'l> {
    layout: &'l Layout,
    held: RefCell<HashMap<String, Option<ScriptFile>>>,
}

type ScriptFile = (PathBuf, Arc<[u8]>);

impl<'l> ScriptFiles<'l> {
    pub(crate) fn new(layout: &'l Layout) -> Self {
        Self {
            layout,
            held: RefCell::default(),
        }
    }

    fn get(&self, script: &str) -> Option<ScriptFile> {
        let mut held = self.held.borrow_mut();
        if let Some(read) = held.get(script) {
            return read.clone();
        }
        let read = self.read(script);
        held.insert(script.to_owned(), read.clone());
        read
    }

    /// A script's file and text, without the byte order mark that would join the first key of
    /// the text put in place of a call.
    fn read(&self, script: &str) -> Option<ScriptFile> {
        let file = self
            .layout
            .resolve_file(&format!("common/inline_scripts/{script}.txt"))?;
        let raw = std::fs::read(&file).ok()?;
        let text = raw.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&raw);
        Some((file, text.into()))
    }
}

/// The text one `inline_script` call reads, its parameters put in.
pub(crate) struct ScriptText {
    /// Its `script`, the path under `common/inline_scripts` without `.txt`.
    pub script: String,
    pub file: PathBuf,
    pub text: Vec<u8>,
}

/// The text `call` reads: `inline_script = name`, or `inline_script = { script = name … }`
/// with each other scalar of the block a parameter. A quoted value goes in without its quotes,
/// so a parameter can carry a block of script. `None` when the install has no such script.
pub(crate) fn read(call: &Node, src: &[u8], scripts: &ScriptFiles<'_>) -> Option<ScriptText> {
    let args = call.children();
    let (script, params): (&str, Vec<(&str, Cow<str>)>) = match call.scalar_str(src) {
        Some(script) => (script, Vec::new()),
        None => (
            call.find("script", src)?.scalar_str(src)?,
            (0..args.len())
                .filter_map(|at| Some((args[at].key_str(src)?, written(args, at, src)?)))
                .filter(|(key, _)| *key != "script")
                .collect(),
        ),
    };
    let (file, raw) = scripts.get(script)?;
    Some(ScriptText {
        script: script.to_owned(),
        file,
        text: substitute(&raw, &params),
    })
}

/// `def` with every `inline_script` its block calls, at any depth, read in place of the call,
/// and the calls those scripts make in turn, [`MAX_DEPTH`] deep. `None` when it calls none the
/// install has, or when the text does not parse once the scripts are in.
pub(crate) fn expand(def: &Def, scripts: &ScriptFiles<'_>) -> Option<Def> {
    let mut replaced = 0;
    let text = splice(
        &def.node,
        &def.src,
        def.node.span().range(),
        scripts,
        1,
        &mut replaced,
    );
    if replaced == 0 {
        return None;
    }
    let node = cst::parse_script(&text, 0)
        .ok()?
        .children()
        .first()
        .cloned()?;
    Some(Def {
        node,
        src: text.into(),
        file: def.file.clone(),
        vars: Arc::clone(&def.vars),
        globals: Arc::clone(&def.globals),
    })
}

/// The root and text of a file parsed as `root` from `src`, expanded as [`expand`] does a
/// definition.
pub(crate) fn expand_file(
    root: &Node,
    src: &[u8],
    scripts: &ScriptFiles<'_>,
) -> Option<(Node, Arc<[u8]>)> {
    let mut replaced = 0;
    let text = splice(root, src, 0..src.len(), scripts, 1, &mut replaced);
    if replaced == 0 {
        return None;
    }
    Some((cst::parse_script(&text, 0).ok()?, text.into()))
}

/// `src[range]`, which `node` spans, with each call below `node` replaced by its script's
/// text, expanded in turn while `depth` is below [`MAX_DEPTH`]. `replaced` counts the calls
/// replaced.
fn splice(
    node: &Node,
    src: &[u8],
    range: std::ops::Range<usize>,
    scripts: &ScriptFiles<'_>,
    depth: usize,
    replaced: &mut usize,
) -> Vec<u8> {
    let mut calls = Vec::new();
    calls_in(node, src, &mut calls);
    let mut out = Vec::with_capacity(range.len());
    let mut from = range.start;
    for call in calls {
        let Some(script) = read(call, src, scripts) else {
            continue;
        };
        let span = call.span();
        out.extend_from_slice(&src[from..span.start]);
        out.extend(if depth < MAX_DEPTH {
            expand_text(script.text, scripts, depth + 1, replaced)
        } else {
            script.text
        });
        *replaced += 1;
        from = span.end;
    }
    out.extend_from_slice(&src[from..range.end]);
    out
}

/// A script's `text` with the calls it makes expanded; as it is when it does not parse.
fn expand_text(
    text: Vec<u8>,
    scripts: &ScriptFiles<'_>,
    depth: usize,
    replaced: &mut usize,
) -> Vec<u8> {
    let Ok(root) = cst::parse_script(&text, 0) else {
        return text;
    };
    splice(&root, &text, 0..text.len(), scripts, depth, replaced)
}

/// Each `inline_script` statement below `node`, in order, none inside another.
fn calls_in<'n>(node: &'n Node, src: &[u8], out: &mut Vec<&'n Node>) {
    for child in node.children() {
        if child.key_str(src) == Some("inline_script") {
            out.push(child);
        } else {
            calls_in(child, src, out);
        }
    }
}

/// `text` with its conditional blocks settled, then each `$NAME$` and `$NAME|default$`
/// replaced by the value `params` gives `NAME`, or its default; a parameter with neither is
/// left as written.
pub(crate) fn substitute(text: &[u8], params: &[(&str, Cow<str>)]) -> Vec<u8> {
    put_params(&conditionals(text, params), params)
}

/// `text` with each `$NAME$` and `$NAME|default$` replaced as [`substitute`] replaces them,
/// borrowed when it names no parameter.
pub(crate) fn put_params_in<'t, K: AsRef<str>, V: AsRef<str>>(
    text: &'t str,
    params: &[(K, V)],
) -> Cow<'t, str> {
    if !text.contains('$') {
        return Cow::Borrowed(text);
    }
    match String::from_utf8(put_params(text.as_bytes(), params)) {
        Ok(put) => Cow::Owned(put),
        Err(_) => Cow::Borrowed(text),
    }
}

fn put_params<K: AsRef<str>, V: AsRef<str>>(text: &[u8], params: &[(K, V)]) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.iter().position(|&b| b == b'$') {
        out.extend_from_slice(&rest[..open]);
        let after = &rest[open + 1..];
        let Some(close) = after.iter().position(|&b| b == b'$') else {
            out.extend_from_slice(&rest[open..]);
            return out;
        };
        let inner = &after[..close];
        let (name, default) = match inner.iter().position(|&b| b == b'|') {
            Some(bar) => (&inner[..bar], Some(&inner[bar + 1..])),
            None => (inner, None),
        };
        let value = params
            .iter()
            .find(|(key, _)| key.as_ref().as_bytes() == name)
            .map(|(_, value)| value.as_ref().as_bytes())
            .or(default);
        match value {
            Some(value) => out.extend_from_slice(value),
            None => out.extend_from_slice(&rest[open..open + close + 2]),
        }
        rest = &after[close + 1..];
    }
    out.extend_from_slice(rest);
    out
}

/// `text` with each `[[NAME] … ]` kept when `params` gives `NAME`, and each `[[!NAME] … ]`
/// kept when it does not, nested ones settled in turn. A block that is dropped leaves its
/// line breaks, so the text keeps the lines of its file.
fn conditionals(text: &[u8], params: &[(&str, Cow<str>)]) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len());
    let mut at = 0;
    while at < text.len() {
        let Some(block) = conditional(text, at) else {
            out.push(text[at]);
            at += 1;
            continue;
        };
        let body = &text[block.body.clone()];
        if block.header.kept(params) {
            out.extend(conditionals(body, params));
        } else {
            out.extend(body.iter().filter(|&&b| b == b'\n'));
        }
        at = block.end;
    }
    out
}

/// The key of `siblings[at]`. The lexer ends a scalar before a `?`, so `owner? = { … }`, for a
/// scope that may not exist, is a bare `owner` and then a statement keyed `?`: its key is
/// `owner`, as the `?` changes nothing about where the scope leads.
pub(crate) fn key_at<'s>(siblings: &[Node], at: usize, src: &'s [u8]) -> Option<&'s str> {
    let scope = || {
        let bare = siblings[..at].last().filter(|bare| bare.key.is_none())?;
        bare.scalar_str(src)
    };
    let key = siblings[at].key_str(src)?;
    match may_not_exist(&siblings[at], src) {
        true => scope().or(Some(key)),
        false => Some(key),
    }
}

/// Whether `node` is the block of a scope written with the `?` of one that may not exist, as
/// [`key_at`] says, which makes its key a scope whatever it is.
pub(crate) fn may_not_exist(node: &Node, src: &[u8]) -> bool {
    node.key_str(src) == Some("?")
}

/// The children of `node` its conditional blocks keep, as [`substitute`] keeps their text: in
/// a script parsed before its parameters are put in, a block's `[[NAME]` and its `]` stand as
/// keyless statements around the statements it holds. `[[!NAME]` parses as two, `[[` and
/// `!NAME]`, and the closing `]` can be the last character of a value, `x = yes]`. A `]` that
/// closes a bracket the same text or an earlier one opened, as inline maths does, closes no
/// block.
pub(crate) fn kept_children<'n, K: AsRef<str>, V>(
    node: &'n Node,
    src: &[u8],
    params: &[(K, V)],
) -> Vec<Kept<'n>> {
    let children = node.children();
    let bare = |at: usize| {
        let child = children.get(at)?;
        child.key.is_none().then(|| child.scalar_str(src)).flatten()
    };
    let mut open: Vec<bool> = Vec::new();
    let mut loose = 0usize;
    let mut kept = Vec::new();
    let mut at = 0;
    while at < children.len() {
        if let Some(text) = bare(at) {
            let (header, words) = match (text, bare(at + 1)) {
                ("[[", Some(next)) => (next, 2),
                _ => (text.strip_prefix("[[").unwrap_or_default(), 1),
            };
            if let Some(header) = header
                .strip_suffix(']')
                .and_then(|h| Header::parse(h.as_bytes()))
            {
                open.push(header.kept(params));
                at += words;
                continue;
            }
        }
        let child = &children[at];
        let on = open.iter().all(|&on| on);
        let text = child.scalar_str(src).unwrap_or_default();
        let mut closes = 0;
        for b in text.bytes() {
            match b {
                b'[' => loose += 1,
                b']' if loose > 0 => loose -= 1,
                b']' if open.pop().is_some() => closes += 1,
                _ => {}
            }
        }
        let only_brackets = child.key.is_none() && closes > 0 && text.len() == closes;
        if on && !only_brackets {
            kept.push(Kept {
                node: child,
                siblings: children,
                at,
                closes,
            });
        }
        at += 1;
    }
    kept
}

/// A statement a conditional block keeps.
pub(crate) struct Kept<'n> {
    pub node: &'n Node,
    /// The statements it stands among, and its place there.
    siblings: &'n [Node],
    at: usize,
    /// How many `]` closing conditional blocks end its value, which are no part of it.
    pub closes: usize,
}

impl<'n> Kept<'n> {
    /// Its key, as [`key_at`] reads it.
    pub(crate) fn key<'s>(&self, src: &'s [u8]) -> Option<&'s str> {
        key_at(self.siblings, self.at, src)
    }

    /// Its scalar value without the brackets that close blocks.
    pub(crate) fn value<'s>(&self, src: &'s [u8]) -> Option<&'s str> {
        let text = self.node.scalar_str(src)?;
        Some(&text[..text.len() - self.closes.min(text.len())])
    }
}

/// What stands between a conditional block's `[[` and `]`: `NAME`, or `!NAME`.
struct Header<'t> {
    name: &'t [u8],
    negated: bool,
}

impl<'t> Header<'t> {
    fn parse(header: &'t [u8]) -> Option<Self> {
        let (negated, name) = match header.strip_prefix(b"!") {
            Some(name) => (true, name),
            None => (false, header),
        };
        let word = |b: &u8| b.is_ascii_alphanumeric() || *b == b'_';
        (!name.is_empty() && name.iter().all(word)).then_some(Self { name, negated })
    }

    /// The block is kept: its parameter is given, or for `!NAME` it is not.
    fn kept<K: AsRef<str>, V>(&self, params: &[(K, V)]) -> bool {
        let given = params
            .iter()
            .any(|(key, _)| key.as_ref().as_bytes() == self.name);
        given != self.negated
    }
}

/// A `[[NAME] … ]` or `[[!NAME] … ]` block of an inline script.
struct Conditional<'t> {
    header: Header<'t>,
    /// Its text, between the header and the closing bracket.
    body: std::ops::Range<usize>,
    /// Just past the closing bracket.
    end: usize,
}

/// The conditional block that starts at `at` in `text`, when one does and it closes.
fn conditional(text: &[u8], at: usize) -> Option<Conditional<'_>> {
    let rest = text.get(at..)?.strip_prefix(b"[[")?;
    let header_len = rest.iter().position(|&b| b == b']')?;
    let header = Header::parse(&rest[..header_len])?;
    let start = at + 2 + header_len + 1;
    let mut depth = 1;
    for (offset, &b) in text[start..].iter().enumerate() {
        match b {
            b'[' => depth += 1,
            b']' => {
                depth -= 1;
                if depth == 0 {
                    return Some(Conditional {
                        header,
                        body: start..start + offset,
                        end: start + offset + 1,
                    });
                }
            }
            _ => {}
        }
    }
    None
}
