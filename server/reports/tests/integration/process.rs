//! The program itself: its settings, and what it writes where.

use std::collections::BTreeSet;
use std::fs;
use std::io::{BufRead, BufReader, Read};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::Mutex;

use forge_reports::clock;
use forge_reports::config::{Config, Limits};
use serde_json::json;

use crate::harness::*;

const PROGRAM: &str = env!("CARGO_BIN_EXE_forge-reports");

fn read(settings: &[(&str, &str)]) -> Result<Config, String> {
    Config::read(|name| {
        let set = settings.iter().rev().find(|(set, _)| *set == name);
        set.map(|(_, value)| (*value).to_owned())
    })
}

fn all_bytes(folder: &Path) -> Vec<u8> {
    let mut bytes = Vec::new();
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        bytes.extend(path.to_str().unwrap().as_bytes());
        match path.is_dir() {
            true => bytes.extend(all_bytes(&path)),
            false => bytes.extend(fs::read(&path).unwrap()),
        }
    }
    bytes
}

#[tokio::test]
async fn addresses_and_secrets_reach_neither_the_disk_nor_the_log() {
    let data = tempfile::TempDir::new().unwrap();
    let mut server = Command::new(PROGRAM)
        .env("LISTEN", "127.0.0.1:0")
        .env("DATA_DIR", data.path())
        .env("GITHUB_REPO", "someone/private")
        .env("GITHUB_TOKEN", TOKEN)
        // Nothing listens there, so making the issue fails and is logged.
        .env("GITHUB_API_URL", "http://127.0.0.1:1")
        .env("TURNSTILE_SECRET", TURNSTILE_SECRET)
        .env("MIN_FREE_DISK_MB", "0")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut out = BufReader::new(server.stdout.take().unwrap());
    let mut log = String::new();
    while !log.contains("listening on") {
        assert!(out.read_line(&mut log).unwrap() > 0, "{log}");
    }
    let address = log.trim().rsplit(' ').next().unwrap().to_owned();
    assert!(
        Command::new(PROGRAM)
            .arg("health")
            .env("LISTEN", &address)
            .env("GITHUB_REPO", "someone/private")
            .env("GITHUB_TOKEN", TOKEN)
            .status()
            .unwrap()
            .success()
    );

    let client = reqwest::Client::new();
    let ask = |method: &str, path: &str| {
        client
            .request(method.parse().unwrap(), format!("http://{address}{path}"))
            .header("X-Client-IP", ADDRESS)
    };
    let ticket = ask("POST", "/v1/tickets").json(&json!({ "app_version": "0.31.2" }));
    let ticket = ticket.send().await.unwrap().text().await.unwrap();
    let ticket: serde_json::Value = serde_json::from_str(&ticket).unwrap();
    let ticket = ticket["ticket"].as_str().unwrap();
    for request in [
        ask("POST", "/v1/report").json(&report()),
        ask("PUT", "/v1/report/files/log").body("log text"),
        ask("PUT", "/v1/report/files/backup").body(vec![0; 61 * 1024 * KB]),
        ask("POST", "/v1/report/done"),
        ask("POST", "/v1/elsewhere"),
    ] {
        let _ = request.bearer_auth(ticket).send().await;
    }
    let mut errors = BufReader::new(server.stderr.take().unwrap());
    errors.read_line(&mut log).unwrap();
    assert!(log.contains("no issue yet"), "{log}");
    server.kill().unwrap();
    out.read_to_string(&mut log).unwrap();
    errors.read_to_string(&mut log).unwrap();
    server.wait().unwrap();

    let disk = String::from_utf8_lossy(&all_bytes(data.path())).into_owned();
    assert!(disk.contains("log text") && disk.contains("someone@example.com"));
    for private in [ADDRESS, TOKEN, TURNSTILE_SECRET, ticket] {
        assert!(!log.contains(private), "{private} in {log}");
        assert!(!disk.contains(private), "{private} on the disk");
    }
    assert!(!log.contains("someone@example.com"));
}

#[test]
fn an_overdue_issue_and_filling_space_are_said_once_each() {
    let data = tempfile::TempDir::new().unwrap();
    let hours_ago = (clock::system())() - 3 * HOUR;
    let folder = format!("{}-GF-ACDEFG", clock::date(hours_ago));
    let folder = data.path().join(folder);
    fs::create_dir(&folder).unwrap();
    let mut stored = report();
    stored["received"] = hours_ago.into();
    stored["received_at"] = clock::stamp(hours_ago).into();
    fs::write(folder.join("report.json"), stored.to_string()).unwrap();
    fs::write(folder.join("document.sav"), vec![0; 900 * 1024]).unwrap();

    let mut server = Command::new(PROGRAM)
        .env("LISTEN", "127.0.0.1:0")
        .env("DATA_DIR", data.path())
        .env("GITHUB_REPO", "someone/private")
        .env("GITHUB_TOKEN", TOKEN)
        .env("HELD_FILE_MB", "1")
        .env("GITHUB_API_URL", "http://127.0.0.1:1")
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // Long enough for the task to come round a few times.
    std::thread::sleep(std::time::Duration::from_secs(3));
    server.kill().unwrap();
    let log = server.wait_with_output().unwrap().stderr;
    let log = String::from_utf8(log).unwrap();
    let line = "issues are stuck: GF-ACDEFG has waited 3 h for its issue, 1 in all are waiting";
    assert_eq!(log.matches(line).count(), 1, "{log}");
    let line = "files are filling up: 87% of the space for them is used";
    assert_eq!(log.matches(line).count(), 1, "{log}");
}

#[test]
fn a_bad_setting_stops_the_start_and_names_itself() {
    let good = [("GITHUB_REPO", "a/b"), ("GITHUB_TOKEN", "secret-value")];
    assert!(read(&good).is_ok());
    let missing = read(&good[..1]).err().unwrap();
    assert!(missing.contains("GITHUB_TOKEN"), "{missing}");
    for (name, value) in [
        ("GITHUB_REPO", "just-a-name"),
        ("GITHUB_REPO", "a/b/../c"),
        ("GITHUB_TOKEN", "secret-value\nwith a line"),
        ("GITHUB_API_URL", "api.github.com"),
        ("LISTEN", "8080"),
        ("ACCEPT_REPORTS", "yes"),
        ("REPORTS_PER_HOUR", "0"),
        ("REPORTS_PER_HOUR", "many"),
        ("HELD_FILE_MB", "99999999999999999999"),
        ("HELD_FILE_MB", "18446744073709551615"),
        ("KEEP_DAYS", "99999999"),
    ] {
        let mut settings = good.to_vec();
        settings.push((name, value));
        let problem = read(&settings)
            .err()
            .unwrap_or_else(|| panic!("{name}={value}"));
        assert!(problem.contains(name), "{problem}");
        assert!(!problem.contains("secret-value"), "{problem}");
    }

    let check = [
        ("ROBOT_CHECK", "true"),
        ("PUBLIC_URL", "https://reports.example.com"),
        ("TURNSTILE_SITE_KEY", "key"),
        ("TURNSTILE_SECRET", "secret-value"),
    ];
    assert!(read(&[&good[..], &check].concat()).is_ok());
    for (name, value) in [
        ("PUBLIC_URL", ""),
        ("PUBLIC_URL", "http://reports.example.com"),
        ("PUBLIC_URL", "https://reports.example.com/path"),
        ("TURNSTILE_SITE_KEY", "\"><script>"),
        ("TURNSTILE_SECRET", ""),
    ] {
        let settings = [&good[..], &check, &[(name, value)]].concat();
        let problem = read(&settings)
            .err()
            .unwrap_or_else(|| panic!("{name}={value}"));
        assert!(problem.contains(name), "{problem}");
    }

    let started = Command::new(PROGRAM).env_clear().output().unwrap();
    assert!(!started.status.success());
    let problem = String::from_utf8(started.stderr).unwrap();
    assert!(problem.contains("GITHUB_REPO must be set"), "{problem}");
}

#[test]
fn the_example_file_lists_every_setting_with_its_default() {
    let example = include_str!("../../.env.example");
    let lines = example.lines().filter(|line| !line.starts_with('#'));
    let listed: Vec<(&str, &str)> = lines.filter_map(|line| line.split_once('=')).collect();

    let asked = Mutex::new(BTreeSet::new());
    let config = Config::read(|name| {
        asked.lock().unwrap().insert(name.to_owned());
        let set = listed.iter().find(|(listed, _)| *listed == name);
        let value = set.map(|(_, value)| (*value).to_owned());
        let needed = ["GITHUB_REPO", "GITHUB_TOKEN"].contains(&name);
        value.map(|value| if needed { "a/b".to_owned() } else { value })
    });
    let config = config.unwrap_or_else(|problem| panic!("{problem}"));
    assert!(config.limits == Limits::default());
    assert!(config.accept_reports && !config.allow_missing_client_ip);
    assert!(config.robot_check.is_none());

    let mut listed: BTreeSet<String> = listed.iter().map(|(name, _)| (*name).to_owned()).collect();
    assert!(listed.remove("FORGE_REPORTS_TAG"), "compose.yaml reads it");
    assert_eq!(listed, asked.into_inner().unwrap());
}
