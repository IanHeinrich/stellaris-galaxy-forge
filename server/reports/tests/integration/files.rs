use std::fs;
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::time::{sleep, timeout};

use crate::harness::*;

const MB: usize = 1024 * KB;

/// One report may hold 1 MB of files, so that a test needn't send 60.
fn small() -> Setup {
    Setup::new().change(|config| config.limits.report_file_bytes = MB as u64)
}

#[tokio::test]
async fn files_need_a_report_a_known_kind_and_an_open_ticket() {
    let host = Host::start().await;
    let ticket = host.ticket().await;
    let file = || b"text".to_vec();
    let answer = host.send_file(&ticket, "log", file()).await;
    assert_eq!(answer.error(), error(409, "no_report"));
    assert_eq!(host.done(&ticket).await.error(), error(409, "no_report"));

    host.send_report(&ticket, &report()).await;
    for kind in ["report.json", "..%2Flog", "Log", "log.txt"] {
        let answer = host.send_file(&ticket, kind, file()).await;
        assert_eq!(answer.error(), error(404, "not_found"), "{kind}");
    }
    assert_eq!(host.send_file(&ticket, "log", file()).await.status, 201);
    let again = host.send_file(&ticket, "log", file()).await;
    assert_eq!(again.error(), error(409, "already_sent"));

    host.done(&ticket).await;
    let late = host.send_file(&ticket, "backup", file()).await;
    assert_eq!(late.error(), error(409, "report_closed"));
}

#[tokio::test]
async fn a_file_over_its_limit_is_refused_whatever_the_request_says() {
    let host = small()
        .change(|config| {
            config.limits.report_file_bytes = MB as u64;
            config.limits.log_bytes = 200 * KB as u64;
        })
        .start()
        .await;
    let (ticket, number) = host.new_report(&report()).await;
    let too_large = error(413, "file_too_large");

    let log = host.send_file(&ticket, "log", vec![b'x'; 200 * KB + 1]);
    assert_eq!(log.await.error(), too_large);
    let document = host.send_file(&ticket, "document", vec![b'x'; MB + 1]);
    assert_eq!(document.await.error(), too_large);

    let mut chunked = host
        .open_upload(&ticket, "log", "Transfer-Encoding: chunked")
        .await;
    for _ in 0..5 {
        write_chunk(&mut chunked, 50 * KB).await;
    }
    let (status, body) = read_answer(&mut chunked).await;
    assert_eq!(status, 413, "{body}");
    assert!(body.contains("file_too_large"), "{body}");
    assert_eq!(host.file_names(&number), ["report.json"]);

    let mut chunked = host
        .open_upload(&ticket, "log", "Transfer-Encoding: chunked")
        .await;
    for _ in 0..4 {
        write_chunk(&mut chunked, 50 * KB).await;
    }
    chunked.write_all(b"0\r\n\r\n").await.unwrap();
    assert_eq!(read_answer(&mut chunked).await.0, 201);

    // The limit for the report counts the log that is there.
    let document = host.send_file(&ticket, "document", vec![b'x'; 824 * KB + 1]);
    assert_eq!(document.await.error(), too_large);
    let document = host.send_file(&ticket, "document", vec![b'x'; 824 * KB]);
    assert_eq!(document.await.status, 201);
}

async fn write_chunk(stream: &mut TcpStream, bytes: usize) {
    let head = format!("{bytes:x}\r\n");
    stream.write_all(head.as_bytes()).await.unwrap();
    stream.write_all(&vec![b'x'; bytes]).await.unwrap();
    stream.write_all(b"\r\n").await.unwrap();
}

/// Sends part of a file and waits until the server has it on the disk.
async fn half_send(
    host: &Host,
    ticket: &str,
    number: &str,
    kind: &str,
    sent: usize,
    whole: usize,
) -> TcpStream {
    let length = format!("Content-Length: {whole}");
    let mut stream = host.open_upload(ticket, kind, &length).await;
    stream.write_all(&vec![b'x'; sent]).await.unwrap();
    let part = host.folder(number).join(format!("{kind}.part"));
    until("the partial file", || {
        fs::metadata(&part).is_ok_and(|part| part.len() == sent as u64)
    })
    .await;
    stream
}

#[tokio::test]
async fn parallel_uploads_share_the_report_limit() {
    let host = small().start().await;
    let (ticket, number) = host.new_report(&report()).await;
    let mut first = half_send(&host, &ticket, &number, "document", 600 * KB, 700 * KB).await;

    // It fits by its own length, but not beside what the first has already sent.
    let second = host.send_file(&ticket, "backup", vec![b'x'; 600 * KB]);
    assert_eq!(second.await.error(), error(413, "file_too_large"));

    first.write_all(&vec![b'x'; 100 * KB]).await.unwrap();
    assert_eq!(read_answer(&mut first).await.0, 201);
    assert_eq!(host.file_names(&number), ["document.txt", "report.json"]);
}

#[tokio::test]
async fn parallel_uploads_share_the_daily_and_the_held_limit() {
    for limit in ["day", "held"] {
        let host = Setup::new()
            .change(move |config| match limit {
                "day" => config.limits.total_file_bytes_per_day = MB as u64,
                _ => config.limits.held_file_bytes = MB as u64,
            })
            .start()
            .await;
        let (first_ticket, number) = host.new_report(&report()).await;
        let (second_ticket, second_number) = host.new_report(&report()).await;
        let mut first = half_send(
            &host,
            &first_ticket,
            &number,
            "document",
            600 * KB,
            700 * KB,
        )
        .await;
        assert_eq!(host.room().await, 424 * KB as u64, "{limit}");

        let second = host.send_file(&second_ticket, "document", vec![b'x'; 600 * KB]);
        let second = second.await;
        assert_eq!(second.error(), error(503, "files_full"), "{limit}");
        let wait = if limit == "day" { 12 * HOUR } else { HOUR };
        assert_eq!(second.retry_after(), wait);

        first.write_all(&vec![b'x'; 100 * KB]).await.unwrap();
        assert_eq!(read_answer(&mut first).await.0, 201);
        assert_eq!(host.file_names(&second_number), ["report.json"]);
        assert_eq!(host.room().await, 324 * KB as u64, "{limit}");
    }
}

#[tokio::test]
async fn a_dropped_upload_leaves_nothing_and_can_be_sent_again() {
    let host = small().start().await;
    let (ticket, number) = host.new_report(&report()).await;
    let stream = half_send(&host, &ticket, &number, "document", 600 * KB, 700 * KB).await;

    let twice = host.send_file(&ticket, "document", vec![b'x'; KB]).await;
    assert_eq!(twice.error(), error(503, "busy"));

    drop(stream);
    until("the clean-up", || {
        host.file_names(&number) == ["report.json"]
    })
    .await;
    // All of the limit is there again.
    let again = host.send_file(&ticket, "document", vec![b'x'; MB]).await;
    assert_eq!(again.status, 201, "{}", again.text);
}

#[tokio::test]
async fn a_dropped_upload_gives_back_the_daily_and_the_held_bytes() {
    for limit in ["day", "held"] {
        let host = Setup::new()
            .change(move |config| match limit {
                "day" => config.limits.total_file_bytes_per_day = MB as u64,
                _ => config.limits.held_file_bytes = MB as u64,
            })
            .start()
            .await;
        let (ticket, number) = host.new_report(&report()).await;
        let stream = half_send(&host, &ticket, &number, "document", 600 * KB, 700 * KB).await;
        assert_eq!(host.room().await, 424 * KB as u64, "{limit}");
        drop(stream);
        until("the clean-up", || {
            host.file_names(&number) == ["report.json"]
        })
        .await;
        host.settle().await;
        assert_eq!(host.room().await, MB as u64, "{limit}");
    }
}

#[tokio::test]
async fn a_connection_has_a_daily_budget_that_failed_uploads_use_up() {
    let host = Setup::new().set("FILE_MB_PER_DAY", "1").start().await;
    let (ticket, number) = host.new_report(&report()).await;
    drop(half_send(&host, &ticket, &number, "document", 600 * KB, 700 * KB).await);
    until("the clean-up", || {
        host.file_names(&number) == ["report.json"]
    })
    .await;

    let answer = host.ask_ticket().await.json();
    assert_eq!(answer["max_total_bytes"], 424 * KB);
    let over = host.send_file(&ticket, "document", vec![b'x'; 424 * KB + 1]);
    let over = over.await;
    assert_eq!(over.error(), error(503, "files_full"));
    assert_eq!(over.retry_after(), DAY);
    let rest = host.send_file(&ticket, "document", vec![b'x'; 424 * KB]);
    assert_eq!(rest.await.status, 201);

    let answer = host.ask_ticket().await.json();
    assert_eq!(answer["files"], false);
    assert_eq!(answer["max_total_bytes"], 0);
    let stranger = host.ask_ticket_from("203.0.113.78").await.json();
    assert_eq!(stranger["files"], true);
    // Text is still taken.
    host.new_report(&report()).await;

    host.pass(DAY);
    assert_eq!(host.ask_ticket().await.json()["files"], true);
}

#[tokio::test]
async fn one_file_can_only_be_tried_so_often() {
    let host = small().start().await;
    let (ticket, _) = host.new_report(&report()).await;
    for _ in 0..5 {
        let answer = host.send_file(&ticket, "document", vec![b'x'; MB + 1]);
        assert_eq!(answer.await.error(), error(413, "file_too_large"));
    }
    let answer = host.send_file(&ticket, "document", b"x".to_vec()).await;
    assert_eq!(answer.error(), error(429, "too_many_tries"));
    let answer = host.send_file(&ticket, "backup", b"x".to_vec()).await;
    assert_eq!(answer.status, 201);
}

#[tokio::test]
async fn a_stalled_upload_ends_and_a_slow_one_does_not() {
    const STEP: usize = 512 * KB;
    let host = Setup::new()
        .change(|config| config.limits.upload_idle = Duration::from_millis(1500))
        .start()
        .await;
    let (ticket, number) = host.new_report(&report()).await;

    let length = format!("Content-Length: {}", 5 * STEP);
    let mut slow = host.open_upload(&ticket, "document", &length).await;
    for _ in 0..5 {
        slow.write_all(&vec![b'x'; STEP]).await.unwrap();
        sleep(Duration::from_millis(500)).await;
    }
    assert_eq!(read_answer(&mut slow).await.0, 201);

    // A little now and then doesn't count as moving.
    let mut trickle = host.open_upload(&ticket, "backup", &length).await;
    for _ in 0..4 {
        trickle.write_all(&vec![b'x'; STEP / 8]).await.unwrap();
        sleep(Duration::from_millis(500)).await;
    }
    let answer = timeout(Duration::from_millis(600), read_answer(&mut trickle)).await;
    let (status, body) = answer.expect("it still waits for more");
    assert_eq!(status, 408, "{body}");
    assert_eq!(host.file_names(&number), ["document.txt", "report.json"]);
}

#[tokio::test]
async fn slow_requests_are_cut_off() {
    let host = Setup::new()
        .change(|config| config.limits.request_time = Duration::from_millis(300))
        .start()
        .await;
    let address = host.url("").replace("http://", "");

    let mut headers = TcpStream::connect(&address).await.unwrap();
    headers.write_all(b"POST /v1/tickets HTT").await.unwrap();
    let mut answer = Vec::new();
    headers.read_to_end(&mut answer).await.unwrap();

    let mut body = TcpStream::connect(&address).await.unwrap();
    let head = "POST /v1/tickets HTTP/1.1\r\nHost: x\r\nX-Client-IP: 203.0.113.1\r\n\
                Content-Type: application/json\r\nContent-Length: 50\r\n\r\n{";
    body.write_all(head.as_bytes()).await.unwrap();
    assert_eq!(read_answer(&mut body).await.0, 408);
}

#[tokio::test]
async fn uploads_at_once_are_limited() {
    let host = small()
        .change(|config| config.limits.uploads_per_connection = 1)
        .start()
        .await;
    let (ticket, number) = host.new_report(&report()).await;
    let stream = half_send(&host, &ticket, &number, "document", KB, 2 * KB).await;
    let second = host.send_file(&ticket, "log", b"x".to_vec()).await;
    assert_eq!(second.error(), error(503, "busy"));
    assert!(second.retry_after() > 0);
    drop(stream);
    until("the clean-up", || {
        host.file_names(&number) == ["report.json"]
    })
    .await;
    let second = host.send_file(&ticket, "log", b"x".to_vec()).await;
    assert_eq!(second.status, 201, "{}", second.text);
}

#[tokio::test]
async fn uploads_at_once_are_limited_for_everyone() {
    let host = Setup::new().set("UPLOADS", "1").start().await;
    let (ticket, number) = host.new_report(&report()).await;
    let _stream = half_send(&host, &ticket, &number, "document", KB, 2 * KB).await;

    let stranger = "203.0.113.78";
    let other = host.ask_ticket_from(stranger).await.json();
    let other = other["ticket"].as_str().unwrap();
    host.send_report_from(stranger, other, &report()).await;
    let request = reqwest::Client::new()
        .put(host.url("/v1/report/files/log"))
        .header("X-Client-IP", stranger)
        .bearer_auth(other)
        .body("x");
    assert_eq!(host.send(request).await.error(), error(503, "busy"));
}

#[tokio::test]
async fn text_is_still_taken_when_files_are_not() {
    let short_of_disk = Setup::new().change(|config| config.limits.min_free_disk = u64::MAX);
    let no_more_today = Setup::new().set("TOTAL_FILE_MB_PER_DAY", "0");
    let no_more_held = Setup::new().set("HELD_FILE_MB", "0");
    for setup in [short_of_disk, no_more_today, no_more_held] {
        let host = setup.start().await;
        assert_eq!(host.room().await, 0);
        let (ticket, number) = host.new_report(&report()).await;
        let file = host.send_file(&ticket, "log", b"x".to_vec()).await;
        assert_eq!(file.error(), error(503, "files_full"));
        assert!(file.retry_after() > 0);
        host.done(&ticket).await;
        assert!(host.wait_for_issues(1).await[0].title.starts_with(&number));
    }
}
