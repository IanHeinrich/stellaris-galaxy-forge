//! The capabilities `open_document` reports, against what the core says of the same file.
use sgf_core::session::Session;
use sgf_core::views::Capabilities;

use crate::common::{SAMPLE_45, SCENARIO, open, webview};

#[test]
fn the_app_reports_the_capabilities_of_the_document() {
    let w = webview();
    for path in [SAMPLE_45, SCENARIO] {
        let session = Session::open(path).expect("the file opens");
        assert_eq!(
            open(&w, path).capabilities,
            Capabilities::of(session.doc()),
            "{path}"
        );
    }
}
