//! Places new records in the taxonomy and notices when they do not fit.
//!
//! Classification is data-driven: domains declare AWS category names and
//! keywords, so a new domain is a new data file, not a code change.

use crate::model::Catalog;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Public metadata about a learning resource before a person has reviewed it.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct RawRecord {
    pub title: String,
    pub url: String,
    pub description: String,
    /// AWS's own category, when published.
    pub category: String,
    pub level: String,
    pub duration: String,
    pub access: String,
    pub kind: String,
}

#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
pub struct Placement {
    pub domain: String,
    pub score: u32,
}

#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
pub struct EmergingTopic {
    pub topic: String,
    pub records: Vec<String>,
}

/// Lowercase words separated by single spaces, padded so that phrases can be
/// matched on word boundaries.
fn normalize(s: &str) -> String {
    let mut out = String::from(" ");
    for c in s.chars() {
        if c.is_alphanumeric() {
            out.extend(c.to_lowercase());
        } else if !out.ends_with(' ') {
            out.push(' ');
        }
    }
    if !out.ends_with(' ') {
        out.push(' ');
    }
    out
}

/// Domains a record belongs to, best first. Several is normal.
pub fn classify(catalog: &Catalog, record: &RawRecord) -> Vec<Placement> {
    let title = normalize(&record.title);
    let body = normalize(&record.description);
    let category = normalize(&record.category);
    let mut out: Vec<Placement> = catalog
        .domains
        .iter()
        .filter_map(|d| {
            let mut score = 0;
            if d.aws_categories.iter().any(|c| normalize(c) == category) {
                score += 6;
            }
            for k in &d.keywords {
                let k = normalize(k);
                if title.contains(&k) {
                    score += 4;
                } else if body.contains(&k) {
                    score += 1;
                }
            }
            (score > 0).then(|| Placement {
                domain: d.id.clone(),
                score,
            })
        })
        .collect();
    let order = |id: &str| catalog.domains.iter().position(|d| d.id == id);
    out.sort_by_key(|p| (std::cmp::Reverse(p.score), order(&p.domain)));
    // Drop incidental mentions when there is a clear home.
    let best = out.first().map_or(0, |p| p.score);
    out.retain(|p| p.score * 3 >= best);
    out
}

const COMMON: &[&str] = &[
    "aws",
    "amazon",
    "introduction",
    "intro",
    "to",
    "the",
    "of",
    "and",
    "for",
    "with",
    "on",
    "in",
    "a",
    "an",
    "getting",
    "started",
    "fundamentals",
    "essentials",
    "basics",
    "using",
    "building",
    "learning",
    "plan",
    "course",
    "lab",
    "your",
    "part",
    "advanced",
    "level",
    "digital",
    "primer",
    "deep",
    "dive",
    "knowledge",
    "badge",
    "readiness",
    "path",
    "service",
    "services",
    "new",
];

/// Topics shared by two or more records that no domain claims. These are
/// proposals for a maintainer, not new domains.
pub fn emerging(catalog: &Catalog, records: &[RawRecord]) -> Vec<EmergingTopic> {
    let mut topics: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for r in records.iter().filter(|r| classify(catalog, r).is_empty()) {
        let mut keys: Vec<String> = Vec::new();
        if !r.category.trim().is_empty() {
            keys.push(normalize(&r.category).trim().to_string());
        }
        for w in normalize(&r.title).split_whitespace() {
            if w.len() > 2 && !COMMON.contains(&w) && !keys.iter().any(|k| k == w) {
                keys.push(w.to_string());
            }
        }
        for k in keys {
            topics.entry(k).or_default().push(r.title.clone());
        }
    }
    let mut out: Vec<EmergingTopic> = topics
        .into_iter()
        .filter(|(_, v)| v.len() >= 2)
        .map(|(topic, records)| EmergingTopic { topic, records })
        .collect();
    out.sort_by(|a, b| (b.records.len(), &a.topic).cmp(&(a.records.len(), &b.topic)));
    out
}
