use std::fs;
use std::time::Duration;

use crate::harness::*;

#[tokio::test]
async fn a_connection_gets_three_reports_an_hour_and_ten_a_day() {
    let host = Host::start().await;
    let spare = host.ticket().await;
    for _ in 0..3 {
        assert_eq!(host.report_from(ADDRESS).await.status, 201);
        host.pass(MINUTE);
    }
    let fourth = host.report_from(ADDRESS).await;
    assert_eq!(fourth.error(), error(429, "too_many_requests"));
    assert_eq!(fourth.retry_after(), 57 * MINUTE);
    // A ticket from before doesn't get round it.
    let spare = host.send_report(&spare, &report()).await;
    assert_eq!(spare.error(), error(429, "too_many_requests"));
    // The same address written as IPv6, and another one.
    let mapped = host.report_from("::ffff:203.0.113.77").await;
    assert_eq!(mapped.error(), error(429, "too_many_requests"));
    assert_eq!(host.report_from("203.0.113.78").await.status, 201);

    for _ in 0..7 {
        host.pass(HOUR);
        assert_eq!(host.report_from(ADDRESS).await.status, 201);
    }
    host.pass(HOUR);
    let eleventh = host.report_from(ADDRESS).await;
    assert_eq!(eleventh.error(), error(429, "too_many_requests"));
    host.pass(eleventh.retry_after() - 1);
    assert_eq!(host.report_from(ADDRESS).await.status, 429);
    host.pass(1);
    assert_eq!(host.report_from(ADDRESS).await.status, 201);
}

#[tokio::test]
async fn an_ipv6_network_is_one_connection() {
    let host = Host::start().await;
    for address in ["2001:db8:1:2::1", "2001:db8:1:2:ffff::", "2001:db8:1:2::3"] {
        assert_eq!(host.report_from(address).await.status, 201);
    }
    let same = host.report_from("2001:db8:1:2:a:b:c:d").await;
    assert_eq!(same.error(), error(429, "too_many_requests"));
    let next = host.report_from("2001:db8:1:3::1").await;
    assert_eq!(next.status, 201);
}

#[tokio::test]
async fn a_wider_ipv6_network_gets_twenty_reports_a_day() {
    let host = Setup::new().set("TICKETS_PER_HOUR", "100").start().await;
    for site in 0..20 {
        let answer = host.report_from(&format!("2001:db8:1:{site:x}::1")).await;
        assert_eq!(answer.status, 201, "{}", answer.text);
    }
    let next = host.report_from("2001:db8:1:ffff::1").await;
    assert_eq!(next.error(), error(429, "too_many_requests"));
    assert_eq!(next.retry_after(), DAY);
    assert_eq!(host.report_from("2001:db8:2::1").await.status, 201);
}

#[tokio::test]
async fn everyone_together_gets_so_many_reports_an_hour() {
    let host = Setup::new()
        .set("TOTAL_REPORTS_PER_HOUR", "2")
        .start()
        .await;
    assert_eq!(host.report_from("203.0.113.1").await.status, 201);
    host.pass(10 * MINUTE);
    assert_eq!(host.report_from("203.0.113.2").await.status, 201);
    let third = host.report_from("203.0.113.3").await;
    assert_eq!(third.error(), error(429, "too_many_this_hour"));
    assert_eq!(third.retry_after(), 50 * MINUTE);
    host.pass(50 * MINUTE);
    assert_eq!(host.report_from("203.0.113.3").await.status, 201);
}

#[tokio::test]
async fn one_connection_can_not_hold_every_place() {
    let host = Host::start().await;
    for (address, neighbour, stranger) in [
        (ADDRESS, ADDRESS, "203.0.113.78"),
        ("2001:db8:1:1::1", "2001:db8:1:2::1", "2001:db8:2::1"),
    ] {
        let mut stalled = Vec::new();
        for _ in 0..8 {
            stalled.push(host.stall(address, "/v1/tickets").await);
        }
        // The server may still be reading the last heads.
        host.settle().await;
        let ninth = host.ask_ticket_from(neighbour).await;
        assert_eq!(ninth.error(), error(503, "busy"));
        assert!(ninth.retry_after() > 0);
        assert_eq!(host.ask_ticket_from(stranger).await.status, 200);
        assert_eq!(health(&host).await, 200);

        drop(stalled);
        host.settle().await;
        assert_eq!(host.ask_ticket_from(neighbour).await.status, 200);
    }
}

#[tokio::test]
async fn open_connections_are_limited() {
    let host = Setup::new().set("CONNECTIONS", "1").start().await;
    let stalled = host.stall(ADDRESS, "/v1/tickets").await;
    let waiting = tokio::time::timeout(Duration::from_millis(300), health(&host)).await;
    assert!(waiting.is_err(), "a second connection was served");
    drop(stalled);
    assert_eq!(health(&host).await, 200);
}

#[tokio::test]
async fn everyone_together_gets_so_many_reports_a_day_gets_so_many_reports_a_day_and_a_restart_remembers()
 {
    let host = Setup::new()
        .set("TOTAL_REPORTS_PER_DAY", "2")
        .set("TOTAL_FILE_MB_PER_DAY", "1")
        .start()
        .await;
    let (ticket, _) = host.new_report(&report()).await;
    let file = host.send_file(&ticket, "document", vec![b'x'; 300 * KB]);
    assert_eq!(file.await.status, 201);
    assert_eq!(host.room().await, 724 * KB as u64);

    let host = host.restart().await;
    assert_eq!(host.room().await, 724 * KB as u64);
    assert_eq!(host.report_from("203.0.113.1").await.status, 201);
    let third = host.report_from("203.0.113.2").await;
    assert_eq!(third.error(), error(429, "too_many_today"));
    assert_eq!(third.retry_after(), 12 * HOUR);

    host.pass(12 * HOUR);
    assert_eq!(host.room().await, 1024 * KB as u64);
    assert_eq!(host.report_from("203.0.113.2").await.status, 201);
}

#[tokio::test]
async fn held_bytes_survive_a_restart_and_the_day() {
    let host = Setup::new().set("HELD_FILE_MB", "1").start().await;
    let (ticket, _) = host.new_report(&report()).await;
    let file = host.send_file(&ticket, "document", vec![b'x'; 300 * KB]);
    assert_eq!(file.await.status, 201);
    host.pass(2 * DAY);
    let host = host.restart().await;
    assert_eq!(host.room().await, 724 * KB as u64);
}

#[tokio::test]
async fn tickets_are_limited_for_one_connection_and_for_all() {
    let host = Setup::new()
        .set("TICKETS_PER_HOUR", "2")
        .set("OPEN_TICKETS", "3")
        .start()
        .await;
    host.ticket().await;
    host.ticket().await;
    let third = host.ask_ticket().await;
    assert_eq!(third.error(), error(429, "too_many_requests"));
    assert_eq!(third.retry_after(), HOUR);

    assert_eq!(host.ask_ticket_from("203.0.113.1").await.status, 200);
    let full = host.ask_ticket_from("203.0.113.2").await;
    assert_eq!(full.error(), error(503, "busy"));
    host.pass(30 * MINUTE);
    assert_eq!(host.ask_ticket_from("203.0.113.2").await.status, 200);
}

#[tokio::test]
async fn a_request_needs_one_valid_client_address() {
    let host = Host::start().await;
    let refused = error(400, "client_address");
    let client = reqwest::Client::new();
    for path in ["/v1/tickets", "/v1/report", "/check/x", "/elsewhere"] {
        let answer = host.send(client.post(host.url(path))).await;
        assert_eq!(answer.error(), refused, "{path}");
    }
    let invalid = host.ask_ticket_from("203.0.113.1, 198.51.100.1").await;
    assert_eq!(invalid.error(), refused);
    let twice = host.request("GET", "/v1/tickets/current");
    let twice = twice.header("X-Client-IP", "203.0.113.1");
    assert_eq!(host.send(twice).await.error(), refused);

    let development = Setup::new().set("ALLOW_MISSING_CLIENT_IP", "true");
    let host = development.start().await;
    let ticket = client.post(host.url("/v1/tickets"));
    let ticket = ticket.json(&serde_json::json!({ "app_version": "0.31.2" }));
    assert_eq!(host.send(ticket).await.status, 200);
}

#[tokio::test]
async fn only_old_report_folders_are_deleted() {
    let host = Setup::new().set("HELD_FILE_MB", "1").start().await;
    let (ticket, number) = host.new_report(&report()).await;
    let file = host.send_file(&ticket, "document", vec![b'x'; 300 * KB]);
    assert_eq!(file.await.status, 201);
    host.done(&ticket).await;
    host.wait_for_issues(1).await;

    let data = host.data().to_owned();
    let elsewhere = tempfile::TempDir::new().unwrap();
    fs::write(elsewhere.path().join("keep.txt"), "x").unwrap();
    let link = data.join("2020-01-01-GF-ACDEFG");
    link_dir(elsewhere.path(), &link);
    let others = [
        "2020-01-01",
        "2020-01-01-GF-ACDEF",
        "2020-01-01-GF-ACDEFG-copy",
        "2020-01-01-GF-ACDE1G",
        "notes",
    ];
    for name in others {
        fs::create_dir(data.join(name)).unwrap();
    }
    fs::write(data.join("2020-01-02-GF-ACDEFG"), "a file").unwrap();

    host.pass(90 * DAY);
    host.settle().await;
    assert!(host.folder(&number).exists(), "90 days old is kept");
    assert_eq!(host.room().await, 724 * KB as u64);

    host.pass(DAY);
    until("the clean-up", || {
        !data.join(format!("2026-12-22-{number}")).exists()
    })
    .await;
    host.settle().await;
    assert_eq!(host.room().await, 1024 * KB as u64);
    for name in others {
        assert!(data.join(name).is_dir(), "{name}");
    }
    assert!(data.join("2020-01-02-GF-ACDEFG").exists());
    assert!(elsewhere.path().join("keep.txt").exists());
    assert!(fs::symlink_metadata(&link).is_ok());
}

#[cfg(unix)]
fn link_dir(target: &std::path::Path, link: &std::path::Path) {
    std::os::unix::fs::symlink(target, link).unwrap();
}

/// A junction, because a symlink needs a privilege on Windows.
#[cfg(windows)]
fn link_dir(target: &std::path::Path, link: &std::path::Path) {
    let made = std::process::Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .args([link, target])
        .output()
        .unwrap();
    assert!(made.status.success());
}
