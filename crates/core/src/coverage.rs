//! Measures how much of each domain the catalog really covers.

use crate::model::{Access, Catalog, EvidenceMethod, Status};
use serde::Serialize;

#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Indexing {
    /// AWS publishes a count and we hold at least that many checked records.
    Full,
    /// Some checked records, but completeness is not demonstrated.
    Partial,
    /// No checked record yet.
    Unverified,
}

impl Indexing {
    pub fn label(self) -> &'static str {
        match self {
            Indexing::Full => "Fully indexed",
            Indexing::Partial => "Partially indexed",
            Indexing::Unverified => "Unverified",
        }
    }
    pub fn slug(self) -> &'static str {
        match self {
            Indexing::Full => "full",
            Indexing::Partial => "partial",
            Indexing::Unverified => "none",
        }
    }
}

#[derive(Serialize, Clone, Debug)]
pub struct DomainCoverage {
    pub domain: String,
    pub name: String,
    pub indexing: Indexing,
    /// Active, checked records, cross-domain ones included.
    pub records: usize,
    pub free: usize,
    pub access_unverified: usize,
    pub duration_unknown: usize,
    /// Checked only through a search index, not on AWS's own page.
    pub indirect: usize,
    pub retired: usize,
    pub official_count: Option<u32>,
    pub skills: usize,
    pub skills_taught: usize,
    pub skills_taught_free: usize,
    pub oldest_check: Option<String>,
}

pub fn coverage(c: &Catalog) -> Vec<DomainCoverage> {
    c.domains
        .iter()
        .map(|d| {
            let all: Vec<_> = c
                .resources
                .values()
                .filter(|r| c.domains_of(r).contains(&d.id.as_str()))
                .collect();
            let active: Vec<_> = all.iter().filter(|r| r.status == Status::Active).collect();
            let skills: Vec<_> = c.skills.values().filter(|s| s.domain == d.id).collect();
            let taught = |free: bool| {
                skills
                    .iter()
                    .filter(|s| {
                        active
                            .iter()
                            .any(|r| r.skills.contains(&s.id) && (!free || r.access == Access::Free))
                    })
                    .count()
            };
            let official_count = d.census.as_ref().map(|x| x.count);
            let indexing = match official_count {
                _ if active.is_empty() => Indexing::Unverified,
                Some(n) if n > 0 && active.len() >= n as usize => Indexing::Full,
                _ => Indexing::Partial,
            };
            DomainCoverage {
                domain: d.id.clone(),
                name: d.name.clone(),
                indexing,
                records: active.len(),
                free: active.iter().filter(|r| r.access == Access::Free).count(),
                access_unverified: active.iter().filter(|r| r.access == Access::Unverified).count(),
                duration_unknown: active.iter().filter(|r| r.minutes.is_none()).count(),
                indirect: active
                    .iter()
                    .filter(|r| r.evidence.iter().all(|e| e.method == EvidenceMethod::SearchIndex))
                    .count(),
                retired: all.len() - active.len(),
                official_count,
                skills: skills.len(),
                skills_taught: taught(false),
                skills_taught_free: taught(true),
                oldest_check: active.iter().filter_map(|r| r.verified_on.clone()).min(),
            }
        })
        .collect()
}
