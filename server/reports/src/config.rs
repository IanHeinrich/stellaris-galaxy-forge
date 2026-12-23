//! The settings, read from the environment once at start.

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use reqwest::Url;
use reqwest::header::HeaderValue;

use crate::clock::DAY;

const MIB: u64 = 1024 * 1024;

pub struct Config {
    pub listen: SocketAddr,
    pub data: PathBuf,
    pub accept_reports: bool,
    pub allow_missing_client_ip: bool,
    pub github: GitHub,
    pub robot_check: Option<Arc<RobotCheck>>,
    pub limits: Limits,
    /// How often the background tasks look for work.
    pub tick: Duration,
    /// GitHub asks for a second between issues.
    pub issue_gap: Duration,
}

pub struct GitHub {
    pub api: String,
    pub repo: String,
    pub token: Secret,
}

pub struct RobotCheck {
    /// Scheme and host of this server as a browser sees it, without a final slash.
    pub origin: String,
    pub host: String,
    pub site_key: String,
    pub secret: Secret,
    pub verify_url: String,
}

/// A value that must not reach a log, so it has no `Debug` or `Display`.
pub struct Secret(String);

impl Secret {
    pub fn expose(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Limits {
    pub reports_per_hour: usize,
    pub reports_per_day: usize,
    /// For an IPv6 /48, on top of the limits for each /64 in it.
    pub network_reports_per_day: usize,
    pub file_bytes_per_day: u64,
    pub requests_per_connection: usize,
    pub tickets_per_hour: usize,
    pub open_tickets: usize,
    /// Seconds.
    pub ticket_life: u64,

    pub total_reports_per_hour: usize,
    pub total_reports_per_day: u64,
    pub total_file_bytes_per_day: u64,
    pub held_file_bytes: u64,
    pub min_free_disk: u64,
    /// Seconds.
    pub keep_reports: u64,

    pub report_file_bytes: u64,
    pub log_bytes: u64,

    pub connections: usize,
    pub uploads: usize,
    pub uploads_per_connection: usize,
    /// For the headers of any request, and for the whole of one without a file.
    pub request_time: Duration,
    /// An upload that brings less than [`UPLOAD_PROGRESS`] in this time has stalled.
    pub upload_idle: Duration,
    pub upload_time: Duration,
}

pub const UPLOAD_PROGRESS: u64 = 512 * 1024;
pub const TRIES_PER_FILE: u32 = 5;
pub const TRIES_PER_CHECK: u32 = 20;

pub const WHAT_CHARS: usize = 5_000;
pub const BEFORE_CHARS: usize = 5_000;
pub const CONTACT_CHARS: usize = 200;
pub const REPORT_CHARS: usize = 20_000;
pub const TAG_CHARS: usize = 40;
/// The text limits in four-byte characters, with room for JSON's escapes.
pub const BODY_BYTES: usize = 160 * 1024;

impl Default for Limits {
    fn default() -> Self {
        Self {
            reports_per_hour: 3,
            reports_per_day: 10,
            network_reports_per_day: 20,
            file_bytes_per_day: 200 * MIB,
            requests_per_connection: 8,
            tickets_per_hour: 20,
            open_tickets: 10_000,
            ticket_life: 30 * 60,
            total_reports_per_hour: 40,
            total_reports_per_day: 200,
            total_file_bytes_per_day: 1024 * MIB,
            held_file_bytes: 4096 * MIB,
            min_free_disk: 5120 * MIB,
            keep_reports: 90 * DAY,
            report_file_bytes: 60 * MIB,
            log_bytes: 2 * MIB,
            connections: 100,
            uploads: 8,
            uploads_per_connection: 2,
            request_time: Duration::from_secs(20),
            upload_idle: Duration::from_secs(30),
            upload_time: Duration::from_secs(20 * 60),
        }
    }
}

impl Config {
    /// Reads every setting through `lookup`. An empty value counts as not set.
    pub fn read(lookup: impl Fn(&str) -> Option<String>) -> Result<Self, String> {
        let env = Env(&lookup);
        Ok(Self {
            listen: env
                .text("LISTEN")
                .unwrap_or_else(|| "0.0.0.0:8080".to_owned())
                .parse()
                .map_err(|_| "LISTEN must be an address and a port, like 0.0.0.0:8080")?,
            data: env
                .text("DATA_DIR")
                .unwrap_or_else(|| "/data".to_owned())
                .into(),
            accept_reports: env.switch("ACCEPT_REPORTS", true)?,
            allow_missing_client_ip: env.switch("ALLOW_MISSING_CLIENT_IP", false)?,
            github: GitHub::read(&env)?,
            robot_check: RobotCheck::read(&env)?.map(Arc::new),
            limits: Limits::read(&env)?,
            tick: Duration::from_secs(1),
            issue_gap: Duration::from_secs(1),
        })
    }
}

impl GitHub {
    fn read(env: &Env) -> Result<Self, String> {
        let repo = env.required("GITHUB_REPO")?;
        let name = |part: &str| {
            !part.is_empty()
                && part
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c))
        };
        if !repo
            .split_once('/')
            .is_some_and(|(owner, repo)| name(owner) && name(repo))
        {
            return Err("GITHUB_REPO must be an owner and a repository, like owner/name".into());
        }
        Ok(Self {
            api: env.url("GITHUB_API_URL", "https://api.github.com")?,
            repo,
            token: env.secret("GITHUB_TOKEN")?,
        })
    }
}

impl RobotCheck {
    fn read(env: &Env) -> Result<Option<Self>, String> {
        let verify_url = env.url(
            "TURNSTILE_VERIFY_URL",
            "https://challenges.cloudflare.com/turnstile/v0/siteverify",
        )?;
        let public_url = env.text("PUBLIC_URL");
        let site_key = env.text("TURNSTILE_SITE_KEY");
        let secret = env.text("TURNSTILE_SECRET");
        if !env.switch("ROBOT_CHECK", false)? {
            return Ok(None);
        }

        let needed = |name: &str| format!("{name} must be set when ROBOT_CHECK is true");
        let public_url = public_url.ok_or_else(|| needed("PUBLIC_URL"))?;
        let site_key = site_key.ok_or_else(|| needed("TURNSTILE_SITE_KEY"))?;
        let secret = secret.ok_or_else(|| needed("TURNSTILE_SECRET"))?;

        if !site_key
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "-_".contains(c))
        {
            return Err("TURNSTILE_SITE_KEY has a character a site key can't have".into());
        }
        let bad_url = || "PUBLIC_URL must be like https://reports.example.com, with no path";
        let url = Url::parse(&public_url).map_err(|_| bad_url())?;
        let host = url.host_str().ok_or_else(bad_url)?.to_owned();
        let local = ["localhost", "127.0.0.1"].contains(&host.as_str());
        let scheme_ok = url.scheme() == "https" || (url.scheme() == "http" && local);
        let bare = url.path() == "/" && url.query().is_none() && url.fragment().is_none();
        if !scheme_ok || !bare || !url.username().is_empty() {
            return Err(bad_url().into());
        }
        Ok(Some(Self {
            origin: url.origin().ascii_serialization(),
            host,
            site_key,
            secret: Secret(secret),
            verify_url,
        }))
    }
}

impl Limits {
    fn read(env: &Env) -> Result<Self, String> {
        let default = Self::default();
        Ok(Self {
            reports_per_hour: env.count("REPORTS_PER_HOUR", default.reports_per_hour)?,
            reports_per_day: env.count("REPORTS_PER_DAY", default.reports_per_day)?,
            network_reports_per_day: env
                .count("NETWORK_REPORTS_PER_DAY", default.network_reports_per_day)?,
            file_bytes_per_day: env.scaled("FILE_MB_PER_DAY", MIB, default.file_bytes_per_day)?,
            requests_per_connection: env
                .count("REQUESTS_PER_CONNECTION", default.requests_per_connection)?,
            total_reports_per_hour: env
                .count("TOTAL_REPORTS_PER_HOUR", default.total_reports_per_hour)?,
            tickets_per_hour: env.count("TICKETS_PER_HOUR", default.tickets_per_hour)?,
            open_tickets: env.count("OPEN_TICKETS", default.open_tickets)?,
            ticket_life: env.span("TICKET_MINUTES", 60, default.ticket_life)?,
            total_reports_per_day: env.scaled(
                "TOTAL_REPORTS_PER_DAY",
                1,
                default.total_reports_per_day,
            )?,
            total_file_bytes_per_day: env.scaled(
                "TOTAL_FILE_MB_PER_DAY",
                MIB,
                default.total_file_bytes_per_day,
            )?,
            held_file_bytes: env.scaled("HELD_FILE_MB", MIB, default.held_file_bytes)?,
            min_free_disk: env.scaled("MIN_FREE_DISK_MB", MIB, default.min_free_disk)?,
            keep_reports: env.span("KEEP_DAYS", DAY, default.keep_reports)?,
            report_file_bytes: env.scaled("REPORT_FILE_MB", MIB, default.report_file_bytes)?,
            log_bytes: env.scaled("LOG_MB", MIB, default.log_bytes)?,
            connections: env.count("CONNECTIONS", default.connections)?,
            uploads: env.count("UPLOADS", default.uploads)?,
            uploads_per_connection: env
                .count("UPLOADS_PER_CONNECTION", default.uploads_per_connection)?,
            request_time: env.duration("REQUEST_SECONDS", 1, default.request_time)?,
            upload_idle: env.duration("UPLOAD_IDLE_SECONDS", 1, default.upload_idle)?,
            upload_time: env.duration("UPLOAD_MINUTES", 60, default.upload_time)?,
        })
    }
}

/// Error messages name the setting and never its value, because two of them are secrets.
struct Env<'a>(&'a dyn Fn(&str) -> Option<String>);

impl Env<'_> {
    fn text(&self, name: &str) -> Option<String> {
        (self.0)(name)
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
    }

    fn required(&self, name: &str) -> Result<String, String> {
        self.text(name).ok_or_else(|| format!("{name} must be set"))
    }

    fn secret(&self, name: &str) -> Result<Secret, String> {
        let value = self.required(name)?;
        HeaderValue::from_str(&value)
            .map_err(|_| format!("{name} has a character a token can't have"))?;
        Ok(Secret(value))
    }

    fn switch(&self, name: &str, default: bool) -> Result<bool, String> {
        match self.text(name).as_deref() {
            None => Ok(default),
            Some("true") => Ok(true),
            Some("false") => Ok(false),
            Some(_) => Err(format!("{name} must be true or false")),
        }
    }

    fn url(&self, name: &str, default: &str) -> Result<String, String> {
        let value = self.text(name).unwrap_or_else(|| default.to_owned());
        match Url::parse(&value) {
            Ok(url) if ["http", "https"].contains(&url.scheme()) => {
                Ok(value.trim_end_matches('/').to_owned())
            }
            _ => Err(format!("{name} must be an http or https address")),
        }
    }

    /// A whole number of `unit`s, 0 allowed, as `unit` times the number.
    fn scaled(&self, name: &str, unit: u64, default: u64) -> Result<u64, String> {
        match self.text(name) {
            None => Ok(default),
            Some(value) => value
                .parse::<u64>()
                .ok()
                .and_then(|number| number.checked_mul(unit))
                .ok_or_else(|| format!("{name} must be a whole number")),
        }
    }

    fn span(&self, name: &str, unit: u64, default: u64) -> Result<u64, String> {
        match self.scaled(name, unit, default)? {
            0 => Err(format!("{name} must be at least 1")),
            // Ten thousand days, so that adding it to a time can't overflow.
            span if span > 10_000 * DAY => Err(format!("{name} is too large")),
            span => Ok(span),
        }
    }

    fn duration(&self, name: &str, unit: u64, default: Duration) -> Result<Duration, String> {
        self.span(name, unit, default.as_secs())
            .map(Duration::from_secs)
    }

    fn count(&self, name: &str, default: usize) -> Result<usize, String> {
        let value = self.scaled(name, 1, default as u64)?;
        match u32::try_from(value) {
            Ok(0) => Err(format!("{name} must be at least 1")),
            Ok(value) => Ok(value as usize),
            Err(_) => Err(format!("{name} is too large")),
        }
    }
}
