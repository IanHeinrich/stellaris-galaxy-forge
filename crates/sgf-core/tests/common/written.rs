//! A hash of a session's bytes, for a snapshot that pins more than it can print.
use sgf_core::session::Session;

/// The 64-bit FNV-1a hash of the gamestate or scenario and of `meta` as they stand. It is
/// written out here because the standard library's hash may change with the toolchain.
pub fn hash(session: &Session) -> String {
    let doc = session.doc();
    let bytes = doc
        .pieces()
        .chain([&b"\0"[..], doc.meta()])
        .flatten()
        .copied();
    let hash = bytes.fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("{hash:016x}")
}
