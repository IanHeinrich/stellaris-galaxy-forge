use sgf_core::backup;
use sgf_core::ops::Op;
use sgf_core::session::Session;
use std::time::Instant;
fn main() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.txt");
    std::fs::copy(
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../testdata/scenario_grammar.txt"
        ),
        &path,
    )
    .unwrap();
    let mut s = Session::open(&path).unwrap();
    let edits: usize = 200;
    for i in 0..edits {
        s.apply(Op::RenameSystem {
            system: 2,
            name: format!("Name {i}"),
        })
        .unwrap();
    }
    let outcome = s.save_to(None).unwrap();
    let recs = dir.path().join("data/r.json");
    backup::record(&recs, &outcome).unwrap();
    let text = std::fs::read_to_string(&recs).unwrap();
    let v: serde_json::Value = serde_json::from_str(&text).unwrap();
    let one = v["records"][0].clone();
    for (n, keep) in [
        (8usize, 5usize),
        (100, 200),
        (1000, 20),
        (5000, 9),
        (5000, 40),
    ] {
        let mut all = Vec::new();
        for i in 0..n {
            let mut r = one.clone();
            r["backup"] = format!("C:\\Users\\someone\\Documents\\Paradox Interactive\\Stellaris\\save games\\empire_{i}\\2250.01.01.sav.bak-20261001-120000").into();
            r["changes"].as_array_mut().unwrap().truncate(keep);
            all.push(r);
        }
        let body = serde_json::json!({"records": all}).to_string();
        let mut times = Vec::new();
        for _ in 0..9 {
            std::fs::write(&recs, &body).unwrap();
            let t = Instant::now();
            let kept = backup::Unrecorded::of(&outcome).unwrap();
            times.push(t.elapsed().as_secs_f64() * 1000.0);
            kept.write(&recs).unwrap();
        }
        times.sort_by(f64::total_cmp);
        println!(
            "{n} records of {keep} changes, {:.1} MB: median {:.3} ms, worst {:.3} ms",
            body.len() as f64 / 1e6,
            times[4],
            times[8]
        );
    }
}
