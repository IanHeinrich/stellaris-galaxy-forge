use std::time::Duration;

use tokio::time::timeout;

use crate::harness::*;

async fn ready(host: &Host, ticket: &str) -> bool {
    let current = host.request("GET", "/v1/tickets/current");
    let answer = host.send(current.bearer_auth(ticket)).await;
    answer.json()["ready"].as_bool().unwrap()
}

async fn answer_check(host: &Host, ticket: &str, token: &str) -> Answer {
    let page = host.request("POST", &format!("/check/{ticket}"));
    host.send(page.form(&[("cf-turnstile-response", token)]))
        .await
}

#[tokio::test]
async fn with_the_check_on_a_report_waits_for_it() {
    let host = Setup::new().robot_check().start().await;
    let answer = host.ask_ticket().await.json();
    let ticket = answer["ticket"].as_str().unwrap();
    assert_eq!(
        answer["check_url"],
        format!("http://localhost:9999/check/{ticket}")
    );
    assert!(!ready(&host, ticket).await);
    let early = host.send_report(ticket, &report()).await;
    assert_eq!(early.error(), error(403, "check_needed"));

    let page = host.request("GET", &format!("/check/{ticket}"));
    let page = host.send(page).await;
    assert_eq!(page.status, 200);
    assert!(page.text.contains(r#"data-sitekey="site-key""#));
    let policy = page.headers["content-security-policy"].to_str().unwrap();
    assert!(
        policy.starts_with("default-src 'none'; script-src https://challenges.cloudflare.com;")
    );
    assert!(!policy.contains("unsafe"));

    assert_eq!(answer_check(&host, ticket, "").await.status, 403);
    assert_eq!(answer_check(&host, ticket, "made-up").await.status, 403);
    host.outside.lock().unwrap().hostname = "elsewhere.example";
    let other_site = answer_check(&host, ticket, "browser-token").await;
    assert_eq!(other_site.status, 403);
    assert!(!ready(&host, ticket).await);

    host.outside.lock().unwrap().hostname = "localhost";
    let passed = answer_check(&host, ticket, "browser-token").await;
    assert_eq!(passed.status, 200);
    assert!(passed.text.contains("go back to Galaxy Forge"));
    assert!(ready(&host, ticket).await);
    assert_eq!(host.send_report(ticket, &report()).await.status, 201);
}

#[tokio::test]
async fn a_check_can_only_be_tried_so_often() {
    let host = Setup::new().robot_check().start().await;
    let ticket = host.ticket().await;
    for _ in 0..20 {
        assert_eq!(answer_check(&host, &ticket, "made-up").await.status, 403);
    }
    let late = answer_check(&host, &ticket, "browser-token").await;
    assert_eq!(late.status, 429);
    assert!(!ready(&host, &ticket).await);
}

fn assert_expired(answer: &Answer) {
    assert_eq!(answer.status, 404);
    let html = answer.headers["content-type"].to_str().unwrap();
    assert!(html.starts_with("text/html"));
    let sentence = "This link has expired. Go back to Galaxy Forge and send the report again.";
    assert!(answer.text.contains(sentence), "{}", answer.text);
}

#[tokio::test]
async fn a_dead_link_says_so_on_a_page() {
    let host = Host::start().await;
    let ticket = host.ticket().await;
    let page = |host: &Host| host.request("GET", &format!("/check/{ticket}"));
    assert_expired(&host.send(page(&host)).await);
    assert_expired(&answer_check(&host, &ticket, "browser-token").await);

    let host = host.restart_as(Setup::robot_check).await;
    assert_expired(&host.send(page(&host)).await);
    assert_expired(&answer_check(&host, &ticket, "browser-token").await);

    let ticket = host.ticket().await;
    let page = host.request("GET", &format!("/check/{ticket}"));
    host.pass(30 * MINUTE);
    assert_expired(&host.send(page).await);
}

#[tokio::test]
async fn a_dead_link_is_answered_without_waiting_for_the_body() {
    for setup in [Setup::new(), Setup::new().robot_check()] {
        let host = setup.start().await;
        let mut stalled = host.stall(ADDRESS, "/check/x").await;
        let answer = timeout(Duration::from_secs(5), read_answer(&mut stalled)).await;
        assert_eq!(answer.expect("it waited for the body").0, 404);
    }
}
