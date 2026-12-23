//! Taking the player's name out of what is logged, and keeping an entry in one piece.

use std::path::Path;

/// Whether the system finds a file whatever the case of its path.
const ANY_CASE: bool = cfg!(any(windows, target_os = "macos"));
/// The folders whose folders are named after people.
const OF_PEOPLE: [&str; 2] = ["users", "home"];

/// Writes the home folder as `~`, and as `~` too any folder of a path that has the player's name
/// or stands where another person's home does, so a short name (`C:\Users\IANHEI~1`) goes too.
#[derive(Default)]
pub struct Redactor {
    /// The home folder with each run of slashes as one `/`.
    home: Vec<char>,
    /// The folder's own name.
    name: Vec<char>,
    /// Whether the home folder stands in one of [`OF_PEOPLE`].
    among_people: bool,
}

impl Redactor {
    pub fn new(home: Option<&Path>) -> Self {
        let mut pattern = Vec::new();
        for c in home.unwrap_or(Path::new("")).to_string_lossy().chars() {
            match is_slash(c) {
                true if pattern.last() == Some(&'/') => {}
                true => pattern.push('/'),
                false => pattern.push(c),
            }
        }
        if pattern.last() == Some(&'/') {
            pattern.pop();
        }
        let name = pattern.rsplit(|&c| c == '/').next().unwrap_or_default();
        let parent = &pattern[..(pattern.len() - name.len()).saturating_sub(1)];
        Self {
            among_people: follows_people(parent),
            name: name.to_vec(),
            home: pattern,
        }
    }

    /// `text` without the player's name in a path, each line after the first indented so that
    /// none can pass for an entry, and cut to `max` characters.
    pub fn clean(&self, text: &str, max: usize) -> String {
        let shown = self.redact(text.trim());
        let shown = shown.replace("\r\n", "\n");
        let mut out = String::with_capacity(shown.len());
        for (i, c) in shown.chars().enumerate() {
            if i == max {
                out.push('…');
                break;
            }
            match c {
                '\n' | '\r' | '\u{b}' | '\u{c}' | '\u{85}' | '\u{2028}' | '\u{2029}' => {
                    out.push_str("\n    ");
                }
                c if c.is_control() => out.push(' '),
                c => out.push(c),
            }
        }
        out
    }

    /// `text` without the player's name in a path.
    pub fn redact(&self, text: &str) -> String {
        let text: Vec<char> = text.chars().collect();
        let mut out = String::with_capacity(text.len());
        let mut at = 0;
        while let Some(&c) = text.get(at) {
            if let Some(end) = self.home_end(&text, at) {
                out.push('~');
                at = end;
            } else if is_slash(c) {
                let people = follows_people(&text[..at]);
                while let Some(&slash) = text.get(at).filter(|c| is_slash(**c)) {
                    out.push(slash);
                    at += 1;
                }
                let end = match people {
                    true => folder_end(&text, at),
                    false => self.name_end(&text, at),
                };
                if end > at {
                    out.push('~');
                    at = end;
                }
            } else {
                out.push(c);
                at += 1;
            }
        }
        out
    }

    /// Where the home folder written `at` ends.
    fn home_end(&self, text: &[char], at: usize) -> Option<usize> {
        let end = matched(&self.home, text, at)?;
        let in_a_name = |c: Option<&char>| c.is_some_and(|c| c.is_alphanumeric());
        let goes_on = match text.get(end) {
            Some('_' | '-') => true,
            Some('.') => in_a_name(text.get(end + 1)),
            next => in_a_name(next),
        };
        if goes_on {
            return None;
        }
        // The home of `Ann` may be the start of another's, as `Ann Lee`.
        Some(match self.among_people {
            true => folder_end(text, end),
            false => rest_of_folder(text, end),
        })
    }

    /// Where the folder that starts `at` ends when it starts with the player's name, or just the
    /// name when no slash follows; `at` when it does not.
    fn name_end(&self, text: &[char], at: usize) -> usize {
        match matched(&self.name, text, at) {
            Some(end) if !text.get(end).is_some_and(|c| c.is_alphanumeric()) => {
                rest_of_folder(text, end)
            }
            _ => at,
        }
    }
}

fn is_slash(c: char) -> bool {
    matches!(c, '/' | '\\')
}

fn same(a: char, b: char) -> bool {
    a == b || (ANY_CASE && a.to_lowercase().eq(b.to_lowercase()))
}

/// Where `pattern` ends in `text` when it starts `at`. Its `/` is any run of slashes of either
/// kind, so a path escaped for JSON matches too.
fn matched(pattern: &[char], text: &[char], mut at: usize) -> Option<usize> {
    if pattern.is_empty() {
        return None;
    }
    for &wanted in pattern {
        if wanted == '/' {
            let slashes = text[at..].iter().take_while(|c| is_slash(**c)).count();
            if slashes == 0 {
                return None;
            }
            at += slashes;
        } else {
            text.get(at).filter(|c| same(**c, wanted))?;
            at += 1;
        }
    }
    Some(at)
}

/// Whether the last folder of `path` is one of [`OF_PEOPLE`].
fn follows_people(path: &[char]) -> bool {
    OF_PEOPLE.iter().any(|folder| {
        let start = path.len().checked_sub(folder.len());
        start.is_some_and(|start| {
            let found = path[start..].iter().map(char::to_ascii_lowercase);
            found.eq(folder.chars()) && (start == 0 || is_slash(path[start - 1]))
        })
    })
}

/// Where the folder name `at` is in ends. A name can hold spaces, so with no slash after it the
/// words that follow go too.
fn folder_end(text: &[char], at: usize) -> usize {
    let ends = |c: &char| is_slash(*c) || c.is_control() || "\"'`<>|:*?".contains(*c);
    let length = text[at..].iter().position(ends);
    length.map_or(text.len(), |length| at + length)
}

/// [`folder_end`] when a slash follows it, else `at`.
fn rest_of_folder(text: &[char], at: usize) -> usize {
    let end = folder_end(text, at);
    match text.get(end) {
        Some(&c) if is_slash(c) => end,
        _ => at,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cleaned(home: &str, text: &str) -> String {
        Redactor::new(Some(Path::new(home))).clean(text, 1_000)
    }

    #[test]
    fn the_home_folder_is_a_tilde_however_it_is_written() {
        for (text, shown) in [
            (r"C:\Users\Ann Lee\a.sav", r"~\a.sav"),
            ("C:/Users/Ann Lee/a.sav", "~/a.sav"),
            (r"C:\\Users\\Ann Lee\\a.sav", r"~\\a.sav"),
            (r#"{"dir":"C:\\Users\\Ann Lee"}"#, r#"{"dir":"~"}"#),
            (r"no C:\Users\Ann Lee.", "no ~"),
            (r"C:\Users\Ann Lee is missing", "~"),
            (r"D:\Ann Lee\a.sav", r"D:\~\a.sav"),
            (r"C:\Users\ANNLEE~1\Temp\a", r"C:\Users\~\Temp\a"),
            ("file:///C:/Users/Ann%20Lee/a", "file:///C:/Users/~/a"),
            (r"C:\Users\Ann Leeson\a", r"C:\Users\~\a"),
            (r"C:\Games\Users.txt", r"C:\Games\Users.txt"),
        ] {
            assert_eq!(cleaned(r"C:\Users\Ann Lee", text), shown);
        }
        assert_eq!(cleaned("/home/ann/", "in /home/ann/x"), "in ~/x");
        for (text, shown) in [
            (r"D:\Ann-saves\a.sav", r"D:\~\a.sav"),
            (r"D:\Ann_backup\a.sav", r"D:\~\a.sav"),
            (r"D:\Ann Lee\a.sav", r"D:\~\a.sav"),
            (r"D:\maps\Ann-2.sav", r"D:\maps\~-2.sav"),
            (r"D:\Anniversary\a.sav", r"D:\Anniversary\a.sav"),
            (r"\\Ann-PC\share\a.sav", r"\\~\share\a.sav"),
            (r"C:\Users\Ann Lee\a.sav", r"~\a.sav"),
            (r"C:\Users\Ann Lee", "~"),
            (r"at C:\Users\ANNLEE~1", r"at C:\Users\~"),
            (r"C:\Users\Bob Ray is missing", r"C:\Users\~"),
        ] {
            assert_eq!(cleaned(r"C:\Users\Ann", text), shown);
        }
        assert_eq!(cleaned("/", "in /srv/x"), "in /srv/x");
    }

    #[cfg(windows)]
    #[test]
    fn on_windows_the_letter_case_of_the_path_does_not_matter() {
        assert_eq!(cleaned(r"C:\Users\Ann Lee", r"c:\users\ANN LEE\a"), r"~\a");
        assert_eq!(cleaned(r"C:\Users\Ann", r"\\ANN-PC\a"), r"\\~\a");
    }

    #[test]
    fn a_line_of_the_text_cannot_pass_for_an_entry() {
        assert_eq!(
            cleaned("", "a\r\nb\rc\u{2028}d\0"),
            "a\n    b\n    c\n    d "
        );
        assert_eq!(Redactor::default().clean("abcdef", 3), "abc…");
    }
}
