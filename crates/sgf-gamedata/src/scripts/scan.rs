//! One pass over a script file's bytes, collecting the flags, event targets
//! and event calls it names, each with the line it sits on and the depth-0
//! block that owns it.
//!
//! Reading the CST of every `events/` file would cost far more than the few
//! keys this needs, so the file is walked as bytes: braces are counted,
//! `#` comments and quoted strings skipped, `\n` tallied.

use sgf_core::lexer::closing_quote;

use crate::initializers::Initializer;
use crate::registries::registry::FromDef;
use crate::scripts::index;
use crate::scripts::scope::fires_event;

/// Which directory a file came from; it decides what a hit is owned by and
/// how an event call is described.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Dir {
    Initializers,
    Effects,
    Events,
    OnActions,
    /// `common/governments`: a civic's or origin's `flags = { … }` lists country flags.
    Governments,
    /// `common/inline_scripts`: the whole file is one script, called by its path.
    InlineScripts,
    Other,
}

/// The directories [`index::DIRS`] does not read for references, by what they hold.
const OTHER_DIRS: [(&str, Dir); 3] = [
    (<Initializer as FromDef>::DIR, Dir::Initializers),
    (index::GOVERNMENTS_DIR, Dir::Governments),
    (index::INLINE_SCRIPTS_DIR, Dir::InlineScripts),
];

impl Dir {
    /// The directory of a file by its path below the layer root.
    pub(crate) fn of(rel: &str) -> Self {
        let rel = rel.to_ascii_lowercase();
        let under = |dir: &str| {
            rel.strip_prefix(dir)
                .is_some_and(|rest| rest.starts_with('/'))
        };
        index::DIRS
            .iter()
            .map(|(dir, of, ..)| (*dir, *of))
            .chain(OTHER_DIRS)
            .find(|(dir, _)| under(dir))
            .map_or(Self::Other, |(_, of)| of)
    }

    /// Whether the whole file is one script, its top-level blocks statements of it.
    pub(crate) fn whole_file(self) -> bool {
        self == Self::InlineScripts
    }
}

/// Keys that *read* a flag, and so name the system carrying it. Setting a
/// flag is not a reference to anyone: vanilla has over a hundred
/// `set_star_flag = empire_cluster` sites, and none of them has anything to
/// say about a particular system. Where a token is first saved is read from
/// the chain's own CST instead ([`crate::scripts::chain::Chain`]).
const TRACKED: [&str; 4] = [
    "has_star_flag",
    "remove_star_flag",
    "has_global_flag",
    "has_country_flag",
];

/// Keys that set or clear a global flag. They name no system, so they are
/// kept apart from [`TRACKED`], for the game-wide outcomes a flag decides.
const GLOBAL_WRITES: [&str; 2] = ["set_global_flag", "remove_global_flag"];

pub(crate) const EVENT_TARGET: &str = "event_target";

/// The effect that says which event an astral rift fires when it is next explored.
const SET_NEXT_RIFT_EVENT: &str = "set_next_astral_rift_event";

/// The effect that gives a planet another class's look; its `picture` names that class.
const SET_PLANET_ENTITY: &str = "set_planet_entity";
/// Keys whose value is a class a planet is made or turned into, or that a species is given
/// to live on: a `spawn_planet`'s, an initializer body's or a scenario planet's `class`,
/// `change_pc` in both its shapes, a prescripted country's `planet_class` and a civic's,
/// origin's or trait's `habitability_preference`.
const MAKES_CLASS: [&str; 4] = [
    "class",
    "change_pc",
    "planet_class",
    "habitability_preference",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RawHit {
    /// The depth-0 key that owns the hit; an event block yields its `id`.
    pub owner: String,
    pub verb: &'static str,
    pub token: String,
    pub line: u32,
}

/// A depth-0 `event = { … }` block, so the claim walk can reach the event
/// the on_actions name without scanning the directory a second time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RawEvent {
    pub id: String,
    /// Byte offset of the block's `{`.
    pub offset: usize,
    pub line: u32,
    /// The event chain its `event_chain` names it a step of.
    pub chain: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RawFired {
    pub event: String,
    pub by: String,
}

#[derive(Debug, Default)]
pub(crate) struct Scan {
    pub hits: Vec<RawHit>,
    pub global_writes: Vec<RawHit>,
    pub fired: Vec<RawFired>,
    pub events: Vec<RawEvent>,
    /// What a `set_planet_entity`'s `picture`, or a `PICTURE` parameter, names.
    pub pictures: Vec<String>,
    /// What a `set_planet_entity`'s `picture` names.
    pub landscapes: Vec<String>,
    /// What a planet is made or turned into, by [`MAKES_CLASS`], a terraform link's `to`
    /// or any other parameter in capitals.
    pub classes: Vec<String>,
}

pub(crate) fn scan(src: &[u8], dir: Dir) -> Scan {
    let mut refs = Refs {
        dir,
        out: Scan::default(),
        hits: Vec::new(),
        writes: Vec::new(),
        calls: Vec::new(),
    };
    walk(src, dir, &mut refs);
    refs.out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tok<'a> {
    Word(&'a str),
    Eq,
    Open,
    Close,
    /// A comparison operator, or a word that is not UTF-8.
    Other,
}

struct Lexer<'a> {
    src: &'a [u8],
    at: usize,
    line: u32,
}

impl<'a> Lexer<'a> {
    fn new(src: &'a [u8]) -> Self {
        Self {
            src,
            at: 0,
            line: 1,
        }
    }

    fn next(&mut self) -> Option<(Tok<'a>, u32, usize)> {
        loop {
            let byte = *self.src.get(self.at)?;
            let at = self.at;
            match byte {
                b'\n' => {
                    self.line += 1;
                    self.at += 1;
                }
                b' ' | b'\t' | b'\r' => self.at += 1,
                b'#' => {
                    while self.at < self.src.len() && self.src[self.at] != b'\n' {
                        self.at += 1;
                    }
                }
                b'{' => return Some((self.punct(Tok::Open), self.line, at)),
                b'}' => return Some((self.punct(Tok::Close), self.line, at)),
                b'=' => return Some((self.punct(Tok::Eq), self.line, at)),
                b'<' | b'>' | b'!' | b'?' => return Some((self.punct(Tok::Other), self.line, at)),
                b'"' => {
                    let (tok, line) = self.quoted();
                    return Some((tok, line, at));
                }
                _ => {
                    let (tok, line) = self.bare();
                    return Some((tok, line, at));
                }
            }
        }
    }

    fn punct(&mut self, tok: Tok<'a>) -> Tok<'a> {
        self.at += 1;
        tok
    }

    fn quoted(&mut self) -> (Tok<'a>, u32) {
        let line = self.line;
        self.at += 1;
        let start = self.at;
        let end = closing_quote(self.src, start - 1).unwrap_or(self.src.len());
        let text = &self.src[start..end];
        for _ in text.iter().filter(|&&b| b == b'\n') {
            self.line += 1;
        }
        self.at = (end + 1).min(self.src.len());
        (word(text), line)
    }

    fn bare(&mut self) -> (Tok<'a>, u32) {
        let line = self.line;
        let start = self.at;
        while self.at < self.src.len() && !is_delimiter(self.src[self.at]) {
            self.at += 1;
        }
        (word(&self.src[start..self.at]), line)
    }
}

fn word(bytes: &[u8]) -> Tok<'_> {
    std::str::from_utf8(bytes).map_or(Tok::Other, Tok::Word)
}

fn is_delimiter(byte: u8) -> bool {
    matches!(
        byte,
        b' ' | b'\t' | b'\r' | b'\n' | b'{' | b'}' | b'=' | b'<' | b'>' | b'!' | b'?' | b'#' | b'"'
    )
}

/// What one top-level block says of itself, which every scanner names its object by.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Top<'a> {
    /// The key the block is opened with: `country_event`, `fx_category`.
    pub key: Option<&'a str>,
    /// An event's `id`.
    pub id: Option<&'a str>,
    /// The block's own `key = …`, as a special project writes its name.
    pub own_key: Option<&'a str>,
    /// An event's `event_chain`.
    pub chain: Option<&'a str>,
    /// Byte offset of the block's `{`.
    pub at: usize,
    /// The line its key sits on.
    pub line: u32,
}

impl<'a> Top<'a> {
    /// The name the block goes by: an event's id, else its own `key`, else the key it is opened
    /// with.
    pub(crate) fn name(&self) -> Option<&'a str> {
        self.id.or(self.own_key).or(self.key)
    }
}

/// What a scanner does at each step of [`walk`]. `frames` holds the key of each open block,
/// outermost first.
pub(crate) trait Visit<'a> {
    /// A block opens with `opener`; `frames` does not hold it yet.
    fn open(&mut self, _opener: Option<&'a str>, _frames: &[Option<&'a str>]) {}
    /// The innermost of `frames` closes.
    fn close(&mut self, _frames: &[Option<&'a str>]) {}
    fn assign(&mut self, _key: &'a str, _value: &'a str, _line: u32, _frames: &[Option<&'a str>]) {}
    /// A word that is no key's value: a list item, or a key `=` or `{` has yet to claim.
    fn bare(&mut self, _word: &'a str, _line: u32, _frames: &[Option<&'a str>]) {}
    /// A top-level block closed; for a [`Dir::whole_file`] dir, the file ended.
    fn flush(&mut self, _top: &Top<'a>) {}
}

/// One pass over `src`: braces counted, `#` comments and quoted strings skipped, each step
/// told to `visit`.
pub(crate) fn walk<'a>(src: &'a [u8], dir: Dir, visit: &mut impl Visit<'a>) {
    let whole = dir.whole_file();
    let mut lexer = Lexer::new(src);
    let mut frames: Vec<Option<&'a str>> = Vec::new();
    let mut last: Option<(&'a str, u32)> = None;
    let mut key: Option<(&'a str, u32)> = None;
    let mut top = Top::default();
    while let Some((tok, line, at)) = lexer.next() {
        match tok {
            Tok::Eq => key = last.take(),
            Tok::Open => {
                let opener = key.take().or_else(|| last.take());
                last = None;
                if frames.is_empty() && !whole {
                    top = Top {
                        key: opener.map(|(w, _)| w),
                        at,
                        line: opener.map_or(line, |(_, w_line)| w_line),
                        ..Top::default()
                    };
                }
                let opener = opener.map(|(w, _)| w);
                visit.open(opener, &frames);
                frames.push(opener);
            }
            Tok::Close => {
                if !frames.is_empty() {
                    visit.close(&frames);
                }
                frames.pop();
                last = None;
                key = None;
                if frames.is_empty() && !whole {
                    visit.flush(&top);
                    top = Top::default();
                }
            }
            Tok::Word(word) => match key.take() {
                Some((k, k_line)) => {
                    if frames.len() == 1 && !whole {
                        match k {
                            "id" if dir == Dir::Events => {
                                top.id.get_or_insert(word);
                            }
                            "key" => {
                                top.own_key.get_or_insert(word);
                            }
                            "event_chain" if dir == Dir::Events => {
                                top.chain.get_or_insert(word);
                            }
                            _ => {}
                        }
                    }
                    visit.assign(k, word, k_line, &frames);
                    last = None;
                }
                None => {
                    visit.bare(word, line, &frames);
                    last = Some((word, line));
                }
            },
            Tok::Other => {
                last = None;
                key = None;
            }
        }
    }
    if whole {
        visit.flush(&top);
    }
}

/// The script index's scan of one file.
struct Refs {
    dir: Dir,
    out: Scan,
    hits: Vec<RawHit>,
    writes: Vec<RawHit>,
    calls: Vec<String>,
}

impl<'a> Visit<'a> for Refs {
    fn assign(&mut self, key: &'a str, value: &'a str, line: u32, frames: &[Option<&'a str>]) {
        let parent = frames.last().copied().flatten();
        self.class_use(key, value, parent);
        if let Some(verb) = TRACKED.iter().find(|v| **v == key) {
            self.hit(verb, value, line, frames);
        }
        if let Some(verb) = GLOBAL_WRITES.iter().find(|v| **v == key)
            && let Some(write) = raw(verb, value, line, frames)
        {
            self.writes.push(write);
        }
        if key == "flag"
            && let Some(verb) = parent.and_then(|parent| TRACKED.iter().find(|v| **v == parent))
        {
            self.hit(verb, value, line, frames);
        }
        // A weight of 0 is the chance that nothing fires.
        if self.dir == Dir::OnActions
            && parent == Some("random_events")
            && key.parse::<f64>().is_ok()
            && value != "0"
        {
            self.calls.push(value.to_owned());
        }
        let event_id = frames.len() == 1 && self.dir == Dir::Events;
        if key == "id" && !event_id && parent.is_some_and(names_event) {
            self.calls.push(value.to_owned());
        }
        self.bare(value, line, frames);
    }

    fn bare(&mut self, word: &'a str, line: u32, frames: &[Option<&'a str>]) {
        if let Some(token) = word.strip_prefix("event_target:") {
            self.hit(EVENT_TARGET, token, line, frames);
        }
        if self.dir == Dir::OnActions && frames.last().copied().flatten() == Some("events") {
            self.calls.push(word.to_owned());
        }
    }

    fn flush(&mut self, top: &Top<'a>) {
        if let Some(id) = top.id {
            self.out.events.push(RawEvent {
                id: id.to_owned(),
                offset: top.at,
                line: top.line,
                chain: top.chain.map(str::to_owned),
            });
        }
        let owner = top.name().unwrap_or_default();
        for mut hit in self.hits.drain(..) {
            hit.owner = owner.to_owned();
            self.out.hits.push(hit);
        }
        for mut write in self.writes.drain(..) {
            write.owner = owner.to_owned();
            self.out.global_writes.push(write);
        }
        for event in self.calls.drain(..) {
            self.out.fired.push(RawFired {
                event,
                by: owner.to_owned(),
            });
        }
    }
}

impl Refs {
    /// A scripted effect's parameter, `PICTURE` or `CLASS`, is taken by its name: what the
    /// effect does with a class it is passed is not followed.
    fn class_use(&mut self, key: &str, value: &str, parent: Option<&str>) {
        let parameter = key.bytes().any(|b| b.is_ascii_uppercase())
            && !key.bytes().any(|b| b.is_ascii_lowercase());
        if key == "picture" && parent == Some(SET_PLANET_ENTITY) {
            self.out.pictures.push(value.to_owned());
            self.out.landscapes.push(value.to_owned());
        } else if parameter && key.contains("PICTURE") {
            self.out.pictures.push(value.to_owned());
        } else if MAKES_CLASS.contains(&key)
            || (key == "to" && parent == Some("terraform_link"))
            || parameter
        {
            self.out.classes.push(value.to_owned());
        }
    }

    fn hit(&mut self, verb: &'static str, token: &str, line: u32, frames: &[Option<&str>]) {
        if let Some(hit) = raw(verb, token, line, frames) {
            self.hits.push(hit);
        }
    }
}

fn raw(verb: &'static str, token: &str, line: u32, frames: &[Option<&str>]) -> Option<RawHit> {
    (!token.is_empty() && !frames.is_empty()).then(|| RawHit {
        owner: String::new(),
        verb,
        token: token.to_owned(),
        line,
    })
}

/// Whether `key`'s block names by its `id` an event that will fire.
fn names_event(key: &str) -> bool {
    fires_event(key) || key == SET_NEXT_RIFT_EVENT
}

#[cfg(test)]
mod tests {
    use super::*;

    type Hit = (String, &'static str, String, u32);

    fn hits(src: &str, dir: Dir) -> Vec<Hit> {
        scan(src.as_bytes(), dir)
            .hits
            .into_iter()
            .map(|h| (h.owner, h.verb, h.token, h.line))
            .collect()
    }

    fn one(owner: &str, verb: &'static str, token: &str, line: u32) -> Hit {
        (owner.to_owned(), verb, token.to_owned(), line)
    }

    #[test]
    fn a_hash_inside_a_quoted_string_does_not_start_a_comment() {
        let src = "e = {\n\tset_name = \"Gate # 7\"\n\thas_star_flag = beacon\n}\n";
        assert_eq!(
            hits(src, Dir::Initializers),
            [one("e", "has_star_flag", "beacon", 3)]
        );
    }

    #[test]
    fn an_escaped_quote_does_not_end_a_string() {
        let src = "e = {\n\tset_name = \"12\\\" {\n # \"\n\thas_star_flag = beacon\n}\n";
        assert_eq!(
            hits(src, Dir::Initializers),
            [one("e", "has_star_flag", "beacon", 4)]
        );
    }

    #[test]
    fn a_quote_inside_a_comment_does_not_open_a_string() {
        let src = "e = {\n\t# it's \"half quoted\n\thas_star_flag = beacon\n}\n";
        assert_eq!(
            hits(src, Dir::Initializers),
            [one("e", "has_star_flag", "beacon", 3)]
        );
    }

    #[test]
    fn crlf_and_a_missing_final_newline_read_the_same_as_plain_lf() {
        let lf = "e = {\n\thas_star_flag = beacon\n}";
        let crlf = "e = {\r\n\thas_star_flag = beacon\r\n}\r\n";
        assert_eq!(hits(lf, Dir::Initializers), hits(crlf, Dir::Initializers));
        assert_eq!(
            hits(lf, Dir::Initializers),
            [one("e", "has_star_flag", "beacon", 2)]
        );
    }

    #[test]
    fn nested_braces_in_a_random_list_keep_the_owning_block() {
        let src = "e = {\n\trandom_list = {\n\t\t10 = { has_star_flag = a }\n\t\t20 = { modifier = { factor = 0 } has_star_flag = b }\n\t}\n}\n";
        assert_eq!(
            hits(src, Dir::Initializers),
            [
                one("e", "has_star_flag", "a", 3),
                one("e", "has_star_flag", "b", 4)
            ]
        );
    }

    #[test]
    fn tabs_around_the_equals_sign_still_find_the_event_target() {
        let src = "e = {\n\tset_owner\t=\tevent_target:x\n}\n";
        assert_eq!(
            hits(src, Dir::Initializers),
            [one("e", EVENT_TARGET, "x", 2)]
        );
    }

    #[test]
    fn setting_a_flag_is_never_a_reference() {
        let src = "e = {\n\tset_star_flag = beacon\n\tset_global_flag = seen\n\tset_planet_flag = home\n}\n";
        assert!(hits(src, Dir::Initializers).is_empty());
    }

    #[test]
    fn every_depth_zero_event_reports_where_its_block_starts() {
        let src = "namespace = fx\nevent = {\n\tid = fx.1\n\timmediate = { every_system = { } }\n}\n\nevent = {\n\tid = fx.2\n}\n";
        let scanned = scan(src.as_bytes(), Dir::Events);
        let found: Vec<(&str, u32)> = scanned
            .events
            .iter()
            .map(|e| (e.id.as_str(), e.line))
            .collect();
        assert_eq!(found, [("fx.1", 2), ("fx.2", 7)]);
        for event in &scanned.events {
            assert_eq!(src.as_bytes()[event.offset], b'{');
        }
    }

    #[test]
    fn a_block_that_is_not_an_event_reports_none() {
        let src = "e = {\n\tid = not_an_event\n}\n";
        assert!(scan(src.as_bytes(), Dir::Initializers).events.is_empty());
        assert!(scan(src.as_bytes(), Dir::OnActions).events.is_empty());
    }

    #[test]
    fn an_event_owns_its_hits_by_id_and_an_on_action_lists_what_it_fires() {
        let event = "namespace = fx\nevent = {\n\tid = fx.1\n\ttrigger = { has_star_flag = beacon }\n\timmediate = { country_event = { id = fx.2 days = 3 } }\n}\n";
        let scanned = scan(event.as_bytes(), Dir::Events);
        assert_eq!(scanned.hits[0].owner, "fx.1");
        assert_eq!(scanned.hits[0].line, 4);
        assert_eq!(scanned.fired.len(), 1);
        assert_eq!(scanned.fired[0].event, "fx.2");
        assert_eq!(scanned.fired[0].by, "fx.1");

        let on_action = "on_game_start = {\n\tevents = {\n\t\tfx.1 # a comment\n\t}\n}\n";
        let scanned = scan(on_action.as_bytes(), Dir::OnActions);
        assert_eq!(scanned.fired[0].event, "fx.1");
        assert_eq!(scanned.fired[0].by, "on_game_start");
    }

    #[test]
    fn an_on_action_s_random_events_are_what_it_fires_and_a_weight_of_nothing_is_not() {
        let on_action =
            "on_survey_planet = {\n\trandom_events = {\n\t\t100 = 0\n\t\t6 = fx.1\n\t}\n}\n";
        let scanned = scan(on_action.as_bytes(), Dir::OnActions);
        let fired: Vec<(&str, &str)> = scanned
            .fired
            .iter()
            .map(|f| (f.event.as_str(), f.by.as_str()))
            .collect();
        assert_eq!(fired, [("fx.1", "on_survey_planet")]);
    }

    #[test]
    fn an_event_names_the_chain_it_is_a_step_of() {
        let src = "namespace = fx\nship_event = {\n\tid = fx.1\n\tevent_chain = \"fx_chain\"\n\timmediate = { begin_event_chain = { event_chain = other_chain } }\n}\nship_event = {\n\tid = fx.2\n}\n";
        let chains: Vec<Option<String>> = scan(src.as_bytes(), Dir::Events)
            .events
            .into_iter()
            .map(|event| event.chain)
            .collect();
        assert_eq!(chains, [Some("fx_chain".to_owned()), None]);
    }
}
