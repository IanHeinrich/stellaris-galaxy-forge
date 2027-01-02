use std::fmt;

const RELEASE_URL: &str = "https://github.com/IanHeinrich/stellaris-galaxy-forge/releases/tag/v";
const CHANGELOG_URL: &str =
    "https://github.com/IanHeinrich/stellaris-galaxy-forge/blob/main/CHANGELOG.md";
// Steam's change note buffer, NUL included.
const MAX_CHANGE_NOTE_BYTES: usize =
    steamworks::sys::k_cchPublishedDocumentChangeDescriptionMax as usize - 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version(u32, u32, u32);

impl Version {
    pub fn parse(text: &str) -> Option<Version> {
        let mut parts = text.trim().split('.').map(|part| part.parse().ok());
        let version = Version(parts.next()??, parts.next()??, parts.next()??);
        parts.next().is_none().then_some(version)
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}.{}.{}", self.0, self.1, self.2)
    }
}

struct Section<'a> {
    version: Version,
    date: Option<&'a str>,
    body: Vec<&'a str>,
}

impl Section<'_> {
    fn heading(&self) -> String {
        match self.date {
            Some(date) => format!("[h2]{} ({date})[/h2]", self.version),
            None => format!("[h2]{}[/h2]", self.version),
        }
    }

    fn to_bbcode(&self, body: &[&str]) -> String {
        format!("{}\n{}", self.heading(), to_bbcode(body))
    }

    /// What the section says above its first heading, for when the whole is too long.
    fn summary(&self) -> Option<&[&str]> {
        let end = self.body.iter().position(|line| line.starts_with("### "))?;
        let summary = &self.body[..end];
        summary
            .iter()
            .any(|line| !line.trim().is_empty())
            .then_some(summary)
    }
}

/// The change note for moving from `since` to `current`, or an error when
/// CHANGELOG.md has no section for `current`. `released` says whether
/// `current` has a GitHub release to link to.
pub fn change_note(
    changelog: &str,
    since: Version,
    current: Version,
    released: bool,
) -> Result<String, String> {
    let mut sections: Vec<Section> = sections(changelog)
        .into_iter()
        .filter(|section| section.version > since && section.version <= current)
        .collect();
    if !sections.iter().any(|section| section.version == current) {
        return Err(format!("CHANGELOG.md has no section for {current}"));
    }
    sections.sort_by_key(|section| std::cmp::Reverse(section.version));

    let mut rendered: Vec<String> = sections
        .iter()
        .map(|section| section.to_bbcode(&section.body))
        .collect();
    let newest = &sections[0];
    if assemble(&rendered[..1], current, released, true).len() > MAX_CHANGE_NOTE_BYTES
        && let Some(summary) = newest.summary()
    {
        rendered[0] = format!(
            "{}\n\nEvery change: [url={CHANGELOG_URL}]{CHANGELOG_URL}[/url]",
            newest.to_bbcode(summary)
        );
    }
    let note = (0..=rendered.len())
        .rev()
        .map(|kept| assemble(&rendered[..kept], current, released, kept < rendered.len()))
        .find(|note| note.len() <= MAX_CHANGE_NOTE_BYTES)
        .expect("the note with no sections fits");
    Ok(note)
}

/// The released versions from `from` to `to`, oldest first.
pub fn versions_between(changelog: &str, from: Version, to: Version) -> Vec<Version> {
    let mut versions: Vec<Version> = sections(changelog)
        .iter()
        .map(|section| section.version)
        .filter(|version| (from..=to).contains(version))
        .collect();
    versions.sort();
    versions
}

/// The change note for `version` alone.
pub fn version_note(changelog: &str, version: Version, released: bool) -> Result<String, String> {
    let previous = sections(changelog)
        .iter()
        .map(|section| section.version)
        .filter(|other| *other < version)
        .max()
        .unwrap_or(Version(0, 0, 0));
    change_note(changelog, previous, version, released)
}

pub fn release_url(version: Version) -> String {
    format!("{RELEASE_URL}{version}")
}

fn assemble(sections: &[String], current: Version, released: bool, cut: bool) -> String {
    let mut parts = sections.to_vec();
    if released {
        let url = release_url(current);
        parts.push(format!("[url={url}]{url}[/url]"));
    }
    if cut {
        parts.push(format!(
            "Earlier versions: [url={CHANGELOG_URL}]{CHANGELOG_URL}[/url]"
        ));
    }
    parts.join("\n\n")
}

fn sections(changelog: &str) -> Vec<Section<'_>> {
    let mut sections = Vec::new();
    let mut current: Option<Section> = None;
    for line in changelog.lines() {
        if line.starts_with("## ") {
            sections.extend(current.take());
            current = heading_version(line).map(|(version, date)| Section {
                version,
                date,
                body: Vec::new(),
            });
        } else if let Some(section) = current.as_mut() {
            section.body.push(line);
        }
    }
    sections.extend(current);
    sections
}

fn heading_version(line: &str) -> Option<(Version, Option<&str>)> {
    let rest = line.strip_prefix("## [")?;
    let (version, after) = rest.split_once(']')?;
    if !(after.is_empty() || after.starts_with(' ')) {
        return None;
    }
    let date = after.trim().strip_prefix("- ").map(str::trim);
    Some((Version::parse(version)?, date))
}

enum Block {
    Heading(String),
    List(Vec<Item>),
    Paragraph(String),
}

/// A bullet, with the bullets indented under it.
struct Item {
    text: String,
    items: Vec<String>,
}

impl Item {
    fn new(text: &str) -> Self {
        Self {
            text: text.trim().to_string(),
            items: Vec::new(),
        }
    }

    /// Joins a wrapped line to the last nested bullet if there is one, else to the item.
    fn continue_with(&mut self, line: &str) {
        append(self.items.last_mut().unwrap_or(&mut self.text), line);
    }

    fn to_bbcode(&self) -> String {
        if self.items.is_empty() {
            return format!("[*]{}", inline(&self.text));
        }
        let nested: Vec<String> = self
            .items
            .iter()
            .map(|item| format!("[*]{}", inline(item)))
            .collect();
        format!(
            "[*]{}\n[list]\n{}\n[/list]",
            inline(&self.text),
            nested.join("\n")
        )
    }
}

fn to_bbcode(body: &[&str]) -> String {
    blocks(body)
        .iter()
        .map(|block| match block {
            Block::Heading(text) => format!("[h3]{}[/h3]", inline(text)),
            Block::List(items) => {
                let items: Vec<String> = items.iter().map(Item::to_bbcode).collect();
                format!("[list]\n{}\n[/list]", items.join("\n"))
            }
            Block::Paragraph(text) => inline(text),
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The subset of Markdown the changelog is written in, as `docs/maintaining.md` states
/// it. A line outside it is paragraph text.
fn blocks(body: &[&str]) -> Vec<Block> {
    let mut blocks = Vec::new();
    let mut open: Option<Block> = None;
    for line in body {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            blocks.extend(open.take());
        } else if let Some(heading) = line.strip_prefix("### ") {
            blocks.extend(open.take());
            blocks.push(Block::Heading(heading.trim().to_string()));
        } else if let Some(item) = line.strip_prefix("- ") {
            match open.as_mut() {
                Some(Block::List(items)) => items.push(Item::new(item)),
                _ => {
                    blocks.extend(open.take());
                    open = Some(Block::List(vec![Item::new(item)]));
                }
            }
        } else if let (Some(nested), Some(Block::List(items))) =
            (line.strip_prefix("  - "), open.as_mut())
        {
            let item = items.last_mut().expect("a list has an item");
            item.items.push(nested.trim().to_string());
        } else {
            match open.as_mut() {
                Some(Block::List(items)) if line.starts_with(char::is_whitespace) => items
                    .last_mut()
                    .expect("a list has an item")
                    .continue_with(trimmed),
                Some(Block::Paragraph(text)) => append(text, trimmed),
                _ => {
                    blocks.extend(open.take());
                    open = Some(Block::Paragraph(trimmed.to_string()));
                }
            }
        }
    }
    blocks.extend(open);
    blocks
}

fn append(text: &mut String, line: &str) {
    text.push(' ');
    text.push_str(line);
}

fn inline(text: &str) -> String {
    bold(&links(text)).replace('`', "")
}

fn links(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(start) = rest.find('[') {
        let Some((label, url, after)) = link_at(&rest[start..]) else {
            out.push_str(&rest[..=start]);
            rest = &rest[start + 1..];
            continue;
        };
        out.push_str(&rest[..start]);
        out.push_str(&format!("[url={url}]{label}[/url]"));
        rest = after;
    }
    out.push_str(rest);
    out
}

fn link_at(text: &str) -> Option<(&str, &str, &str)> {
    let (label, rest) = text.strip_prefix('[')?.split_once("](")?;
    let (url, after) = rest.split_once(')')?;
    (!label.contains('[')).then_some((label, url, after))
}

fn bold(text: &str) -> String {
    let parts: Vec<&str> = text.split("**").collect();
    let paired_markers = (parts.len() - 1) / 2 * 2;
    let mut out = String::from(parts[0]);
    for (i, part) in parts.iter().enumerate().skip(1) {
        if i <= paired_markers {
            out.push_str(if i % 2 == 1 { "[b]" } else { "[/b]" });
        } else {
            out.push_str("**");
        }
        out.push_str(part);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const CHANGELOG: &str = "\
# Changelog

## [Unreleased]

### Added

- Something not released yet.

## [0.3.0] - 2026-03-01

### Added

- A **third** feature.
- A [fourth](https://example.com/four) one.

### Fixed

- A `bug`.

## [0.2.1] - 2026-02-15

### Changed

- A small change.

## [0.2.0] - 2026-02-01

### Added

- The second feature.

## [0.1.0]

- The first release.
";

    fn v(text: &str) -> Version {
        Version::parse(text).unwrap()
    }

    #[test]
    fn versions_parse_and_order() {
        assert!(v("0.12.0") > v("0.11.1"));
        assert!(v("0.10.0") > v("0.9.9"));
        assert_eq!(Version::parse("Unreleased"), None);
        assert_eq!(Version::parse("1.2"), None);
        assert_eq!(Version::parse("1.2.3.4"), None);
        assert_eq!(v("0.12.0").to_string(), "0.12.0");
    }

    #[test]
    fn converts_one_section() {
        let note = change_note(CHANGELOG, v("0.2.1"), v("0.3.0"), true).unwrap();
        let expected = "\
[h2]0.3.0 (2026-03-01)[/h2]
[h3]Added[/h3]
[list]
[*]A [b]third[/b] feature.
[*]A [url=https://example.com/four]fourth[/url] one.
[/list]
[h3]Fixed[/h3]
[list]
[*]A bug.
[/list]

[url=https://github.com/IanHeinrich/stellaris-galaxy-forge/releases/tag/v0.3.0]https://github.com/IanHeinrich/stellaris-galaxy-forge/releases/tag/v0.3.0[/url]";
        assert_eq!(note, expected);
    }

    #[test]
    fn includes_every_version_since_the_last_upload_newest_first() {
        let note = change_note(CHANGELOG, v("0.1.0"), v("0.3.0"), true).unwrap();
        let headings: Vec<&str> = note.lines().filter(|l| l.starts_with("[h2]")).collect();
        assert_eq!(
            headings,
            [
                "[h2]0.3.0 (2026-03-01)[/h2]",
                "[h2]0.2.1 (2026-02-15)[/h2]",
                "[h2]0.2.0 (2026-02-01)[/h2]"
            ]
        );
        assert!(note.ends_with("releases/tag/v0.3.0[/url]"));
    }

    #[test]
    fn stops_at_the_current_version_and_ignores_unreleased() {
        let note = change_note(CHANGELOG, v("0.2.0"), v("0.2.1"), true).unwrap();
        assert!(note.starts_with("[h2]0.2.1 (2026-02-15)[/h2]\n[h3]Changed[/h3]"));
        assert!(!note.contains("0.3.0"));
        let latest = change_note(CHANGELOG, v("0.2.1"), v("0.3.0"), true).unwrap();
        assert!(!latest.contains("not released"), "{latest}");
    }

    #[test]
    fn a_version_missing_from_the_changelog_is_an_error() {
        let error = change_note(CHANGELOG, v("0.3.0"), v("99.0.0"), true).unwrap_err();
        assert_eq!(error, "CHANGELOG.md has no section for 99.0.0");
    }

    #[test]
    fn a_long_note_drops_the_oldest_sections_and_links_the_changelog() {
        let bullet = format!("- {}\n", "x".repeat(1000));
        let changelog: String = (1..=5)
            .rev()
            .map(|minor| {
                format!(
                    "## [0.{minor}.0] - 2026-01-01\n\n### Added\n\n{}\n",
                    bullet.repeat(3)
                )
            })
            .collect();
        let note = change_note(&changelog, v("0.0.1"), v("0.5.0"), true).unwrap();
        assert!(note.len() <= MAX_CHANGE_NOTE_BYTES, "{} bytes", note.len());
        let headings: Vec<&str> = note.lines().filter(|l| l.starts_with("[h2]")).collect();
        assert_eq!(
            headings,
            ["[h2]0.5.0 (2026-01-01)[/h2]", "[h2]0.4.0 (2026-01-01)[/h2]"]
        );
        assert!(note.ends_with(
            "releases/tag/v0.5.0[/url]\n\nEarlier versions: [url=https://github.com/IanHeinrich/stellaris-galaxy-forge/blob/main/CHANGELOG.md]https://github.com/IanHeinrich/stellaris-galaxy-forge/blob/main/CHANGELOG.md[/url]"
        ));
    }

    #[test]
    fn a_section_too_long_on_its_own_gives_what_is_above_its_first_heading() {
        let changelog = format!(
            "## [1.0.0] - 2026-01-01\n\nThe short version.\n\n**Empires**\n- Give systems away.\n\n### Added\n\n- {}\n",
            "x".repeat(MAX_CHANGE_NOTE_BYTES)
        );
        let note = change_note(&changelog, v("0.9.0"), v("1.0.0"), true).unwrap();
        assert!(note.len() <= MAX_CHANGE_NOTE_BYTES, "{} bytes", note.len());
        assert!(
            note.starts_with(
                "[h2]1.0.0 (2026-01-01)[/h2]\nThe short version.\n[b]Empires[/b]\n[list]\n[*]Give systems away.\n[/list]\n\nEvery change: [url="
            ),
            "{note}"
        );
        assert!(!note.contains("Earlier versions"));
    }

    #[test]
    fn a_note_that_fits_has_no_changelog_link() {
        let note = change_note(CHANGELOG, v("0.0.1"), v("0.3.0"), true).unwrap();
        assert!(note.len() <= MAX_CHANGE_NOTE_BYTES);
        assert!(!note.contains("CHANGELOG.md"));
    }

    #[test]
    fn converts_links_bold_and_backticks() {
        let changelog = "\
## [1.0.0] - 2026-01-01

A [guide](https://example.com/guide) with **bold** and `code`.

### Added

- `sgf export` names a [scenario](https://example.com/s) after
  the output file, **always**.
";
        let note = change_note(changelog, v("0.9.0"), v("1.0.0"), true).unwrap();
        let body: Vec<&str> = note.lines().skip(1).take(5).collect();
        assert_eq!(
            body,
            [
                "A [url=https://example.com/guide]guide[/url] with [b]bold[/b] and code.",
                "[h3]Added[/h3]",
                "[list]",
                "[*]sgf export names a [url=https://example.com/s]scenario[/url] after the output file, [b]always[/b].",
                "[/list]",
            ]
        );
    }

    #[test]
    fn nests_an_indented_bullet_under_the_one_before_it() {
        let changelog = "## [1.0.0] - 2026-01-01

### Added

- Open the system view.
  - Planets show their surface,
    lit from their star.
  - Stars show their `class`.
- Add system lists Sol.
";
        let note = change_note(changelog, v("0.9.0"), v("1.0.0"), true).unwrap();
        let body: Vec<&str> = note.lines().skip(1).take(9).collect();
        assert_eq!(
            body,
            [
                "[h3]Added[/h3]",
                "[list]",
                "[*]Open the system view.",
                "[list]",
                "[*]Planets show their surface, lit from their star.",
                "[*]Stars show their class.",
                "[/list]",
                "[*]Add system lists Sol.",
                "[/list]",
            ]
        );
    }

    #[test]
    fn backfill_takes_each_version_alone_oldest_first() {
        assert_eq!(
            versions_between(CHANGELOG, v("0.1.0"), v("0.3.0")),
            [v("0.1.0"), v("0.2.0"), v("0.2.1"), v("0.3.0")]
        );
        let note = version_note(CHANGELOG, v("0.2.1"), true).unwrap();
        let headings: Vec<&str> = note.lines().filter(|l| l.starts_with("[h2]")).collect();
        assert_eq!(headings, ["[h2]0.2.1 (2026-02-15)[/h2]"]);
        let undated = version_note(CHANGELOG, v("0.1.0"), false).unwrap();
        assert!(undated.starts_with("[h2]0.1.0[/h2]\n"));
        assert!(!undated.contains("releases/tag"));
    }

    #[test]
    fn unpaired_markup_is_left_alone() {
        assert_eq!(inline("a ** b [c] (d) [e]"), "a ** b [c] (d) [e]");
    }

    #[test]
    fn lines_outside_the_subset_are_paragraph_text() {
        let changelog = "## [1.0.0] - 2026-01-01

#### Added
* A star bullet.

- A bullet.
wrapped at the margin.

  - An indented bullet with no list.
";
        let note = change_note(changelog, v("0.9.0"), v("1.0.0"), false).unwrap();
        let body: Vec<&str> = note.lines().skip(1).collect();
        assert_eq!(
            body,
            [
                "#### Added * A star bullet.",
                "[list]",
                "[*]A bullet.",
                "[/list]",
                "wrapped at the margin.",
                "- An indented bullet with no list.",
            ]
        );
    }

    #[test]
    fn every_released_section_of_the_changelog_converts() {
        let changelog = include_str!("../../../CHANGELOG.md");
        let released = sections(changelog);
        assert!(released.len() > 10, "{} sections", released.len());
        for section in &released {
            // A summary may have paragraphs, so only the lists under it are checked.
            let body = &section.body[section.summary().map_or(0, <[_]>::len)..];
            let note = section.to_bbcode(body);
            let bullets = body
                .iter()
                .filter(|line| line.starts_with("- ") || line.starts_with("  - "))
                .count();
            assert_eq!(note.matches("[*]").count(), bullets, "{}", section.version);
            // A plain line may only label the list under it, as "Saves" does.
            let lines: Vec<&str> = note.lines().collect();
            let stray = lines
                .iter()
                .enumerate()
                .find(|&(i, line)| !line.starts_with('[') && lines.get(i + 1) != Some(&"[list]"));
            assert_eq!(stray, None, "{} has text outside a list", section.version);
        }
    }
}
