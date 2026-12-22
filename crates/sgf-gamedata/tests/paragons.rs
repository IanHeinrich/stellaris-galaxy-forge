use crate::common;

#[test]
fn dump() {
    let Some(gd) = common::INSTALL.as_ref() else { return };
    let t = std::time::Instant::now();
    let views = gd.paragon_views();
    println!("first {:?}", t.elapsed());
    let t = std::time::Instant::now();
    gd.paragon_views();
    println!("again {:?} n={}", t.elapsed(), views.len());
    for v in &views {
        println!("== {} | {} | {:?}", v.key, v.name, v.source);
        for x in &v.versions {
            println!("   {} {} {:?} d={} c={}", x.class, x.tier, x.portrait, x.description.is_some(), x.catch_phrase.is_some());
            println!("   {}", serde_json::to_string(&x.offer).unwrap());
        }
    }
}
#[test]
fn modded() {
    for m in ["727000451", "3502411629"] {
        let user = std::path::PathBuf::from(format!("C:/Users/ian/AppData/Local/Temp/claude/s/713229874100/scratchpad/u{m}"));
        let gd = common::load_tree(std::path::Path::new("E:/SteamLibrary/steamapps/common/Stellaris"), Some(&user), true);
        let t = std::time::Instant::now();
        let views = gd.paragon_views();
        println!("MOD {m} {:?} n={} own={}", t.elapsed(), views.len(), views.iter().filter(|v| v.source.is_some()).count());
        for v in views.iter().filter(|v| v.source.is_some()) {
            println!("== {} | {} | {:?}", v.key, v.name, v.source);
            for x in &v.versions { println!("   {}", serde_json::to_string(&x.offer).unwrap()); }
        }
    }
}
