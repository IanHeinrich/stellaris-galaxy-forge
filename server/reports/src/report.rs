//! What a player sends, checked once on the way in.

use serde::{Deserialize, Serialize};

use crate::config::{BEFORE_CHARS, CONTACT_CHARS, REPORT_CHARS, TAG_CHARS, WHAT_CHARS};
use crate::refusal::Refusal;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Place {
    App,
    Game,
}

#[derive(Deserialize)]
pub struct Sent {
    what: String,
    before: Option<String>,
    place: Place,
    contact: Option<String>,
    report: String,
    language: String,
    app_version: String,
}

/// `report.json`. The connection it came from is left out on purpose.
#[derive(Serialize, Deserialize)]
pub struct Report {
    /// Seconds since 1970, and the same time for a person to read.
    pub received: u64,
    pub received_at: String,
    pub place: Place,
    pub app_version: String,
    pub language: String,
    pub contact: Option<String>,
    pub what: String,
    pub before: Option<String>,
    pub report: String,
}

impl Sent {
    pub fn check(self, now: u64) -> Result<Report, Refusal> {
        within(&self.what, WHAT_CHARS)?;
        within(&self.report, REPORT_CHARS)?;
        if is_blank(&self.what) {
            return Err(Refusal::Blank);
        }
        Ok(Report {
            received: now,
            received_at: crate::clock::stamp(now),
            place: self.place,
            app_version: tag(self.app_version)?,
            language: tag(self.language)?,
            contact: optional(self.contact, CONTACT_CHARS)?,
            before: optional(self.before, BEFORE_CHARS)?,
            what: self.what,
            report: self.report,
        })
    }
}

/// A version or a language. The narrow alphabet keeps markup out of the issue's own lines.
pub fn tag(text: String) -> Result<String, Refusal> {
    within(&text, TAG_CHARS)?;
    let ok = !text.is_empty()
        && text
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "-_.+".contains(c));
    if ok { Ok(text) } else { Err(Refusal::Invalid) }
}

fn optional(text: Option<String>, limit: usize) -> Result<Option<String>, Refusal> {
    let Some(text) = text else { return Ok(None) };
    within(&text, limit)?;
    Ok(Some(text).filter(|text| !is_blank(text)))
}

fn within(text: &str, limit: usize) -> Result<(), Refusal> {
    if text.chars().count() > limit {
        return Err(Refusal::TooLarge);
    }
    Ok(())
}

fn is_blank(text: &str) -> bool {
    text.chars().all(|c| c.is_whitespace() || is_hidden(c))
}

/// Control characters, and the invisible ones that reorder text. The joiners stay, because some
/// scripts and emoji need them.
pub fn is_hidden(c: char) -> bool {
    c.is_control()
        || matches!(c, '\u{200b}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{2069}' | '\u{feff}')
}
