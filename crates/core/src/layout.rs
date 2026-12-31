//! Layered drawing of a prerequisite graph as accessible SVG.
//!
//! Shared by the static site generator and the Wasm module, so prebuilt and
//! personal maps look and behave the same.

use crate::model::Catalog;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

const NODE_W: i32 = 200;
const NODE_H: i32 = 60;
const GAP_X: i32 = 64;
const GAP_Y: i32 = 18;
const PAD: i32 = 12;

pub fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c => out.push(c),
        }
    }
    out
}

/// Draw `skills`. Nodes link to `{base}/skills/{id}/`. Skills outside
/// `home` domain (when given) are styled as coming from elsewhere.
pub fn svg(catalog: &Catalog, skills: &BTreeSet<String>, home: Option<&str>, base: &str, label: &str) -> String {
    let columns = columns(catalog, skills);
    let mut pos: BTreeMap<&str, (i32, i32)> = BTreeMap::new();
    let tallest = columns.iter().map(Vec::len).max().unwrap_or(0) as i32;
    let height = PAD * 2 + tallest * (NODE_H + GAP_Y) - GAP_Y;
    let width = PAD * 2 + columns.len() as i32 * (NODE_W + GAP_X) - GAP_X;
    for (x, col) in columns.iter().enumerate() {
        let used = col.len() as i32 * (NODE_H + GAP_Y) - GAP_Y;
        let top = (height - used) / 2;
        for (y, id) in col.iter().enumerate() {
            pos.insert(
                id,
                (PAD + x as i32 * (NODE_W + GAP_X), top + y as i32 * (NODE_H + GAP_Y)),
            );
        }
    }
    let mut out = String::new();
    let _ = write!(
        out,
        "<svg class=\"graph\" viewBox=\"0 0 {width} {height}\" width=\"{width}\" height=\"{height}\" role=\"group\" aria-label=\"{}\"><g class=\"edges\" aria-hidden=\"true\">",
        escape(label)
    );
    for id in skills {
        let Some(s) = catalog.skills.get(id) else {
            continue;
        };
        for (kind, from) in s
            .requires
            .iter()
            .map(|r| ("req", r))
            .chain(s.recommends.iter().map(|r| ("rec", r)))
        {
            let (Some(a), Some(b)) = (pos.get(from.as_str()), pos.get(id.as_str())) else {
                continue;
            };
            let (x1, y1, x2, y2) = (a.0 + NODE_W, a.1 + NODE_H / 2, b.0, b.1 + NODE_H / 2);
            // A recommended edge can point sideways or back; bow it clear.
            let bend = ((x2 - x1) / 2).max(28);
            let _ = write!(
                out,
                "<path class=\"edge {kind}\" data-from=\"{}\" data-to=\"{}\" d=\"M{x1} {y1}C{} {y1} {} {y2} {x2} {y2}\"/>",
                escape(from),
                escape(id),
                x1 + bend,
                x2 - bend
            );
        }
    }
    out.push_str("</g>");
    // Reading order for keyboard and screen-reader users is left to right.
    for id in columns.iter().flatten() {
        let s = &catalog.skills[id.as_str()];
        let (x, y) = pos[id.as_str()];
        let foreign = home.is_some_and(|h| h != s.domain);
        let _ = write!(
            out,
            "<a class=\"node {}{}\" data-skill=\"{}\" href=\"{}/skills/{}/\" aria-label=\"{}, {}\"><rect x=\"{x}\" y=\"{y}\" width=\"{NODE_W}\" height=\"{NODE_H}\" rx=\"10\"/><circle cx=\"{}\" cy=\"{}\" r=\"5\"/><text x=\"{}\" y=\"{y}\">",
            s.level.slug(),
            if foreign { " foreign" } else { "" },
            escape(id),
            escape(base),
            escape(id),
            escape(&s.name),
            s.level.slug(),
            x + 15,
            y + NODE_H / 2,
            x + 28,
        );
        let lines = wrap(&s.name, 19);
        // Centres the block of lines on the box.
        let first = NODE_H / 2 + 5 - (lines.len() as i32 - 1) * 17 / 2;
        for (i, l) in lines.iter().enumerate() {
            let _ = write!(
                out,
                // The space keeps words apart for screen readers.
                "<tspan x=\"{}\" y=\"{}\">{} </tspan>",
                x + 28,
                y + first + i as i32 * 17,
                escape(l)
            );
        }
        out.push_str("</text></a>");
    }
    out.push_str("</svg>");
    out
}

/// Longest-path layering, then a few barycentre sweeps to reduce crossings.
fn columns(catalog: &Catalog, skills: &BTreeSet<String>) -> Vec<Vec<String>> {
    let requires = |id: &str| -> Vec<&String> {
        catalog.skills[id]
            .requires
            .iter()
            .filter(|r| skills.contains(*r))
            .collect()
    };
    let mut rank: BTreeMap<&str, usize> = BTreeMap::new();
    let present: Vec<&String> = skills.iter().filter(|s| catalog.skills.contains_key(*s)).collect();
    // Bounded relaxation: terminates even if handed a cyclic graph.
    for _ in 0..present.len() {
        let mut changed = false;
        for id in &present {
            let r = requires(id)
                .iter()
                .map(|p| rank.get(p.as_str()).copied().unwrap_or(0) + 1)
                .max()
                .unwrap_or(0);
            if rank.get(id.as_str()) != Some(&r) {
                rank.insert(id, r);
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    let mut cols: Vec<Vec<String>> = vec![Vec::new(); rank.values().max().map_or(0, |m| m + 1)];
    for (id, r) in &rank {
        cols[*r].push(id.to_string());
    }
    cols.retain(|c| !c.is_empty());
    for sweep in 0..6 {
        let at: BTreeMap<String, f64> = cols
            .iter()
            .flat_map(|c| {
                let mid = (c.len() as f64 - 1.0) / 2.0;
                c.iter().enumerate().map(move |(i, id)| (id.clone(), i as f64 - mid))
            })
            .collect();
        for col in &mut cols {
            let key = |id: &String| -> i64 {
                let near: Vec<f64> = if sweep % 2 == 0 {
                    requires(id).iter().filter_map(|p| at.get(*p).copied()).collect()
                } else {
                    present
                        .iter()
                        .filter(|n| catalog.skills[n.as_str()].requires.contains(id))
                        .filter_map(|n| at.get(*n).copied())
                        .collect()
                };
                let v = if near.is_empty() {
                    at[id]
                } else {
                    near.iter().sum::<f64>() / near.len() as f64
                };
                (v * 1000.0) as i64
            };
            col.sort_by_cached_key(|id| (key(id), id.clone()));
        }
    }
    cols
}

fn wrap(s: &str, width: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in s.split_whitespace() {
        match lines.last_mut() {
            Some(l) if l.chars().count() + 1 + word.chars().count() <= width => {
                l.push(' ');
                l.push_str(word);
            }
            _ => lines.push(word.into()),
        }
    }
    if lines.len() > 3 {
        lines.truncate(3);
        lines[2].push('…');
    }
    lines
}
