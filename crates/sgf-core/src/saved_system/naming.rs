//! The names of the saved systems in one list: which are the same, the number that tells two
//! apart, and the file name each gets.

use std::collections::HashSet;

use super::MAX_NAME;

/// The longest name of a file, in bytes, with room left for a number and `.json`.
const MAX_STEM: usize = 100;
/// What Windows takes in no file name. `/` is Linux's and macOS's too.
const ILLEGAL: &[char] = &['<', '>', ':', '"', '/', '\\', '|', '?', '*'];
/// Windows opens a device for these, whatever follows the first dot.
const DEVICES: &[&str] = &["con", "prn", "aux", "nul", "conin$", "conout$"];

/// Names compared as the player tells them apart: trimmed, and in any letter case.
#[derive(Debug, Default)]
pub(super) struct Taken(HashSet<String>);

impl Taken {
    pub(super) fn holds(&self, name: &str) -> bool {
        self.0.contains(&folded(name))
    }

    /// `name`, which is taken, with the next number no other name has: `Emberfall 2`, then
    /// `Emberfall 3`.
    pub(super) fn next(&self, name: &str) -> String {
        // The name of a key may hold a quotation mark, which no typed name does.
        let name = name.replace('"', "'");
        let (base, mut n) = numbered(name.trim());
        loop {
            n += 1;
            let number = format!(" {n}");
            let base: String = base.chars().take(MAX_NAME - number.len()).collect();
            let next = format!("{}{number}", base.trim_end());
            if !self.holds(&next) {
                return next;
            }
        }
    }
}

impl<S: AsRef<str>> FromIterator<S> for Taken {
    fn from_iter<T: IntoIterator<Item = S>>(names: T) -> Self {
        Self(names.into_iter().map(|n| folded(n.as_ref())).collect())
    }
}

fn folded(name: &str) -> String {
    name.trim().to_lowercase()
}

/// `Emberfall 2` as `Emberfall` and 2, and a name with no number as itself and 1.
fn numbered(name: &str) -> (&str, u32) {
    let split = name.rsplit_once(' ').and_then(|(base, number)| {
        let digits = number.bytes().all(|b| b.is_ascii_digit());
        let counts = digits && !number.starts_with('0') && number.len() < 7;
        Some((base, number.parse().ok()?)).filter(|(base, _)| counts && !base.trim().is_empty())
    });
    split.unwrap_or((name, 1))
}

/// The name of a new file for the system called `name`, without `.json`: one that Windows, macOS
/// and Linux all take.
pub(super) fn stem(name: &str) -> String {
    let edge = |c: char| c.is_whitespace() || c == '.';
    let safe = |c: char| match c.is_control() || ILLEGAL.contains(&c) {
        true => '_',
        false => c,
    };
    let name: String = name.chars().map(safe).collect();
    let name = name.trim_matches(edge);
    let name = name[..name.floor_char_boundary(MAX_STEM)].trim_end_matches(edge);
    match name {
        "" => "system".to_owned(),
        name if is_device(name) => format!("_{name}"),
        name => name.to_owned(),
    }
}

fn is_device(name: &str) -> bool {
    let name = name.split('.').next().unwrap_or(name).trim_end();
    let name = name.to_ascii_lowercase();
    let port = ["com", "lpt"].iter().any(|port| {
        let number = name.strip_prefix(port).map(|rest| rest.chars());
        number.is_some_and(|mut rest| {
            matches!(rest.next(), Some('0'..='9' | '¹' | '²' | '³')) && rest.next().is_none()
        })
    });
    port || DEVICES.contains(&name.as_str())
}
