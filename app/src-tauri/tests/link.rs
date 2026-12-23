//! The `galaxyforge://` link: which links ask for the bug report form, and a launch passing one
//! to a copy of the app that already runs, each copy an app on the same folder.

use std::ffi::OsString;
use std::path::Path;
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant, SystemTime};

use serde_json::{Value, json};
use sgf_app_lib::commands::LINK_EVENT;
use sgf_app_lib::link::{self, Link, SCHEME, hand_over};
use sgf_app_lib::shared_folder::SharedFolder;
use tauri::test::{MockRuntime, mock_builder};
use tauri::{Env, Listener, Manager, WebviewWindow};

use crate::common::{invoke, webview};

/// Longer than any copy that answers takes.
const LONG: Duration = Duration::from_secs(20);

fn take_link(w: &WebviewWindow<MockRuntime>) -> bool {
    invoke(w, "take_link", json!({})).expect("take_link never fails")
}

/// A running copy on `folder` that never answers.
fn copy_on(folder: &Path) -> WebviewWindow<MockRuntime> {
    let w = webview();
    link::take_over_from(w.app_handle(), folder.to_owned());
    w
}

/// A running copy whose web view asks for the link when told of one, and what it was answered.
fn answering_copy_on(folder: &Path) -> (WebviewWindow<MockRuntime>, Receiver<bool>) {
    let w = copy_on(folder);
    let (told, answers) = channel();
    let asking = w.clone();
    w.app_handle().listen_any(LINK_EVENT, move |_| {
        let _ = told.send(take_link(&asking));
    });
    (w, answers)
}

#[test]
fn only_the_one_link_asks_for_the_form() {
    for text in [
        "galaxyforge://report-a-bug",
        "galaxyforge://report-a-bug/",
        "GalaxyForge://Report-A-Bug",
    ] {
        assert_eq!(Link::parse(text), Some(Link::ReportABug), "{text}");
    }
    for text in [
        "galaxyforge:",
        "galaxyforge://",
        "galaxyforge:report-a-bug",
        "galaxyforge:///report-a-bug",
        "galaxyforge://report-a-bug//",
        "galaxyforge://report-a-bug/send",
        "galaxyforge://report-a-bug?what=text",
        "galaxyforge://report-a-bug/?",
        "galaxyforge://report-a-bug#form",
        "galaxyforge://x@report-a-bug",
        "galaxyforge://report-a-bug:80",
        "galaxyforge://report-a-bug%20",
        "galaxyforge://open?path=C:/save.sav",
    ] {
        assert_eq!(Link::parse(text), Some(Link::Other), "{text}");
    }
    for text in [
        "",
        "C:/saves/galaxyforge.sav",
        "--galaxyforge://report-a-bug",
        "https://report-a-bug",
        "galaxyforge2://report-a-bug",
    ] {
        assert_eq!(Link::parse(text), None, "{text}");
    }
}

#[test]
fn a_link_is_taken_out_of_the_arguments_the_app_restarts_with() {
    let args = |args: &[&str]| -> Vec<OsString> { args.iter().map(OsString::from).collect() };
    let mut env = Env::default();
    env.args_os = args(&["app.exe", "--one", "galaxyforge://report-a-bug", "two"]);
    assert_eq!(Link::take_from(&mut env.args_os), Some(Link::ReportABug));
    let app = sgf_app_lib::configure(mock_builder())
        .manage(env)
        .build(tauri::generate_context!())
        .expect("build app");
    assert_eq!(app.env().args_os, args(&["app.exe", "--one", "two"]));

    let mut plain = args(&["app.exe", "--one"]);
    assert_eq!(Link::take_from(&mut plain), None);
    assert_eq!(plain, args(&["app.exe", "--one"]));
}

#[test]
fn the_installers_register_the_scheme() {
    // The config an app is built with keeps nothing of the bundles.
    let config: Value = serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
    let schemes = &config["plugins"]["deep-link"]["desktop"]["schemes"];
    assert_eq!(*schemes, json!([SCHEME]));

    for package in ["deb", "rpm"] {
        let template = config["bundle"]["linux"][package]["desktopTemplate"].as_str();
        let template = template.expect("Tauri's own template passes no link on");
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(template);
        let entry = std::fs::read_to_string(path).expect("the template reads");
        assert!(entry.contains("\nExec={{exec}} %u\n"), "{entry}");
        assert!(entry.contains("\nMimeType={{mime_type}}\n"), "{entry}");
    }
}

#[test]
fn a_link_this_copy_was_opened_with_is_taken_once() {
    let w = webview();
    assert!(!take_link(&w));
    link::open(w.app_handle(), Link::ReportABug);
    link::open(w.app_handle(), Link::Other);
    assert!(take_link(&w), "the form, whatever else was opened");
    assert!(!take_link(&w));

    link::open(w.app_handle(), Link::Other);
    assert!(!take_link(&w), "any other link shows no form");
}

#[test]
fn one_running_copy_opens_the_link_of_a_later_launch() {
    let dir = tempfile::tempdir().unwrap();
    let (_first, first) = answering_copy_on(dir.path());
    let (_second, second) = answering_copy_on(dir.path());
    assert!(hand_over(dir.path(), Link::ReportABug, LONG));
    // Whoever is told of the files going away again finds nothing to take.
    std::thread::sleep(Duration::from_secs(1));
    let shown = first.try_iter().chain(second.try_iter());
    assert_eq!(shown.filter(|&shown| shown).count(), 1);
}

#[test]
fn a_link_that_asks_for_nothing_is_taken_over_without_the_form() {
    let dir = tempfile::tempdir().unwrap();
    let (_w, answers) = answering_copy_on(dir.path());
    assert!(hand_over(dir.path(), Link::Other, LONG));
    std::thread::sleep(Duration::from_secs(1));
    assert!(answers.try_iter().all(|shown| !shown));
}

#[test]
fn a_launch_opens_the_link_itself_when_no_copy_runs() {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("links");
    let started = Instant::now();
    assert!(!hand_over(&folder, Link::ReportABug, LONG));
    drop(SharedFolder::at(folder.clone(), |_| true));
    let left = folder.join("report-abc");
    let request = std::fs::File::create(&left).unwrap();
    let long_ago = SystemTime::now() - Duration::from_secs(3600);
    request.set_modified(long_ago).unwrap();
    drop(request);
    assert!(!hand_over(&folder, Link::ReportABug, LONG));
    assert!(started.elapsed() < LONG, "it doesn't wait");

    let next = copy_on(&folder);
    assert!(!take_link(&next), "what an ended launch left is no link");
    assert!(!left.exists());
}

#[test]
fn a_copy_that_starts_as_the_last_one_closes_opens_the_link_left_for_that_one() {
    let dir = tempfile::tempdir().unwrap();
    let closing = SharedFolder::at(dir.path().to_owned(), |_| true);
    let folder = dir.path().to_owned();
    let launch = std::thread::spawn(move || hand_over(&folder, Link::ReportABug, LONG));
    let started = Instant::now();
    while std::fs::read_dir(dir.path()).unwrap().count() < 2 {
        assert!(started.elapsed() < LONG, "no request");
        std::thread::sleep(Duration::from_millis(5));
    }
    drop(closing);
    let next = copy_on(dir.path());
    assert!(take_link(&next));
    assert!(launch.join().unwrap());
}

#[test]
fn a_launch_opens_the_link_itself_when_the_running_copy_does_not_answer() {
    let dir = tempfile::tempdir().unwrap();
    let hanging = copy_on(dir.path());
    let started = Instant::now();
    let wait = Duration::from_millis(500);
    assert!(!hand_over(dir.path(), Link::ReportABug, wait));
    assert!(started.elapsed() < wait + Duration::from_secs(2));
    assert!(!take_link(&hanging), "it comes to too late");
    let files = std::fs::read_dir(dir.path()).unwrap();
    let files: Vec<_> = files.map(|file| file.unwrap().file_name()).collect();
    assert_eq!(files, ["lock"]);
}
