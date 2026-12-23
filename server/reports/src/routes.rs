use std::net::IpAddr;
use std::sync::Arc;

use axum::body::Body;
use axum::extract::rejection::JsonRejection;
use axum::extract::{DefaultBodyLimit, Extension, FromRequestParts, Path, Request, State};
use axum::http::header::{AUTHORIZATION, CACHE_CONTROL, X_CONTENT_TYPE_OPTIONS};
use axum::http::request::Parts;
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::middleware::{Next, from_fn_with_state, map_response};
use axum::response::Response;
use axum::routing::{get, post, put};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{Value, json};
use tokio::time::timeout;

use crate::App;
use crate::check;
use crate::config::BODY_BYTES;
use crate::refusal::Refusal;
use crate::report::{Sent, tag};
use crate::state::{Begin, Connection};
use crate::store::{Kind, random};
use crate::upload;

pub fn router(app: Arc<App>) -> Router {
    let short = Router::new()
        .route("/v1/tickets", post(new_ticket))
        .route("/v1/tickets/current", get(current_ticket))
        .route("/v1/report", post(send_report))
        .route("/v1/report/done", post(done))
        .route("/check/{ticket}", get(check::show).post(check::verify))
        .layer(DefaultBodyLimit::max(BODY_BYTES))
        .layer(from_fn_with_state(app.clone(), in_time));
    Router::new()
        .route("/v1/report/files/{kind}", put(send_file))
        .merge(short)
        .fallback(async || Refusal::NotFound)
        .method_not_allowed_fallback(async || Refusal::MethodNotAllowed)
        .layer(from_fn_with_state(app.clone(), name_connection))
        // The container's own health check has no proxy in front of it.
        .route("/health", get(async || Json(json!({ "ok": true }))))
        .layer(map_response(plain_headers))
        .with_state(app)
}

async fn in_time(State(app): State<Arc<App>>, request: Request, next: Next) -> Response {
    use axum::response::IntoResponse;
    timeout(app.config.limits.request_time, next.run(request))
        .await
        .unwrap_or_else(|_| Refusal::Timeout.into_response())
}

/// Names the connection and counts its request before anything reads a body, so one that stalls
/// can't take every place the server has.
async fn name_connection(
    State(app): State<Arc<App>>,
    mut request: Request,
    next: Next,
) -> Result<Response, Refusal> {
    let from = connection(request.headers(), app.config.allow_missing_client_ip)?;
    let _open = OpenRequest::begin(app, from)?;
    request.extensions_mut().insert(from);
    Ok(next.run(request).await)
}

struct OpenRequest {
    app: Arc<App>,
    from: Connection,
}

impl OpenRequest {
    fn begin(app: Arc<App>, from: Connection) -> Result<Self, Refusal> {
        app.state().begin_request(from)?;
        Ok(Self { app, from })
    }
}

impl Drop for OpenRequest {
    fn drop(&mut self) {
        self.app.state().end_request(self.from);
    }
}

fn connection(headers: &HeaderMap, allow_missing: bool) -> Result<Connection, Refusal> {
    let mut values = headers.get_all("x-client-ip").iter();
    match (values.next(), values.next()) {
        (None, _) if allow_missing => Ok(Connection::Unnamed),
        (Some(value), None) => value
            .to_str()
            .ok()
            .and_then(|value| value.parse::<IpAddr>().ok())
            .map(Connection::from)
            .ok_or(Refusal::ClientAddress),
        _ => Err(Refusal::ClientAddress),
    }
}

async fn plain_headers(mut response: Response) -> Response {
    let headers = response.headers_mut();
    headers.insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
    headers.insert(X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    response
}

/// Present on the routes that the off switch closes.
struct Open;

impl FromRequestParts<Arc<App>> for Open {
    type Rejection = Refusal;

    async fn from_request_parts(_: &mut Parts, app: &Arc<App>) -> Result<Self, Refusal> {
        match app.config.accept_reports {
            true => Ok(Self),
            false => Err(Refusal::Closed),
        }
    }
}

/// A ticket this server gave out that hasn't expired.
struct Bearer(String);

impl FromRequestParts<Arc<App>> for Bearer {
    type Rejection = Refusal;

    async fn from_request_parts(parts: &mut Parts, app: &Arc<App>) -> Result<Self, Refusal> {
        let ticket = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.strip_prefix("Bearer "))
            .ok_or(Refusal::Ticket)?;
        app.state().is_ready(ticket, app.now())?;
        Ok(Self(ticket.to_owned()))
    }
}

#[derive(Deserialize)]
struct NewTicket {
    app_version: String,
}

async fn new_ticket(
    _: Open,
    State(app): State<Arc<App>>,
    Extension(from): Extension<Connection>,
    body: Result<Json<NewTicket>, JsonRejection>,
) -> Result<Json<Value>, Refusal> {
    let Json(body) = body?;
    tag(body.app_version)?;
    let id: [u8; 20] = random().map_err(|_| Refusal::Server)?;
    let id: String = id.iter().map(|byte| format!("{byte:02x}")).collect();
    let check = app.config.robot_check.as_ref();
    let (now, disk) = (app.now(), app.disk());

    let mut state = app.state();
    state.add_ticket(id.clone(), from, now, check.is_some())?;
    let room = state.file_room(from, now, disk);
    Ok(Json(json!({
        "check_url": check.map(|check| format!("{}/check/{id}", check.origin)),
        "ticket": id,
        "files": room > 0,
        "max_total_bytes": room,
    })))
}

async fn current_ticket(
    State(app): State<Arc<App>>,
    Bearer(ticket): Bearer,
) -> Result<Json<Value>, Refusal> {
    let ready = app.state().is_ready(&ticket, app.now())?;
    Ok(Json(json!({ "ready": ready })))
}

async fn send_report(
    _: Open,
    State(app): State<Arc<App>>,
    Extension(from): Extension<Connection>,
    Bearer(ticket): Bearer,
    body: Result<Json<Sent>, JsonRejection>,
) -> Result<(StatusCode, Json<Value>), Refusal> {
    let Json(sent) = body?;
    let now = app.now();
    let report = sent.check(now)?;
    let begin = app.state().begin_report(&ticket, from, now)?;
    let folder = match begin {
        Begin::Already(folder) => folder,
        // The blocking task runs to its end even when the client has gone, so a repeat finds
        // either the whole report or none.
        Begin::Write => tokio::task::spawn_blocking(move || {
            let folder = app.store.create(now, &report);
            let kept = folder.as_ref().ok().cloned();
            app.state().end_report(&ticket, from, now, kept);
            folder
        })
        .await
        .map_err(|_| Refusal::Server)?
        .map_err(|error| {
            eprintln!("could not store a report: {error}");
            Refusal::Server
        })?,
    };
    Ok((
        StatusCode::CREATED,
        Json(json!({ "number": folder.number() })),
    ))
}

async fn send_file(
    _: Open,
    State(app): State<Arc<App>>,
    Extension(from): Extension<Connection>,
    Bearer(ticket): Bearer,
    Path(kind): Path<String>,
    body: Body,
) -> Result<(StatusCode, Json<Value>), Refusal> {
    let kind = Kind::parse(&kind).ok_or(Refusal::NotFound)?;
    upload::receive(app, ticket, kind, from, body).await?;
    Ok((StatusCode::CREATED, Json(json!({}))))
}

async fn done(State(app): State<Arc<App>>, Bearer(ticket): Bearer) -> Result<Json<Value>, Refusal> {
    app.state().close_report(&ticket, app.now())?;
    app.wake.notify_one();
    Ok(Json(json!({})))
}
