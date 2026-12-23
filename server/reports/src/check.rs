//! The robot check, a page the app opens in the player's browser.

use std::sync::Arc;

use axum::Form;
use axum::extract::rejection::FormRejection;
use axum::extract::{FromRequestParts, Path, State};
use axum::http::StatusCode;
use axum::http::header::{CONTENT_SECURITY_POLICY, REFERRER_POLICY};
use axum::http::request::Parts;
use axum::response::{Html, IntoResponse, Response};
use serde::Deserialize;

use crate::App;
use crate::config::RobotCheck;
use crate::refusal::Refusal;
use crate::state::CheckTry;
use crate::store::random;

const TURNSTILE: &str = "https://challenges.cloudflare.com";

const PASSED: &str = "Check passed. You can close this page and go back to Galaxy Forge.";
const FAILED: &str = "The check did not pass. Please try again.";
const UNREACHABLE: &str = "The check could not be confirmed just now. Please try again.";
const EXPIRED: &str = "This link has expired. Go back to Galaxy Forge and send the report again.";
const TOO_MANY: &str =
    "The check failed too many times. Go back to Galaxy Forge and send the report again.";

#[derive(Deserialize)]
pub struct Answer {
    #[serde(rename = "cf-turnstile-response", default)]
    token: String,
}

#[derive(Deserialize)]
struct Verdict {
    success: bool,
    hostname: Option<String>,
}

/// The ticket in the address and the check it waits for. Handlers take this first, so a request
/// with a dead link is answered before its body is read.
pub struct Link {
    ticket: String,
    check: Arc<RobotCheck>,
}

impl FromRequestParts<Arc<App>> for Link {
    type Rejection = Response;

    async fn from_request_parts(parts: &mut Parts, app: &Arc<App>) -> Result<Self, Response> {
        let ticket = Path::<String>::from_request_parts(parts, app).await;
        let known = |ticket: &String| app.state().is_ready(ticket, app.now()).is_ok();
        match (ticket, &app.config.robot_check) {
            (Ok(Path(ticket)), Some(check)) if known(&ticket) => Ok(Self {
                ticket,
                check: check.clone(),
            }),
            _ => Err(expired()),
        }
    }
}

fn expired() -> Response {
    message(StatusCode::NOT_FOUND, EXPIRED).into_response()
}

pub async fn show(
    State(app): State<Arc<App>>,
    Link { ticket, check }: Link,
) -> Result<Response, Refusal> {
    match app.state().is_ready(&ticket, app.now()) {
        Ok(true) => message(StatusCode::OK, PASSED),
        Ok(false) => widget(StatusCode::OK, &check, ""),
        Err(_) => Ok(expired()),
    }
}

pub async fn verify(
    State(app): State<Arc<App>>,
    Link { ticket, check }: Link,
    answer: Result<Form<Answer>, FormRejection>,
) -> Result<Response, Refusal> {
    let attempt = app.state().try_check(&ticket, app.now());
    match attempt {
        Ok(CheckTry::Passed) => return message(StatusCode::OK, PASSED),
        Ok(CheckTry::TooMany) => return message(StatusCode::TOO_MANY_REQUESTS, TOO_MANY),
        Ok(CheckTry::Verify) => {}
        Err(_) => return Ok(expired()),
    }
    let Ok(Form(answer)) = answer else {
        return widget(StatusCode::BAD_REQUEST, &check, FAILED);
    };
    match ask(&app.http, &check, &answer.token).await {
        Ok(true) => match app.state().pass_check(&ticket, app.now()) {
            Ok(()) => message(StatusCode::OK, PASSED),
            Err(_) => Ok(expired()),
        },
        Ok(false) => widget(StatusCode::FORBIDDEN, &check, FAILED),
        Err(error) => {
            eprintln!("could not reach siteverify: {}", error.without_url());
            widget(StatusCode::BAD_GATEWAY, &check, UNREACHABLE)
        }
    }
}

async fn ask(http: &reqwest::Client, check: &RobotCheck, token: &str) -> reqwest::Result<bool> {
    if token.is_empty() {
        return Ok(false);
    }
    let verdict: Verdict = http
        .post(&check.verify_url)
        .form(&[("secret", check.secret.expose()), ("response", token)])
        .send()
        .await?
        .json()
        .await?;
    Ok(verdict.success && verdict.hostname.as_deref() == Some(check.host.as_str()))
}

fn widget(status: StatusCode, check: &RobotCheck, problem: &str) -> Result<Response, Refusal> {
    let site_key = &check.site_key;
    page(
        status,
        &format!(
            r#"<p>Galaxy Forge asks for this check before it sends your bug report.</p>
<p><strong>{problem}</strong></p>
<form method="post">
<div class="cf-turnstile" data-sitekey="{site_key}"></div>
<button>Continue</button>
</form>
<noscript><p>The check needs JavaScript.</p></noscript>
<script src="{TURNSTILE}/turnstile/v0/api.js" async defer></script>"#
        ),
    )
}

fn message(status: StatusCode, text: &str) -> Result<Response, Refusal> {
    page(status, &format!("<p>{text}</p>"))
}

fn page(status: StatusCode, content: &str) -> Result<Response, Refusal> {
    let nonce: [u8; 16] = random().map_err(|_| Refusal::Server)?;
    let nonce = u128::from_be_bytes(nonce);
    let policy = format!(
        "default-src 'none'; script-src {TURNSTILE}; frame-src {TURNSTILE}; \
         style-src 'nonce-{nonce:032x}'; form-action 'self'; base-uri 'none'; \
         frame-ancestors 'none'"
    );
    let html = format!(
        r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width">
<meta name="color-scheme" content="light dark">
<title>Galaxy Forge bug report</title>
<style nonce="{nonce:032x}">
body {{ font: 1rem/1.5 system-ui, sans-serif; max-width: 30rem; margin: 4rem auto; padding: 0 1rem }}
button {{ font: inherit; margin-top: 1rem; padding: .4rem 1rem }}
</style>
</head>
<body>
<h1>Galaxy Forge bug report</h1>
{content}
</body>
</html>
"#
    );
    Ok((
        status,
        [
            (CONTENT_SECURITY_POLICY, policy),
            // Only the host goes to Cloudflare. The whole address has the ticket in it.
            (REFERRER_POLICY, "strict-origin".to_owned()),
        ],
        Html(html),
    )
        .into_response())
}
