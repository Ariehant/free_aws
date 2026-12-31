//! Prerequisite graph: closure, cycle detection and ordering.

use crate::model::Catalog;
use std::collections::{BTreeMap, BTreeSet};

/// All skills required, directly or not, to reach `targets`, targets included.
/// Descent stops at skills in `known`, which are left out.
pub fn closure(
    catalog: &Catalog,
    targets: impl IntoIterator<Item = String>,
    known: &BTreeSet<String>,
) -> BTreeSet<String> {
    let mut seen = BTreeSet::new();
    let mut stack: Vec<String> = targets.into_iter().collect();
    while let Some(id) = stack.pop() {
        if known.contains(&id) || seen.contains(&id) {
            continue;
        }
        if let Some(skill) = catalog.skills.get(&id) {
            stack.extend(skill.requires.iter().cloned());
            seen.insert(id);
        }
    }
    seen
}

/// Mastering a skill implies its prerequisites.
pub fn expand_known(catalog: &Catalog, known: impl IntoIterator<Item = String>) -> BTreeSet<String> {
    closure(catalog, known, &BTreeSet::new())
}

/// A prerequisite cycle, first node repeated at the end, if there is one.
pub fn find_cycle(catalog: &Catalog) -> Option<Vec<String>> {
    #[derive(Clone, Copy, PartialEq)]
    enum Mark {
        Open,
        Done,
    }
    let mut marks: BTreeMap<&str, Mark> = BTreeMap::new();
    for root in catalog.skills.keys() {
        if marks.contains_key(root.as_str()) {
            continue;
        }
        // Explicit stack: depth must not depend on catalog size.
        let mut stack: Vec<(&str, usize)> = vec![(root, 0)];
        marks.insert(root, Mark::Open);
        while let Some((id, next)) = stack.pop() {
            let requires = catalog
                .skills
                .get(id)
                .map(|s| s.requires.as_slice())
                .unwrap_or_default();
            let Some(dep) = requires.get(next) else {
                marks.insert(id, Mark::Done);
                continue;
            };
            stack.push((id, next + 1));
            match marks.get(dep.as_str()) {
                Some(Mark::Done) => {}
                Some(Mark::Open) => {
                    let start = stack.iter().position(|(n, _)| *n == dep).unwrap_or(0);
                    let mut cycle: Vec<String> = stack[start..].iter().map(|(n, _)| n.to_string()).collect();
                    cycle.push(dep.clone());
                    return Some(cycle);
                }
                None => {
                    marks.insert(dep, Mark::Open);
                    stack.push((dep, 0));
                }
            }
        }
    }
    None
}

/// Order `needed` so that prerequisites always come first.
///
/// Among skills that are ready, easier levels come first, then skills whose
/// recommended background is already placed, then the domain in progress, so
/// that a path does not hop between subjects without a reason.
/// `Err` holds the skills stuck in or behind a cycle.
pub fn order(catalog: &Catalog, needed: &BTreeSet<String>) -> Result<Vec<String>, Vec<String>> {
    let mut remaining: BTreeSet<&str> = needed.iter().map(String::as_str).collect();
    let mut out: Vec<String> = Vec::with_capacity(needed.len());
    let mut current = "";
    let rank: BTreeMap<&str, usize> = catalog
        .domains
        .iter()
        .enumerate()
        .map(|(i, d)| (d.id.as_str(), i))
        .collect();
    while !remaining.is_empty() {
        let best = remaining
            .iter()
            .filter_map(|id| catalog.skills.get(*id))
            .filter(|s| !s.requires.iter().any(|r| remaining.contains(r.as_str())))
            .min_by_key(|s| {
                let waiting = s.recommends.iter().filter(|r| remaining.contains(r.as_str())).count();
                (
                    s.level,
                    waiting,
                    s.domain != current,
                    rank.get(s.domain.as_str()).copied().unwrap_or(usize::MAX),
                    s.id.as_str(),
                )
            });
        let Some(skill) = best else {
            return Err(remaining.into_iter().map(String::from).collect());
        };
        remaining.remove(skill.id.as_str());
        current = &skill.domain;
        out.push(skill.id.clone());
    }
    Ok(out)
}
