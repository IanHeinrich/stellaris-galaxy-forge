//! The words that stand in for a name the game fills in from a scope, such as `[Owner.GetName]`.

/// The scopes that say nothing of what they hold, so a name read through only
/// these is "it".
const BARE_SCOPES: [&str; 10] = [
    "root",
    "this",
    "from",
    "fromfrom",
    "fromfromfrom",
    "prev",
    "prevprev",
    "target",
    "recipient",
    "actor",
];

/// What a `[From.Planet.GetName]`-style expression reads as without a scope:
/// a pronoun, else the kind of name its function or nearest scope gives, else
/// "it" when it reads only [`BARE_SCOPES`]. `None` for what is to go: an
/// expression without a scope such as `[GetDate]`, one whose function gives no
/// name such as `[miner.GetIcon]`, a name through a scope saved under a name of
/// its own such as `[artisan.GetName]`, and what is not an expression, such as
/// `['concept_pops']`.
pub(super) fn stand_in(expression: &str) -> Option<&'static str> {
    let expression = expression.split(['|', '&']).next()?;
    let parts: Vec<String> = expression
        .split('.')
        .map(|part| {
            let part = part.to_ascii_lowercase();
            part.strip_prefix("event_target:")
                .map_or(part.clone(), str::to_owned)
        })
        .collect();
    let valid = |part: &String| {
        !part.is_empty()
            && part
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | ':'))
    };
    if !parts.iter().all(valid) {
        return None;
    }
    let (function, scopes) = parts.split_last()?;
    if scopes.is_empty() {
        return None;
    }
    match function.as_str() {
        "gethisher" | "getherhis" => return Some("their"),
        "getheshe" | "getshehe" => return Some("they"),
        "gethimher" | "getherhim" => return Some("them"),
        f if f.starts_with("getplanetmoon") => return Some("planet"),
        _ => {}
    }
    let names = ["name", "nameplural", "names"]
        .iter()
        .any(|end| function.ends_with(end));
    if !names {
        return None;
    }
    let kind = function.strip_prefix("get").unwrap_or(function);
    scope_stand_in(kind)
        .or_else(|| scopes.iter().rev().find_map(|scope| scope_stand_in(scope)))
        .or_else(|| {
            let bare = |scope: &String| BARE_SCOPES.contains(&scope.as_str());
            scopes.iter().all(bare).then_some("it")
        })
}

fn scope_stand_in(scope: &str) -> Option<&'static str> {
    Some(match scope {
        s if s.contains("species") => "this species",
        s if s.contains("leader") || s.contains("scientist") => "your scientist",
        s if s.contains("ruler") || s.contains("regnal") => "your ruler",
        s if s.contains("system") => "this system",
        s if s.contains("planet") || s.contains("homeworld") || s == "capital" => "this planet",
        s if s.contains("country") || s.contains("empire") || s == "owner" || s == "controller" => {
            "your empire"
        }
        _ => return None,
    })
}

/// `word` after `out`, read into the text around it: "the [x] system" is
/// "this system", "the [x]" is "it", "[x]'s" is "its", and a sentence's first
/// word is capitalised.
/// Returns how many bytes of `after` it took.
pub(super) fn push_stand_in(out: &mut String, word: &str, after: &str) -> usize {
    if word == "it" || word.contains(' ') {
        drop_article(out);
    }
    let (word, taken) = match word.split_once(' ') {
        Some((determiner, noun)) => {
            let repeated = after
                .trim_start_matches("§!")
                .strip_prefix(' ')
                .and_then(|rest| rest.strip_prefix(noun))
                .is_some_and(|rest| !rest.starts_with(char::is_alphanumeric));
            (if repeated { determiner } else { word }, 0)
        }
        None if word == "it" && after.starts_with("'s") => ("its", 2),
        None => (word, 0),
    };
    let before = out.trim_end_matches([' ', '\t']);
    if before.is_empty() || before.ends_with(['.', '!', '?', '\n']) {
        let mut chars = word.chars();
        if let Some(first) = chars.next() {
            out.extend(first.to_uppercase());
            out.push_str(chars.as_str());
        }
    } else {
        out.push_str(word);
    }
    taken
}

/// A trailing "the ", which "it" and a stand-in with its own determiner do
/// not take.
fn drop_article(out: &mut String) {
    for article in ["the ", "The "] {
        if let Some(kept) = out.strip_suffix(article)
            && !kept.ends_with(char::is_alphanumeric)
        {
            let len = kept.len();
            out.truncate(len);
            return;
        }
    }
}
