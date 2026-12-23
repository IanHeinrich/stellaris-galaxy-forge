use std::fs;

use serde_json::{Value, json};

use crate::harness::*;

#[tokio::test]
async fn a_report_with_files_becomes_an_issue() {
    let host = Host::start().await;
    assert_eq!(health(&host).await, 200);

    let answer = host.ask_ticket().await.json();
    assert_eq!(answer["files"], true);
    assert_eq!(answer["max_total_bytes"], 60 * 1024 * 1024);
    assert_eq!(answer["check_url"], Value::Null);
    let ticket = answer["ticket"].as_str().unwrap().to_owned();
    assert!(ticket.len() >= 32);

    let current = host.request("GET", "/v1/tickets/current");
    let current = host.send(current.bearer_auth(&ticket)).await;
    assert_eq!(current.json(), json!({ "ready": true }));

    let answer = host.send_report(&ticket, &report()).await;
    assert_eq!(answer.status, 201);
    let number = answer.json()["number"].as_str().unwrap().to_owned();
    assert!(number.starts_with("GF-") && number.len() == 9, "{number}");

    let save = b"PK\x03\x04 a save".to_vec();
    for (kind, bytes) in [
        ("log", b"line".to_vec()),
        ("previous-log", vec![b'x'; 3 * KB]),
        ("document", save.clone()),
        ("backup", b"static_galaxy_scenario = {".to_vec()),
        ("game-log", b"PK\x03\x04 is still a log".to_vec()),
    ] {
        let answer = host.send_file(&ticket, kind, bytes).await;
        assert_eq!(answer.status, 201, "{kind}: {}", answer.text);
    }
    host.settle().await;
    assert!(host.issues().is_empty(), "the issue waits for done");
    assert_eq!(host.done(&ticket).await.status, 200);

    let issue = host.wait_for_issues(1).await.remove(0);
    assert_eq!(
        issue.title,
        format!("{number}: The map is blank after I move a system")
    );
    let expected = format!(
        "- Where: in Galaxy Forge
- App version: `0.31.2`
- Language: `en`
- Received: 2026-12-22T12:00:00Z
- Folder: `2026-12-22-{number}`
- Contact detail: given, in report.json
- File: `log.txt`, 4 bytes
- File: `previous-log.txt`, 3 KB
- File: `document.sav`, 11 bytes
- File: `backup.txt`, 26 bytes
- File: `game-log.txt`, 19 bytes

### What went wrong

```text
The map is blank after I move a system
```

### Just before

```text
Moved Sol
```

### Report

```text
Galaxy Forge 0.31.2
Windows 11
```
"
    );
    assert_eq!(issue.body, expected);

    let folder = host.folder(&number);
    assert_eq!(
        folder.file_name().unwrap(),
        &*format!("2026-12-22-{number}")
    );
    assert_eq!(fs::read(folder.join("document.sav")).unwrap(), save);
    let stored: Value =
        serde_json::from_slice(&fs::read(folder.join("report.json")).unwrap()).unwrap();
    for field in ["what", "before", "place", "contact", "report", "language"] {
        assert_eq!(stored[field], report()[field], "{field}");
    }
    assert_eq!(stored["received"], NOON);
}

#[tokio::test]
async fn a_repeated_report_gets_the_same_number_and_stores_nothing() {
    let host = Host::start().await;
    let (ticket, number) = host.new_report(&report()).await;

    let repeat = host
        .send_report(&ticket, &report_with("what", "Again"))
        .await;
    assert_eq!(repeat.status, 201);
    assert_eq!(repeat.json()["number"], *number);

    host.done(&ticket).await;
    assert_eq!(host.done(&ticket).await.status, 200, "done can be repeated");
    let repeat = host.send_report(&ticket, &report()).await;
    assert_eq!(repeat.json()["number"], *number, "after done too");

    assert_eq!(host.folders(), 1);
    host.wait_for_issues(1).await;
}

#[tokio::test]
async fn two_copies_of_a_report_at_once_store_one() {
    let host = Host::start().await;
    let ticket = host.ticket().await;
    let sent = report();
    let (first, second) = tokio::join!(
        host.send_report(&ticket, &sent),
        host.send_report(&ticket, &sent)
    );
    for answer in [first, second] {
        assert!(
            answer.status == 201 || answer.error() == error(503, "busy"),
            "{}",
            answer.text
        );
    }
    assert_eq!(host.folders(), 1);
}

#[tokio::test]
async fn a_ticket_must_be_known_and_fresh() {
    let host = Host::start().await;
    let no_ticket = host.request("POST", "/v1/report").json(&report());
    assert_eq!(host.send(no_ticket).await.error(), error(401, "ticket"));
    let unknown = host.send_report(&"0".repeat(40), &report()).await;
    assert_eq!(unknown.error(), error(401, "ticket"));

    let ticket = host.ticket().await;
    host.pass(30 * MINUTE - 1);
    let current = host.request("GET", "/v1/tickets/current");
    let current = host.send(current.bearer_auth(&ticket)).await;
    assert_eq!(current.json(), json!({ "ready": true }));

    host.pass(1);
    let expired = host.send_report(&ticket, &report()).await;
    assert_eq!(expired.error(), error(401, "ticket"));
    let file = host.send_file(&ticket, "log", b"x".to_vec()).await;
    assert_eq!(file.error(), error(401, "ticket"));
    assert_eq!(host.done(&ticket).await.error(), error(401, "ticket"));
    assert_eq!(host.folders(), 0);
}

#[tokio::test]
async fn bad_reports_are_refused_and_leave_the_ticket_usable() {
    let host = Host::start().await;
    let ticket = host.ticket().await;
    let cases = [
        (report_with("what", " \n\t\u{200b}\u{202e}"), 400, "blank"),
        (report_with("what", "x".repeat(5_001)), 413, "too_large"),
        (report_with("before", "x".repeat(5_001)), 413, "too_large"),
        (report_with("contact", "x".repeat(201)), 413, "too_large"),
        (report_with("report", "x".repeat(20_001)), 413, "too_large"),
        (
            report_with("report", "x".repeat(200 * KB)),
            413,
            "too_large",
        ),
        (report_with("language", "x".repeat(41)), 413, "too_large"),
        (report_with("language", "` @someone"), 400, "invalid"),
        (report_with("app_version", ""), 400, "invalid"),
        (report_with("place", "elsewhere"), 400, "invalid"),
        (report_with("what", Value::Null), 400, "invalid"),
    ];
    for (sent, status, code) in cases {
        let answer = host.send_report(&ticket, &sent).await;
        assert_eq!(answer.error(), error(status, code));
    }
    let not_json = host.request("POST", "/v1/report").bearer_auth(&ticket);
    let not_json = not_json.header("Content-Type", "application/json");
    let answer = host.send(not_json.body("{")).await;
    assert_eq!(answer.error(), error(400, "invalid"));
    assert_eq!(host.folders(), 0);

    // The longest report allowed, in the characters that take the most room.
    let mut longest = report();
    for (field, chars) in [
        ("what", 5_000),
        ("before", 5_000),
        ("contact", 200),
        ("report", 20_000),
    ] {
        longest[field] = "\u{1f30c}".repeat(chars).into();
    }
    let answer = host.send_report(&ticket, &longest).await;
    assert_eq!(answer.status, 201, "{}", answer.text);
}

#[tokio::test]
async fn optional_fields_may_be_missing_or_blank() {
    let host = Host::start().await;
    let mut sent = report_with("contact", "  ");
    sent.as_object_mut().unwrap().remove("before");
    let (ticket, _) = host.new_report(&sent).await;
    host.done(&ticket).await;
    let issue = host.wait_for_issues(1).await.remove(0);
    assert!(issue.body.contains("- Contact detail: not given\n"));
    assert!(issue.body.contains("- Files: none\n"));
    assert!(!issue.body.contains("Just before"));
}

#[tokio::test]
async fn a_closed_server_says_so() {
    let host = Setup::new().set("ACCEPT_REPORTS", "false").start().await;
    assert_eq!(health(&host).await, 200);
    let closed = error(503, "closed");
    assert_eq!(host.ask_ticket().await.error(), closed);
    assert_eq!(host.send_report("x", &report()).await.error(), closed);
    let file = host.send_file("x", "log", b"x".to_vec()).await;
    assert_eq!(file.error(), closed);
}

#[tokio::test]
async fn unknown_paths_and_methods_get_json_errors() {
    let host = Host::start().await;
    let answer = host.send(host.request("GET", "/v1/reports")).await;
    assert_eq!(answer.error(), error(404, "not_found"));
    let answer = host.send(host.request("GET", "/v1/report")).await;
    assert_eq!(answer.error(), error(405, "method_not_allowed"));
    assert_eq!(answer.headers["cache-control"], "no-store");
}
