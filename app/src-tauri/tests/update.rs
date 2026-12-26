//! The updater IPC commands. `check_for_update` is only invoked in an app from [`updating_from`]:
//! in any other it would make a real request from CI. An update to download is parked from a server on this machine,
//! and one that downloaded is never installed, because that would replace the test binary.
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

use serde_json::{Value, json};
use sgf_app_lib::commands::{UpdateLimits, UpdateState};
use sgf_app_lib::events::UPDATE_PROGRESS_EVENT;
use sgf_app_lib::log::{Log, start_in};
use sgf_app_lib::views::UpdateProgress;
use sgf_core::views::{ErrorKind, SgfError};
use tauri::test::{MockRuntime, mock_builder, mock_context, noop_assets};
use tauri::{Listener, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use tauri_plugin_updater::UpdaterExt;

use crate::common;
use common::{invoke, kind, webview};

const BUNDLE: &[u8] = b"an update";
/// The public half of a throwaway key, and its signature of [`BUNDLE`].
const PUBKEY: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDM4OTEyMzU1NTVBNDc1QzcKUldUSGRhUlZWU09ST0NLOFFIR21RZDlsTUhlWVRmd1dZdWVTMXRvL3QvY3EzMHFjSlNyNEs2aDIK";
const SIGNATURE: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IHNpZ25hdHVyZSBmcm9tIHRhdXJpIHNlY3JldCBrZXkKUlVUSGRhUlZWU09ST0U5aFAxM1Z5WVhSUnB3M3RZSTc4TWFZYUx2SC9IU2wvY1g3U3FwLzVJVUtKREk0ajhHQ0RoN3dnVUtTUGdnMHRuWXUramIrZytNNUlHNmE4RkluTlE0PQp0cnVzdGVkIGNvbW1lbnQ6IHRpbWVzdGFtcDoxNzk4MDU1MTAyCWZpbGU6YnVuZGxlCmUyTjI1Yk52eXlURG5MbnRLck5XUUw5MHQ2UENBci8wbExQK3htSjJycld2VFZ1MTZLc2ZMVmxpUk0welFid3N0dmNhekJxMHBJR01qeFNpZzZCZUJRPT0K";

/// What the server answers next, and how many downloads it has been asked for.
struct Release {
    version: &'static str,
    /// `None` answers a download with an error.
    bundle: Option<&'static [u8]>,
    downloads: usize,
}

fn respond(mut stream: TcpStream, origin: &str, release: &Mutex<Release>) {
    let mut request = String::new();
    let mut lines = BufReader::new(stream.try_clone().expect("clone the stream"));
    while lines.read_line(&mut request).is_ok_and(|n| n > 2) {}
    let mut release = release.lock().unwrap();
    let (status, body) = if request.starts_with("GET /bundle") {
        release.downloads += 1;
        match release.bundle {
            Some(bundle) => ("200 OK", bundle.to_vec()),
            None => ("500 Internal Server Error", Vec::new()),
        }
    } else {
        let manifest = json!({
            "version": release.version,
            "url": format!("{origin}/bundle"),
            "signature": SIGNATURE,
        });
        ("200 OK", manifest.to_string().into_bytes())
    };
    let head = format!(
        "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(&[head.as_bytes(), &body].concat());
}

fn serve(version: &'static str, bundle: Option<&'static [u8]>) -> (String, Arc<Mutex<Release>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind a local port");
    let origin = format!("http://{}", listener.local_addr().expect("local address"));
    let release = Arc::new(Mutex::new(Release {
        version,
        bundle,
        downloads: 0,
    }));
    let (answers, at) = (Arc::clone(&release), origin.clone());
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            respond(stream, &at, &answers);
        }
    });
    (origin, release)
}

/// Checks `origin` and parks what it offers, as `check_for_update` does with the real endpoint.
fn park(w: &WebviewWindow<MockRuntime>, origin: &str) {
    let updater = w
        .app_handle()
        .updater_builder()
        .pubkey(PUBKEY)
        .endpoints(vec![origin.parse().expect("a URL")])
        .expect("a local endpoint")
        .no_proxy()
        .build()
        .expect("build the updater");
    let found = tauri::async_runtime::block_on(updater.check()).expect("check the local server");
    assert!(found.is_some(), "the server offers an update");
    w.app_handle().state::<UpdateState>().put(found);
}

fn download(w: &WebviewWindow<MockRuntime>) -> Result<(), sgf_core::views::SgfError> {
    invoke::<()>(w, "download_update", json!({}))
}

#[test]
fn without_a_check_there_is_nothing_to_download_or_install() {
    let w = webview();

    assert_eq!(kind(download(&w)), ErrorKind::NotFound);
    assert_eq!(
        kind(invoke::<()>(&w, "install_update", json!({}))),
        ErrorKind::NotFound
    );
}

#[test]
fn a_failed_download_is_tried_again_and_a_finished_one_is_kept() {
    let w = webview();
    let (origin, release) = serve("99.0.0", None);
    let heard = Arc::new(Mutex::new(Vec::<UpdateProgress>::new()));
    let sink = Arc::clone(&heard);
    w.app_handle()
        .listen_any(UPDATE_PROGRESS_EVENT, move |event| {
            let progress = serde_json::from_str(event.payload()).expect("an UpdateProgress");
            sink.lock().unwrap().push(progress);
        });
    let downloads = || release.lock().unwrap().downloads;

    park(&w, &origin);
    assert_eq!(kind(download(&w)), ErrorKind::Io);
    release.lock().unwrap().bundle = Some(BUNDLE);
    download(&w).expect("the second try downloads");
    assert_eq!(downloads(), 2);
    let size = BUNDLE.len() as u64;
    let last = heard.lock().unwrap().last().cloned().expect("progress");
    assert_eq!((last.downloaded, last.done), (size, true));

    download(&w).expect("already downloaded");
    park(&w, &origin);
    download(&w).expect("the same version is still downloaded");
    assert_eq!(downloads(), 2);

    release.lock().unwrap().version = "99.1.0";
    park(&w, &origin);
    assert_eq!(
        kind(invoke::<()>(&w, "install_update", json!({}))),
        ErrorKind::NotFound,
        "another version drops the old bytes"
    );
    download(&w).expect("the new version downloads");
    assert_eq!(downloads(), 3);
}

#[test]
fn a_download_whose_signature_does_not_match_is_not_kept() {
    let w = webview();
    let (origin, _release) = serve("99.0.0", Some(b"not the update"));

    park(&w, &origin);

    assert_eq!(kind(download(&w)), ErrorKind::Io);
    assert_eq!(
        kind(invoke::<()>(&w, "install_update", json!({}))),
        ErrorKind::NotFound
    );
}

#[test]
fn a_run_goes_on_after_its_update_has_downloaded() {
    let w = webview();
    let dir = tempfile::tempdir().unwrap();
    start_in(w.app_handle(), dir.path().to_owned(), None);
    let (origin, _release) = serve("99.0.0", Some(BUNDLE));

    park(&w, &origin);
    download(&w).expect("the update downloads");

    let (log, _) = w.state::<Log>().newest_files();
    let log = std::fs::read_to_string(log.expect("a log")).expect("the log reads");
    assert!(!log.contains("Closed"), "{log}");
    sgf_app_lib::closing(w.app_handle());
    let (log, _) = w.state::<Log>().newest_files();
    let log = std::fs::read_to_string(log.expect("a log")).expect("the log reads");
    assert!(log.contains("Closed"), "{log}");
}

/// How a stand-in answers a request it has read.
type Reply = fn(&mut TcpStream, &str);

/// A server that answers `check` for the manifest and `bundle` for the download.
fn stand_in(check: Reply, bundle: Reply) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind a local port");
    let origin = format!("http://{}", listener.local_addr().expect("local address"));
    let at = origin.clone();
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let at = at.clone();
            std::thread::spawn(move || {
                let _ = stream.set_nodelay(true);
                let mut request = String::new();
                let mut lines = BufReader::new(stream.try_clone().expect("clone the stream"));
                while lines.read_line(&mut request).is_ok_and(|n| n > 2) {}
                match request.starts_with("GET /bundle") {
                    true => bundle(&mut stream, &at),
                    false => check(&mut stream, &at),
                }
            });
        }
    });
    origin
}

fn head(stream: &mut TcpStream, length: usize) {
    let head = format!("HTTP/1.1 200 OK\r\nContent-Length: {length}\r\n\r\n");
    let _ = stream.write_all(head.as_bytes());
}

fn offers(stream: &mut TcpStream, origin: &str) {
    let manifest = json!({
        "version": "99.0.0", "url": format!("{origin}/bundle"), "signature": SIGNATURE,
    });
    let manifest = manifest.to_string();
    head(stream, manifest.len());
    let _ = stream.write_all(manifest.as_bytes());
}

fn never_answers(_: &mut TcpStream, _: &str) {
    std::thread::sleep(Duration::from_secs(60));
}

fn stops_halfway(stream: &mut TcpStream, origin: &str) {
    head(stream, BUNDLE.len());
    let _ = stream.write_all(&BUNDLE[..4]);
    never_answers(stream, origin);
}

/// Takes more than three seconds in all, and a third of one for each byte.
fn trickles(stream: &mut TcpStream, _: &str) {
    head(stream, BUNDLE.len());
    for byte in BUNDLE {
        std::thread::sleep(Duration::from_millis(350));
        let _ = stream.write_all(&[*byte]);
    }
}

/// An app whose updates come from `origin`, with limits of `check` and `idle` seconds.
fn updating_from(origin: &str, check: u64, idle: u64) -> WebviewWindow<MockRuntime> {
    let mut context = mock_context(noop_assets());
    let updater = json!({
        "pubkey": PUBKEY, "endpoints": [origin], "dangerousInsecureTransportProtocol": true,
    });
    let plugins = &mut context.config_mut().plugins.0;
    plugins.insert("updater".to_owned(), updater);
    let app = sgf_app_lib::configure(mock_builder())
        .manage(UpdateLimits {
            check: Duration::from_secs(check),
            idle: Duration::from_secs(idle),
        })
        .build(context)
        .expect("build app");
    WebviewWindowBuilder::new(&app, "main", WebviewUrl::default())
        .build()
        .expect("build webview")
}

/// What `command` answers, which must not take half a minute.
fn in_time(w: &WebviewWindow<MockRuntime>, command: &'static str) -> Result<Value, SgfError> {
    let (done, result) = mpsc::channel();
    let w = w.clone();
    std::thread::spawn(move || done.send(invoke::<Value>(&w, command, json!({}))));
    result
        .recv_timeout(Duration::from_secs(20))
        .expect("it gives up on a dead connection")
}

fn no_answer(result: Result<Value, SgfError>) {
    let error = result.expect_err("no answer");
    assert_eq!(error.kind, ErrorKind::Io);
    assert_eq!(error.message.key, "errors.app.update_no_answer");
}

#[test]
fn an_update_waits_half_a_minute_for_a_check_and_a_minute_for_a_byte() {
    let UpdateLimits { check, idle } = UpdateLimits::default();
    assert_eq!((check.as_secs(), idle.as_secs()), (30, 60));
}

#[test]
fn a_check_the_server_never_answers_gives_up() {
    let w = updating_from(&stand_in(never_answers, never_answers), 1, 3600);
    no_answer(in_time(&w, "check_for_update"));
}

#[test]
fn a_download_that_stops_gives_up() {
    for bundle in [never_answers, stops_halfway] {
        let w = updating_from(&stand_in(offers, bundle), 3600, 1);
        in_time(&w, "check_for_update").expect("an answer");
        no_answer(in_time(&w, "download_update"));
    }
}

#[test]
fn a_slow_download_that_goes_on_arrives() {
    let w = updating_from(&stand_in(offers, trickles), 3, 3);
    in_time(&w, "check_for_update").expect("an answer");
    in_time(&w, "download_update").expect("the update");
}
