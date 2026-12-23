use std::time::Duration;

use crate::harness::*;

/// What a reader of Markdown sees outside code: the text with its fenced blocks taken out.
fn outside_fences(body: &str) -> String {
    let mut fence: Option<usize> = None;
    let mut outside = String::new();
    for line in body.lines() {
        let ticks = line.len() - line.trim_start_matches('`').len();
        match fence {
            None if ticks >= 3 => fence = Some(ticks),
            None => outside.push_str(&format!("{line}\n")),
            Some(open) if ticks >= open && line.trim_matches('`').trim().is_empty() => fence = None,
            Some(_) => {}
        }
    }
    assert_eq!(fence, None, "a fence is left open");
    outside
}

#[tokio::test]
async fn an_unfinished_report_gets_its_issue_when_the_ticket_expires() {
    let host = Host::start().await;
    let (ticket, number) = host.new_report(&report()).await;
    host.send_file(&ticket, "log", b"x".to_vec()).await;
    host.pass(30 * MINUTE - 1);
    host.settle().await;
    assert!(host.issues().is_empty());
    host.pass(1);
    let issue = host.wait_for_issues(1).await.remove(0);
    assert!(issue.title.starts_with(&number));
    assert!(issue.body.contains("`log.txt`"));
}

#[tokio::test]
async fn a_restart_makes_a_missing_issue_once() {
    let host = Host::start().await;
    let (_, number) = host.new_report(&report()).await;
    let host = host.restart().await;
    let issue = host.wait_for_issues(1).await.remove(0);
    assert!(issue.title.starts_with(&number));
    let host = host.restart().await;
    host.settle().await;
    host.wait_for_issues(1).await;
}

#[tokio::test]
async fn github_being_down_only_delays_the_issue() {
    let host = Host::start().await;
    host.outside.lock().unwrap().mode = GitHubMode::Down;
    let (ticket, _) = host.new_report(&report()).await;
    host.done(&ticket).await;
    let tries = || host.outside.lock().unwrap().tries;
    until("the first try", || tries() == 1).await;
    host.settle().await;
    assert_eq!(tries(), 1, "it waits before it tries again");

    host.pass(30);
    host.settle().await;
    host.outside.lock().unwrap().mode = GitHubMode::Up;
    host.pass(59);
    host.settle().await;
    assert!(host.issues().is_empty(), "the second wait is longer");
    host.pass(1);
    host.wait_for_issues(1).await;
}

/// Leaves this many finished reports waiting, with GitHub down since the first.
async fn queue(host: &Host, count: usize) -> Vec<String> {
    host.outside.lock().unwrap().mode = GitHubMode::Down;
    let mut numbers = Vec::new();
    for _ in 0..count {
        let (ticket, number) = host.new_report(&report()).await;
        host.done(&ticket).await;
        numbers.push(number);
    }
    until("the first try", || host.outside.lock().unwrap().tries > 0).await;
    host.settle().await;
    host.outside.lock().unwrap().tries = 0;
    numbers
}

#[tokio::test]
async fn trouble_with_github_holds_the_whole_queue() {
    for (mode, wait) in [
        (GitHubMode::Refuses(401, None), 60),
        (GitHubMode::Refuses(403, Some(600)), 600),
        (GitHubMode::Refuses(404, None), 60),
        (GitHubMode::Refuses(429, Some(5)), 60),
        (GitHubMode::Refuses(500, None), 60),
    ] {
        let host = Host::start().await;
        queue(&host, 3).await;
        host.outside.lock().unwrap().mode = mode;
        host.pass(30);
        until("the next try", || host.outside.lock().unwrap().tries > 0).await;
        host.settle().await;
        assert_eq!(host.outside.lock().unwrap().tries, 1, "the others wait too");

        host.outside.lock().unwrap().mode = GitHubMode::Up;
        host.pass(wait - 1);
        host.settle().await;
        assert!(host.issues().is_empty(), "it waits {wait} seconds");
        host.pass(1);
        host.wait_for_issues(3).await;
    }
}

#[tokio::test]
async fn one_bad_report_does_not_hold_the_others() {
    let host = Host::start().await;
    let numbers = queue(&host, 3).await;
    {
        let mut outside = host.outside.lock().unwrap();
        outside.mode = GitHubMode::Up;
        outside.poison = Some(numbers[0].clone());
    }
    std::fs::write(host.folder(&numbers[1]).join("report.json"), "{").unwrap();
    host.pass(30);
    let issue = host.wait_for_issues(1).await.remove(0);
    assert!(issue.title.starts_with(&numbers[2]));

    let (ticket, number) = host.new_report_from("203.0.113.78").await;
    host.done(&ticket).await;
    let issue = host.wait_for_issues(2).await.remove(1);
    assert!(issue.title.starts_with(&number));

    host.outside.lock().unwrap().poison = None;
    host.pass(HOUR);
    host.wait_for_issues(3).await;
}

#[tokio::test]
async fn issues_are_made_with_a_pause_between_them() {
    let gap = Duration::from_millis(200);
    let host = Setup::new()
        .change(move |config| config.issue_gap = gap)
        .start()
        .await;
    queue(&host, 3).await;
    {
        let mut outside = host.outside.lock().unwrap();
        outside.mode = GitHubMode::Up;
        outside.last_try = None;
        outside.shortest_gap = Duration::MAX;
    }
    host.pass(30);
    host.wait_for_issues(3).await;
    let shortest = host.outside.lock().unwrap().shortest_gap;
    assert!(shortest >= gap && shortest < Duration::MAX, "{shortest:?}");
}

#[tokio::test]
async fn old_reports_are_deleted_while_github_hangs() {
    let host = Host::start().await;
    let (ticket, _) = host.new_report(&report()).await;
    host.done(&ticket).await;
    host.wait_for_issues(1).await;
    host.outside.lock().unwrap().mode = GitHubMode::Hangs;
    host.pass(91 * DAY - HOUR);
    let (ticket, number) = host.new_report(&report()).await;
    host.done(&ticket).await;
    until("the hanging try", || {
        host.outside.lock().unwrap().tries == 2
    })
    .await;
    host.pass(HOUR);
    until("the clean-up", || host.folders() == 1).await;
    assert!(host.folder(&number).exists());
}

#[tokio::test]
async fn a_lost_answer_from_github_makes_no_second_issue() {
    let host = Host::start().await;
    host.outside.lock().unwrap().mode = GitHubMode::LosesAnswer;
    let (ticket, number) = host.new_report(&report()).await;
    host.done(&ticket).await;
    host.wait_for_issues(1).await;
    {
        let mut outside = host.outside.lock().unwrap();
        outside.mode = GitHubMode::Up;
        // Enough others that the lookup has to read a second page.
        let mut other = outside.issues[0].clone();
        other.title = "GF-RRRRRR: quotes the other number".into();
        for _ in 0..40 {
            outside.issues.push(other.clone());
        }
    }
    let host = host.restart().await;
    let marker = host.folder(&number).join("issue.json");
    until("the marker", || {
        std::fs::read_to_string(&marker).is_ok_and(|marker| marker.contains("made"))
    })
    .await;
    assert_eq!(host.wait_for_issues(41).await.len(), 41);
    let marker = std::fs::read_to_string(&marker).unwrap();
    assert!(marker.contains(r#""issue": 1"#), "{marker}");
}

#[tokio::test]
async fn player_text_has_no_effect_in_the_issue() {
    let host = Host::start().await;
    let trick = "@someone\r\n```\n````\n@everyone <img src=x> #1 ![x](http://x)\r```\u{0}``\n\
                 \u{202e}[a](http://b)";
    let mut sent = report_with("what", trick);
    sent["before"] = "`".repeat(5_000).into();
    sent["report"] = "`".repeat(20_000).into();
    sent["contact"] = "secret-contact@example.com".into();
    let (ticket, number) = host.new_report(&sent).await;
    host.done(&ticket).await;

    let issue = host.wait_for_issues(1).await.remove(0);
    assert_eq!(issue.title, format!("{number}: @someone"));
    let outside = outside_fences(&issue.body);
    for sign in ["@", "<", "#1", "http", "!["] {
        assert!(!outside.contains(sign), "{sign} in {outside}");
    }
    assert!(outside.contains("Cut here."));
    assert!(!issue.body.contains('\u{202e}') && !issue.body.contains('\u{0}'));
    // Removing the hidden character joins two runs into five, and the fence counts them after.
    assert!(issue.body.contains("\n`````\n") && issue.body.contains("\n``````text\n"));
    assert!(issue.body.chars().count() < 65_536);
    assert!(!issue.body.contains("secret-contact"));
    assert!(!issue.body.contains(ADDRESS));
}

#[tokio::test]
async fn a_title_is_one_short_line() {
    let host = Host::start().await;
    let what = format!("\n \n  a\u{7}\tb   {}\nsecond line", "x".repeat(200));
    let (ticket, number) = host.new_report(&report_with("what", what)).await;
    host.done(&ticket).await;
    let issue = host.wait_for_issues(1).await.remove(0);
    assert_eq!(issue.title, format!("{number}: a b {}...", "x".repeat(76)));
}
