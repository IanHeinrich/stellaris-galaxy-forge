//! Sending a bug report to a stand-in for the report server: what goes, in which order, and
//! what the player is told when it doesn't.

mod stand_in;

use std::net::TcpListener;
use std::sync::Arc;
use std::time::Duration;

use serde_json::{Value, json};
use sgf_app_lib::bug_report::{self, BugReportState, Origin};
use sgf_app_lib::views::BugReportOutcome;
use tauri::{Manager, Url};

use crate::common::{SAMPLE, invoke, open, webview};
use stand_in::*;

#[test]
fn a_report_arrives_with_the_text_first_and_every_file_as_it_is() {
    let app = App::new(|_, _| None);
    let app_version = app.w.app_handle().package_info().version.to_string();
    let outcome = app.send(&EVERY_FILE);

    assert_eq!(outcome, sent(&[]));
    assert_eq!(
        app.server.routes(),
        [
            TICKETS,
            REPORT,
            LOG,
            PREVIOUS_LOG,
            GAME_LOG,
            DOCUMENT,
            BACKUP,
            DONE
        ]
    );
    assert_eq!(
        app.server.json(TICKETS),
        json!({ "app_version": app_version })
    );
    assert_eq!(
        app.server.json(REPORT),
        json!({
            "what": WHAT, "before": null, "place": "game", "contact": CONTACT,
            "report": "- Galaxy Forge 1.0\n", "language": "en", "app_version": app_version,
        })
    );
    assert_eq!(
        app.server.body(DOCUMENT),
        std::fs::read(&app.save).unwrap(),
        "the save as it is on disk"
    );
    assert_eq!(app.server.body(BACKUP), std::fs::read(SAMPLE).unwrap());
    let game_log = String::from_utf8(app.server.body(GAME_LOG)).unwrap();
    assert!(!game_log.contains("Ann Lee"), "{game_log}");
    assert!(game_log.contains("Bad file: ~"), "{game_log}");
    assert!(
        String::from_utf8(app.server.body(LOG))
            .unwrap()
            .contains("Galaxy Forge")
    );

    for request in app.server.requests.lock().unwrap().iter() {
        let route = &request.route;
        let ticket = request.header("authorization");
        assert_eq!(ticket.is_some(), route != TICKETS, "{route}");
        assert_eq!(request.header("transfer-encoding"), None, "{route}");
        for name in ["Ann", "2210", ".sav", "error.log"] {
            assert!(!request.head.contains(name), "{}", request.head);
        }
    }
    let copies = std::fs::read_dir(app.dir.path().join("copies")).unwrap();
    let copies: Vec<_> = copies.map(|copy| copy.unwrap().file_name()).collect();
    assert_eq!(copies, ["lock"]);
    let sending = app.phases("sending");
    let (first, last) = (&sending[0], sending.last().unwrap());
    assert_eq!(first["sent"], 0);
    assert_eq!(last["sent"], last["total"]);
    let bytes: usize = [REPORT, LOG, PREVIOUS_LOG, GAME_LOG, DOCUMENT, BACKUP]
        .map(|route| app.server.body(route).len())
        .iter()
        .sum();
    assert_eq!(last["total"], bytes);

    let log = app.log();
    assert!(log.contains(&format!("Bug report {NUMBER} sent")), "{log}");
    for secret in [CONTACT, TICKET, WHAT] {
        assert!(!log.contains(secret), "{log}");
    }
}

#[test]
fn a_file_is_offered_only_when_it_is_there_and_goes_only_when_it_is_ticked() {
    let app = App::new(|_, _| None);
    let kinds: Vec<Value> = app
        .files()
        .iter()
        .map(|file| file["kind"].clone())
        .collect();
    assert_eq!(kinds, EVERY_FILE);
    let document = &app.files()[3];
    assert_eq!(document["name"], "2210.01.01.sav");
    assert_eq!(
        document["size"],
        std::fs::metadata(&app.save).unwrap().len()
    );

    app.edit_and_save(-140.0);
    let backup = app.offered("backup").unwrap();
    let before = std::fs::read(SAMPLE).unwrap();
    assert_eq!(std::fs::read(&backup).unwrap(), before, "not the newest");
    let keep = json!({ "backup": backup, "keep": true });
    invoke::<Value>(&app.w, "keep_backup", keep).expect("keep it");
    let backup = app.offered("backup").expect("under its new name");
    assert_eq!(std::fs::read(&backup).unwrap(), before);

    std::fs::remove_file(app.user.join("logs/error.log")).unwrap();
    open(&app.w, &app.save);
    let kinds: Vec<Value> = app
        .files()
        .iter()
        .map(|file| file["kind"].clone())
        .collect();
    assert_eq!(kinds, ["log", "previous-log", "document"], "opened anew");

    assert_eq!(app.send(&["log", "backup"]), sent(&[("backup", "failed")]));
    assert_eq!(app.server.routes(), [TICKETS, REPORT, LOG, DONE]);
}

#[test]
fn a_file_that_fails_is_tried_again_once_and_keeps_nothing_else_back() {
    let app = App::new(|route, nth| match (route, nth) {
        (LOG, 1) => refusal(500, "server_error"),
        (PREVIOUS_LOG, 1) => Some(Answer::HangUp),
        // The first try had arrived after all.
        (PREVIOUS_LOG, 2) => refusal(409, "already_sent"),
        (GAME_LOG, _) => Some(Answer::Empty(502)),
        (DOCUMENT, _) => Some(Answer::Empty(413)),
        _ => None,
    });
    let missing = [("game-log", "failed"), ("document", "too_large")];
    assert_eq!(app.send(&EVERY_FILE), sent(&missing));
    let tries = [LOG, PREVIOUS_LOG, GAME_LOG, DOCUMENT, BACKUP, DONE];
    assert_eq!(
        tries.map(|route| app.server.count(route)),
        [2, 2, 2, 1, 1, 1]
    );
    let log = app.log();
    let said = "game-log not sent: refused with 502, document not sent: refused with 413";
    assert!(log.contains(said), "{log}");
}

#[test]
fn a_ticket_lost_before_the_report_is_replaced_once() {
    let app = App::new(|route, nth| match (route, nth) {
        (REPORT, 1) => refusal(401, "ticket"),
        _ => None,
    });
    assert_eq!(app.send(&["log"]), sent(&[]));
    let routes = [TICKETS, REPORT, TICKETS, REPORT, LOG, DONE];
    assert_eq!(app.server.routes(), routes);

    let app = App::new(|route, _| match route {
        REPORT => refusal(401, "ticket"),
        _ => None,
    });
    let outcome = app.send(&["log"]);
    assert_eq!(outcome, not_sent(json!({ "reason": "server_error" })));
    assert_eq!(app.server.routes(), [TICKETS, REPORT, TICKETS, REPORT]);
}

#[test]
fn a_ticket_lost_after_the_report_loses_the_files_and_sends_no_second_report() {
    let app = App::new(|route, _| match route {
        PREVIOUS_LOG => refusal(401, "ticket"),
        _ => None,
    });
    let missing = [("previous-log", "failed"), ("document", "failed")];
    let outcome = app.send(&["log", "previous-log", "document"]);
    assert_eq!(outcome, sent(&missing));
    let routes = [TICKETS, REPORT, LOG, PREVIOUS_LOG, DONE];
    assert_eq!(app.server.routes(), routes);
}

#[test]
fn a_lost_answer_or_a_busy_server_is_asked_again() {
    let busy = || {
        let busy = json!({ "error": "busy", "retry_after": 1 });
        Some(Answer::Json(503, busy))
    };
    let app = App::new(move |route, nth| match (route, nth) {
        (REPORT, 1) => Some(Answer::HangUp),
        (TICKETS | LOG, 1 | 2) => busy(),
        (PREVIOUS_LOG, _) => busy(),
        _ => None,
    });
    let outcome = app.send(&["log", "previous-log", "document"]);
    assert_eq!(outcome, sent(&[("previous-log", "failed")]));
    let tries = [TICKETS, REPORT, LOG, PREVIOUS_LOG, DOCUMENT, DONE];
    assert_eq!(
        tries.map(|route| app.server.count(route)),
        [3, 2, 3, 3, 1, 1]
    );
}

#[test]
fn a_refused_report_says_why() {
    let said = |code: &str, seconds: u32| json!({ "error": code, "retry_after": seconds });
    let later =
        |reason: &str, seconds: Option<u32>| json!({ "reason": reason, "retry_after": seconds });
    let error = json!({ "reason": "server_error" });
    for (status, answer, failure) in [
        (
            429,
            said("too_many_requests", 1800),
            later("too_many_reports", Some(1800)),
        ),
        (
            429,
            said("too_many_this_hour", 900),
            later("unavailable", Some(900)),
        ),
        (
            429,
            said("too_many_today", 7200),
            later("unavailable", Some(7200)),
        ),
        (
            429,
            json!({ "error": "tea_time" }),
            later("unavailable", None),
        ),
        (
            503,
            said("tea_time", 3600),
            later("unavailable", Some(3600)),
        ),
        (
            503,
            json!({ "error": "closed" }),
            json!({ "reason": "closed" }),
        ),
        (400, json!({ "error": "invalid" }), error.clone()),
        (200, json!({}), error),
    ] {
        let said = answer.clone();
        let app = App::new(move |_, _| Some(Answer::Json(status, answer.clone())));
        assert_eq!(app.send(&["log"]), not_sent(failure), "{said}");
        assert_eq!(app.server.routes(), [TICKETS], "{said}");
        assert!(app.log().contains("Bug report not sent"));
    }

    // From the proxy in front of a server that is down.
    let app = App::new(|_, _| Some(Answer::Empty(502)));
    assert_eq!(app.send(&[]), not_sent(later("unavailable", None)));
}

#[test]
fn a_redirect_is_not_followed() {
    let other = Server::start(Arc::new(|_, _| None));
    let to = other.base.join("v1/tickets").unwrap().to_string();
    let app = App::new(move |_, _| Some(Answer::Redirect(to.clone())));
    let failure = json!({ "reason": "server_error" });
    assert_eq!(app.send(&["log"]), not_sent(failure));
    assert!(other.routes().is_empty());
}

#[test]
fn a_server_out_of_reach_is_no_connection() {
    let app = App::new(|_, _| Some(Answer::HangUp));
    let failure = not_sent(json!({ "reason": "no_connection" }));
    assert_eq!(app.send(&["log"]), failure);

    let closed = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", closed.local_addr().unwrap());
    drop(closed);
    let w = webview();
    w.app_handle().state::<BugReportState>().send_to(Origin {
        base: Url::parse(&base).unwrap(),
        browse: Box::new(|_| false),
        second: SHORT,
    });
    assert_eq!(send(&w, &app.user, WHAT, &[]), failure);
}

#[test]
fn a_report_cancelled_during_a_file_counts_without_the_rest() {
    let app = App::new(|route, _| match route {
        DOCUMENT => Some(Answer::Stall),
        _ => None,
    });
    let files = ["log", "document", "backup"];
    let outcome = app.cancel_when(&files, "upload", |app| app.server.count(DOCUMENT) > 0);
    let missing = [("document", "cancelled"), ("backup", "cancelled")];
    assert_eq!(outcome, sent(&missing));
    assert_eq!(app.server.routes(), [TICKETS, REPORT, LOG, DOCUMENT, DONE]);
}

#[test]
fn nothing_new_is_asked_once_a_report_is_cancelled() {
    // Between two tries, and while an answer that would call for a new ticket is on its way.
    let slow_401 = || Some(Answer::Slow(Box::new(refusal(401, "ticket").unwrap())));
    let hang_up = || Some(Answer::HangUp);
    let answers: [fn() -> Option<Answer>; 2] = [hang_up, slow_401];
    for answer in answers {
        let app = App::waiting(Duration::from_secs(1), move |route, _| match route {
            REPORT => answer(),
            _ => None,
        });
        let outcome = app.cancel_when(&["log"], "report", |app| app.server.count(REPORT) > 0);
        assert_eq!(outcome, json!({ "outcome": "cancelled" }));
        std::thread::sleep(Duration::from_millis(1500));
        assert_eq!(app.server.routes(), [TICKETS, REPORT]);
    }
}

#[test]
fn a_report_whose_answer_was_on_its_way_when_cancelled_counts() {
    let app = App::new(|route, _| match route {
        REPORT => Some(Answer::Slow(Box::new(all_well(route)))),
        _ => None,
    });
    let outcome = app.cancel_when(&["log"], "report", |app| app.server.count(REPORT) > 0);
    assert_eq!(outcome, sent(&[("log", "cancelled")]));
    assert_eq!(app.server.routes(), [TICKETS, REPORT, DONE]);
}

#[test]
fn a_report_without_an_answer_is_sent_again_with_its_ticket_unless_it_changed() {
    for (what, tickets) in [(WHAT, 1), ("Something else", 2)] {
        let app = App::new(|route, nth| match (route, nth) {
            (REPORT, 1 | 2) => Some(Answer::HangUp),
            _ => None,
        });
        let failure = json!({ "reason": "no_connection" });
        assert_eq!(app.send(&["log"]), not_sent(failure));
        assert_eq!(app.server.routes(), [TICKETS, REPORT, REPORT]);
        assert_eq!(send(&app.w, &app.user, what, &["log"]), sent(&[]));
        assert_eq!(app.server.count(TICKETS), tickets, "{what}");
        assert_eq!(app.server.json(REPORT)["what"], what);

        app.send(&[]);
        assert_eq!(app.server.count(TICKETS), tickets + 1, "a new report");
    }
}

#[test]
fn a_report_sent_again_and_cancelled_while_its_files_are_copied_stays_here() {
    let app = App::new(|route, nth| match (route, nth) {
        (REPORT, 1 | 2) => Some(Answer::HangUp),
        _ => None,
    });
    let failure = json!({ "reason": "no_connection" });
    assert_eq!(app.send(&["log"]), not_sent(failure));

    let form = serde_json::from_value(form(WHAT, &["log"])).unwrap();
    // The game's log is looked for once the report is on its way, before anything is copied.
    let cancelled = bug_report::send(app.w.app_handle(), form, |app| {
        app.state::<BugReportState>().cancel();
        None
    });
    let outcome = tauri::async_runtime::block_on(cancelled).unwrap();
    assert_eq!(outcome, BugReportOutcome::Cancelled);
    assert_eq!(app.server.routes(), [TICKETS, REPORT, REPORT]);

    assert_eq!(app.send(&["log"]), sent(&[]));
    assert_eq!(app.server.count(TICKETS), 1, "the same report still");
}

#[test]
fn a_report_sent_again_and_cancelled_while_it_connects_stays_here() {
    let app = App::waiting(Duration::from_secs(1), |route, _| match route {
        REPORT => Some(Answer::HangUp),
        _ => None,
    });
    let failure = json!({ "reason": "no_connection" });
    assert_eq!(app.send(&["log"]), not_sent(failure));
    let before = [TICKETS, REPORT, REPORT];
    assert_eq!(app.server.routes(), before);

    app.server.stop_accepting();
    let started = app.phases("sending").len();
    let (w, user) = (app.w.clone(), app.user.clone());
    let sending = std::thread::spawn(move || send(&w, &user, WHAT, &["log"]));
    app.wait_for("text", |app| app.phases("sending").len() > started);
    std::thread::sleep(Duration::from_millis(100));
    invoke::<()>(&app.w, "cancel_bug_report", json!({})).expect("cancel");
    app.server.accept_again();
    assert_eq!(sending.join().unwrap(), json!({ "outcome": "cancelled" }));
    std::thread::sleep(Duration::from_secs(1));
    assert_eq!(app.server.routes(), before, "nothing went out");
}

#[test]
fn a_backup_that_does_not_hold_the_file_as_it_was_opened_is_not_offered() {
    let app = App::new(|_, _| None);
    let backups = || {
        std::fs::read_dir(app.save.parent().unwrap())
            .unwrap()
            .count()
    };

    let other = app.save.with_file_name("other.sav");
    std::fs::copy(SAMPLE, &other).unwrap();
    open(&app.w, &app.save);
    app.edit(-140.0);
    let before = backups();
    let over_other = json!({ "path": other, "force": false, "acceptMismatches": true });
    app.save("save_as", over_other);
    assert_eq!(backups(), before + 1);
    assert_eq!(app.offered("backup"), None, "of the file saved over");

    open(&app.w, &app.save);
    app.edit(-130.0);
    std::fs::copy(SAMPLE, &app.save).unwrap();
    app.save("save", json!({ "force": true, "acceptMismatches": true }));
    assert_eq!(app.offered("backup"), None, "of what another program wrote");

    open(&app.w, &app.save);
    app.edit_and_save(-120.0);
    let backup = app.offered("backup").expect("a backup");
    let restore = json!({ "path": app.save, "backup": backup, "discard": true });
    invoke::<Value>(&app.w, "restore_backup", restore).expect("restore");
    assert_eq!(app.offered("backup"), None, "of what was restored over");
}

#[test]
fn copies_an_earlier_run_left_are_deleted_unless_another_run_may_be_sending_them() {
    let dir = tempfile::tempdir().unwrap();
    let start = || {
        let state = BugReportState::default();
        state.copy_to(dir.path().to_owned());
        state
    };
    let left = dir.path().join("left");
    let running = start();
    std::fs::write(&left, "a save").unwrap();
    let second = start();
    assert!(left.exists());
    drop(running);
    let third = start();
    assert!(left.exists(), "the second still runs");
    drop((second, third));
    let _fourth = start();
    assert!(!left.exists());
}

/// A ticket whose robot check is on the page at `url`.
fn checked(url: &str) -> Option<Answer> {
    Some(ticket(json!({ "check_url": url })))
}

#[test]
fn a_robot_check_is_done_in_the_browser_before_the_report_goes() {
    let app = App::new(|route, nth| match (route, nth) {
        (TICKETS, _) => checked("{base}/check/5e5e"),
        (READY, 1) => Some(Answer::Json(200, json!({ "ready": false }))),
        (READY, 2) => Some(Answer::HangUp),
        _ => None,
    });
    assert_eq!(app.send(&["log"]), sent(&[]));
    let routes = [TICKETS, READY, READY, READY, REPORT, LOG, DONE];
    assert_eq!(app.server.routes(), routes);
    let page = app.server.base.join("check/5e5e").unwrap().to_string();
    assert_eq!(*app.browsed.lock().unwrap(), [page]);
    assert_eq!(app.phases("waiting_for_check").len(), 1);
    assert!(!app.log().contains("5e5e"));
}

#[test]
fn a_report_cancelled_during_the_robot_check_is_not_sent() {
    let app = App::new(|route, _| match route {
        TICKETS => checked("{base}/check/5e5e"),
        READY => Some(Answer::Json(200, json!({ "ready": false }))),
        _ => None,
    });
    let outcome = app.cancel_when(&["log"], "check", |app| {
        !app.phases("waiting_for_check").is_empty()
    });
    assert_eq!(outcome, json!({ "outcome": "cancelled" }));
    assert_eq!(app.server.count(REPORT), 0);
}

#[test]
fn a_robot_check_on_another_host_is_not_opened() {
    for page in ["https://example.com/check/5e5e", "file:///C:/a.exe", ""] {
        let app = App::new(move |route, _| match route {
            TICKETS => checked(page),
            _ => None,
        });
        let failure = json!({ "reason": "server_error" });
        assert_eq!(app.send(&["log"]), not_sent(failure), "{page}");
        assert!(app.browsed.lock().unwrap().is_empty(), "{page}");
        assert_eq!(app.server.routes(), [TICKETS], "{page}");
    }
}

#[test]
fn files_over_what_the_server_takes_stay_behind_but_never_the_logs() {
    let sample = std::fs::metadata(SAMPLE).unwrap().len();
    let too_large = |kinds: &[&'static str]| {
        let missing: Vec<_> = kinds.iter().map(|&kind| (kind, "too_large")).collect();
        sent(&missing)
    };
    for (room, outcome, last) in [
        (sample * 3 / 2, too_large(&["backup"]), DOCUMENT),
        (1, too_large(&["document", "backup"]), GAME_LOG),
    ] {
        let app = App::new(move |route, _| match route {
            TICKETS => Some(ticket(json!({ "max_total_bytes": room }))),
            _ => None,
        });
        assert_eq!(app.send(&EVERY_FILE), outcome);
        let routes = app.server.routes();
        assert_eq!(routes[routes.len() - 2], last);
        assert_eq!(app.server.count(PREVIOUS_LOG), 1);
    }

    let app = App::new(|route, _| match route {
        TICKETS => Some(ticket(json!({ "max_total_bytes": 0, "files": false }))),
        _ => None,
    });
    let missing = [("log", "server_full"), ("document", "server_full")];
    assert_eq!(app.send(&["log", "document"]), sent(&missing));
    assert_eq!(app.server.routes(), [TICKETS, REPORT, DONE]);
}
