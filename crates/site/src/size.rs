//! Measures what a browser downloads before it can show each kind of page.

use flate2::{Compression, write::GzEncoder};
use std::collections::BTreeSet;
use std::fs;
use std::io::Write;
use std::path::Path;

const LIMIT: usize = 150 * 1024;

fn gz(bytes: &[u8]) -> usize {
    let mut e = GzEncoder::new(Vec::new(), Compression::best());
    // Writing to a Vec cannot fail.
    let _ = e.write_all(bytes);
    e.finish().map_or(0, |v| v.len())
}

/// A module and everything it imports statically.
fn modules(dir: &Path, name: &str, seen: &mut BTreeSet<String>) {
    if !seen.insert(name.into()) {
        return;
    }
    let text = fs::read_to_string(dir.join(name)).unwrap_or_default();
    for line in text.lines().filter(|l| l.starts_with("import ")) {
        if let Some(m) = line.split("\"./").nth(1).and_then(|x| x.split('"').next()) {
            modules(dir, m, seen);
        }
    }
}

pub fn report(out: &Path) -> Result<bool, String> {
    let assets = fs::read_dir(out.join("assets"))
        .map_err(|e| format!("build the site first: {e}"))?
        .flatten()
        .next()
        .ok_or("no assets")?
        .path();
    let read = |p: &Path| fs::read(p).map_err(|e| format!("{}: {e}", p.display()));
    let css = gz(&read(&assets.join("style.css"))?);
    let font = read(&assets.join("fonts/atkinson-next.woff2"))?.len();
    println!(
        "{:<34}{:>9}{:>9}{:>9}{:>10}{:>11}",
        "page (gzip, KB)", "HTML", "CSS", "JS", "total", "with font"
    );
    let kb = |n: usize| format!("{:.1}", n as f64 / 1024.0);
    let mut ok = true;
    let mut worst: Vec<(usize, String, usize, usize)> = Vec::new();
    let mut dirs = vec![out.to_path_buf()];
    while let Some(d) = dirs.pop() {
        for e in fs::read_dir(&d).map_err(|e| e.to_string())?.flatten() {
            let p = e.path();
            if p.is_dir() {
                dirs.push(p);
            } else if p.extension().is_some_and(|x| x == "html") {
                let html = read(&p)?;
                let text = String::from_utf8_lossy(&html);
                let script = text
                    .split("type=\"module\" src=\"")
                    .nth(1)
                    .and_then(|x| x.split('"').next())
                    .and_then(|x| x.rsplit('/').next())
                    .unwrap_or("core.js");
                let mut seen = BTreeSet::from(["theme.js".to_string()]);
                modules(&assets, script, &mut seen);
                let js = seen
                    .iter()
                    .map(|m| read(&assets.join(m)).map(|b| gz(&b)))
                    .sum::<Result<usize, _>>()?;
                let h = gz(&html);
                let name = p.strip_prefix(out).unwrap_or(&p).display().to_string();
                worst.push((h + css + js, name, h, js));
            }
        }
    }
    worst.sort_by(|a, b| (b.0, &a.1).cmp(&(a.0, &b.1)));
    let key = [
        "index.html",
        "build/index.html",
        "explore/index.html",
        "my/index.html",
        "map/index.html",
        "projects/index.html",
    ];
    let heaviest = worst.first().map(|w| w.1.clone()).unwrap_or_default();
    for (total, name, h, js) in &worst {
        ok &= *total <= LIMIT;
        if key.contains(&name.as_str()) || *name == heaviest || *total > LIMIT {
            println!(
                "{name:<34}{:>9}{:>9}{:>9}{:>10}{:>11}",
                kb(*h),
                kb(css),
                kb(*js),
                kb(*total),
                kb(total + font)
            );
        }
    }
    println!("\ndeferred:");
    for f in ["engine/engine_bg.wasm", "engine/engine.js", "data/graph.json"] {
        println!("{f:<34}{:>9}", kb(gz(&read(&assets.join(f))?)));
    }
    let shards: Vec<usize> = fs::read_dir(assets.join("data/resources"))
        .map_err(|e| e.to_string())?
        .flatten()
        .filter_map(|e| fs::read(e.path()).ok())
        .map(|b| gz(&b))
        .collect();
    println!(
        "{:<34}{:>9}  (largest {}, {} files)",
        "data/resources/*.json",
        kb(shards.iter().sum()),
        kb(shards.iter().copied().max().unwrap_or(0)),
        shards.len()
    );
    println!(
        "\n{} pages; heaviest is {heaviest}; limit {} KB: {}",
        worst.len(),
        LIMIT / 1024,
        if ok { "pass" } else { "FAIL" }
    );
    Ok(ok)
}
