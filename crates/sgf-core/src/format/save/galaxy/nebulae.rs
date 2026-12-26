//! Reading the top-level `nebula` sections of a save, each with the systems it lists.
//!
//! Ops rewrite membership, so a refresh reads the bytes currently standing for the
//! section rather than the original ones.

use crate::cst::{self, Node};
use crate::document::Document;
use crate::keys;
use crate::lexer::{self, TokenKind};
use crate::projections::galaxy::{Nebula, ProjectionError, Skipped, UnreadExtent, UnreadMembers};
use crate::projections::read;
use crate::validate::unread::statement;

/// Every top-level `nebula` section in file order, from the bytes currently standing for it,
/// which ops rewrite, erase and add to. One that can't be read keeps its place, because an op
/// and a system name a nebula by it.
pub(super) fn extract(doc: &Document, skipped: &mut Skipped) -> Vec<Nebula> {
    let mut nebulae = Vec::new();
    for (at, &anchor) in doc.nebulae().iter().enumerate() {
        let field = |reason: String| ProjectionError::EntityField {
            section: keys::NEBULA,
            id: at as u64,
            reason,
        };
        let read = doc.current(anchor).map_err(|e| field(e.to_string()));
        let read = read.and_then(|buf| {
            let root = cst::parse(buf, 0).map_err(|source| ProjectionError::Entity {
                section: keys::NEBULA,
                id: at as u64,
                source,
            })?;
            let node = root.into_first_child();
            Ok((node.ok_or_else(|| field("empty section".to_owned()))?, buf))
        });
        let bytes = doc.current(anchor).unwrap_or_default();
        let nebula = match read {
            Ok((node, src)) => {
                let nebula = extract_nebula(&node, src);
                let UnreadExtent { centre, radius } = &nebula.unplaced;
                let member = (nebula.unread_members.any)
                    .then(|| format!("a {} line gives no id", keys::GALACTIC_OBJECT));
                if let Some(reason) = centre.clone().or(radius.clone()).or(member) {
                    skipped.list_in(&nebula.systems, field(reason));
                }
                nebula
            }
            Err(error) => {
                let nebula = salvage(bytes, error.reason().to_string());
                skipped.list_in(&nebula.systems, error);
                nebula
            }
        };
        nebulae.push(nebula);
    }
    nebulae
}

/// What `bytes`, a section that can't be read as a whole, still says: its name, its members and
/// where it stands. An edit of it is refused, and the systems it lists stay its members.
fn salvage(bytes: &[u8], reason: String) -> Nebula {
    let name = statement(bytes, keys::NAME).map(|(root, src)| read::name(&root, src));
    let place = statement(bytes, keys::COORDINATE);
    let place = place.and_then(|(root, src)| read::coordinate(&root, src).ok());
    let (x, y) = place.unwrap_or_default();
    let (systems, unread_members) = members(bytes);
    Nebula {
        name: name.unwrap_or_default(),
        x,
        y,
        systems,
        unplaced: UnreadExtent {
            centre: Some(reason.clone()),
            radius: Some(reason),
        },
        unread_members,
        ..Nebula::default()
    }
}

/// `node` is the `nebula=` statement of one section.
fn extract_nebula(node: &Node, src: &[u8]) -> Nebula {
    let place = read::coordinate(node, src);
    let radius = match node.find(keys::RADIUS, src) {
        Some(_) => read::number(node, keys::RADIUS, src),
        None => Ok(0.0),
    };
    let (systems, unread_members) = members(src);
    let (x, y) = *place.as_ref().unwrap_or(&(0.0, 0.0));
    Nebula {
        name: read::name(node, src),
        x,
        y,
        radius: *radius.as_ref().unwrap_or(&0.0),
        systems,
        turbulence: None,
        unread: None,
        unplaced: UnreadExtent {
            centre: place.err(),
            radius: radius.err(),
        },
        unread_members,
    }
}

/// The systems `bytes`, one `nebula` section, lists, in the order it does, whether or not the rest
/// of it can be read, and what the lines that give no system leave open.
pub(crate) fn members(bytes: &[u8]) -> (Vec<u32>, UnreadMembers) {
    let tokens: Vec<_> = lexer::tokens(bytes, 0).collect();
    let is_eq = |at: usize| {
        tokens
            .get(at)
            .is_some_and(|token| token.kind == TokenKind::Eq)
    };
    let text = |at: usize| {
        let token = tokens.get(at)?;
        matches!(token.kind, TokenKind::Scalar { .. }).then(|| token.span.slice(bytes))
    };
    let member = keys::GALACTIC_OBJECT.as_bytes();
    let (mut systems, mut unread) = (Vec::new(), UnreadMembers::default());
    let (mut at, mut depth) = (0, 0_usize);
    while let Some(token) = tokens.get(at) {
        match token.kind {
            TokenKind::LBrace => depth += 1,
            TokenKind::RBrace => depth = depth.saturating_sub(1),
            _ => {}
        }
        let key = text(at);
        if depth != 1 || !(key.is_some() || is_eq(at)) {
            at += 1;
            continue;
        }
        at += usize::from(key.is_some());
        let assigned = is_eq(at);
        while is_eq(at) {
            at += 1;
        }
        // A name before the next `=` is the next statement's key, and not this one's value.
        let value = text(at).filter(|value| {
            assigned && (!is_eq(at + 1) || value.first().is_some_and(u8::is_ascii_digit))
        });
        at += usize::from(value.is_some());
        let id = value.and_then(|value| lexer::scalar_text(value).parse().ok());
        match (key, id) {
            (Some(key), Some(id)) if key == member => systems.push(id),
            (Some(key), None) if key == member => unread.any = true,
            (None, Some(id)) => unread.these.push(id),
            _ => {}
        }
    }
    (systems, unread)
}
