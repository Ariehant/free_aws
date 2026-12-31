//! Display-ready versions of records, so templates hold no logic.

use pathway_core::engine::{Step, StepKind, hours};
use pathway_core::model::{
    Access, Award, Catalog, CostClass, Credential, Domain, EvidenceMethod, Goal, GoalKind, Project, Resource, Skill,
    Status,
};
use std::collections::BTreeSet;

pub const REPO: &str = "https://github.com/Ariehant/free_aws";

pub struct Page {
    pub base: String,
    pub assets: String,
    pub csp: &'static str,
    pub repo: &'static str,
    pub nav: &'static str,
    pub script: &'static str,
    pub title: String,
    pub description: String,
}

impl Page {
    pub fn menu(&self) -> &'static [(&'static str, &'static str)] {
        &[
            ("build", "Build a path"),
            ("paths", "Paths"),
            ("map", "Map"),
            ("explore", "Courses"),
            ("projects", "Projects"),
            ("my", "My learning"),
        ]
    }
}

pub struct Mini {
    pub title: String,
    pub url: String,
    pub access: &'static str,
    pub access_label: &'static str,
}

pub struct StepView {
    pub kind: &'static str,
    pub kind_label: &'static str,
    pub title: String,
    pub href: String,
    pub time: String,
    pub weeks: String,
    pub badges: Vec<(&'static str, &'static str)>,
    pub reasons: Vec<String>,
    pub checks: Vec<String>,
    pub brief: String,
    pub alternatives: Vec<Mini>,
    /// What the browser needs to record this step as done.
    pub json: String,
}

pub fn step(c: &Catalog, base: &str, s: &Step) -> StepView {
    let resource = c.resources.get(&s.item);
    let project = (s.kind == StepKind::Project).then(|| c.projects.get(&s.item)).flatten();
    let (kind, kind_label) = match s.kind {
        StepKind::Learn => ("learn", "Learn"),
        StepKind::Check => ("check", "Check"),
        StepKind::Project => ("project", "Project"),
        StepKind::Gap => ("gap", "Not covered"),
        StepKind::Finish if resource.is_some_and(|r| r.awards.is_some()) => ("finish", "Earn it"),
        StepKind::Finish => ("finish", "Prepare"),
    };
    let href = match (s.kind, resource) {
        (StepKind::Project, _) => format!("{base}/projects/{}/", s.item),
        (StepKind::Gap, _) => format!("{base}/skills/{}/", s.item),
        (_, Some(r)) => r.url.clone(),
        _ => String::new(),
    };
    let mut badges = Vec::new();
    if let Some(r) = resource {
        badges.push((r.access.slug(), r.access.label()));
        if r.own_account {
            badges.push(("billable", "Uses your AWS account"));
        }
        if r.awards.is_some() {
            badges.push(("award", earns(r)));
        }
    }
    if let Some(p) = project {
        badges.push((p.cost.slug(), p.cost.label()));
    }
    let gap = s.kind == StepKind::Gap;
    StepView {
        kind,
        kind_label,
        title: s.title.clone(),
        href,
        time: match (gap, s.kind, s.minutes_published) {
            (true, ..) => String::new(),
            (_, StepKind::Learn | StepKind::Finish, false) => format!("about {} (allowance)", hours(s.minutes)),
            _ => hours(s.minutes),
        },
        weeks: if gap {
            String::new()
        } else if s.start_week == s.end_week {
            format!("Week {}", s.start_week)
        } else {
            format!("Weeks {}–{}", s.start_week, s.end_week)
        },
        badges,
        reasons: s.reasons.clone(),
        checks: if s.kind == StepKind::Check {
            s.skills
                .iter()
                .filter_map(|k| c.skills.get(k))
                .map(|k| k.check.clone())
                .collect()
        } else {
            Vec::new()
        },
        brief: project.map(|p| p.brief.clone()).unwrap_or_default(),
        alternatives: s
            .alternatives
            .iter()
            .filter_map(|id| c.resources.get(id))
            .map(|r| Mini {
                title: r.title.clone(),
                url: r.url.clone(),
                access: r.access.slug(),
                access_label: r.access.label(),
            })
            .collect(),
        json: tick(&s.id, &s.title, kind, &s.item, &s.skills, s.minutes),
    }
}

/// Matches what `setDone` in web/core.js stores.
pub fn tick(id: &str, title: &str, kind: &str, item: &str, skills: &[String], minutes: u32) -> String {
    serde_json::json!({
        "id": id, "title": title, "kind": kind, "item": item, "skills": skills, "minutes": minutes
    })
    .to_string()
}

pub struct EvidenceView {
    pub url: String,
    pub method: &'static str,
    pub supports: String,
}

pub struct ResourceView {
    pub id: String,
    pub title: String,
    pub url: String,
    pub provider: String,
    pub kind: &'static str,
    pub level: &'static str,
    pub time: String,
    pub access: &'static str,
    pub access_label: &'static str,
    pub own_account: bool,
    pub earns: &'static str,
    pub retired: bool,
    pub status: &'static str,
    pub status_note: String,
    pub outcomes: Vec<String>,
    pub skills: Vec<(String, String)>,
    pub prerequisites: Vec<(String, String)>,
    pub languages: String,
    pub services: String,
    pub verified_on: String,
    pub evidence: Vec<EvidenceView>,
}

pub fn names(c: &Catalog, ids: &[String]) -> Vec<(String, String)> {
    ids.iter()
        .filter_map(|id| c.skills.get(id))
        .map(|s| (s.id.clone(), s.name.clone()))
        .collect()
}

/// Matches `EARNS` in web/steps.js.
pub fn earns(r: &Resource) -> &'static str {
    match r.awards {
        Some(Award::Certification) => "Earns a certification",
        Some(Award::Microcredential) => "Earns a microcredential",
        Some(Award::Badge) => "Earns a badge",
        None => "",
    }
}

pub fn resource(c: &Catalog, r: &Resource) -> ResourceView {
    ResourceView {
        id: r.id.clone(),
        title: r.title.clone(),
        url: r.url.clone(),
        provider: r.provider.clone(),
        kind: r.kind.label(),
        level: r.level.label(),
        time: r.minutes.map_or("Duration not confirmed".into(), hours),
        access: r.access.slug(),
        access_label: r.access.label(),
        own_account: r.own_account,
        earns: earns(r),
        retired: r.status != Status::Active,
        status: match r.status {
            Status::Active => "Active",
            Status::Unverified => "Link unverified",
            Status::Deprecated => "Retired",
            Status::Unavailable => "Unavailable",
        },
        status_note: r.status_note.clone().unwrap_or_default(),
        outcomes: r.outcomes.clone(),
        skills: names(c, &r.skills),
        prerequisites: names(c, &r.prerequisites),
        languages: r.languages.join(", "),
        services: r.services.join(", "),
        verified_on: r.verified_on.clone().unwrap_or_default(),
        evidence: r
            .evidence
            .iter()
            .map(|e| EvidenceView {
                url: e.url.clone(),
                method: match e.method {
                    EvidenceMethod::OfficialPage => "official page",
                    EvidenceMethod::OfficialListing => "official listing",
                    EvidenceMethod::SearchIndex => "official page, read through a search index",
                },
                supports: e.supports.clone(),
            })
            .collect(),
    }
}

/// Active first, then free, easier and alphabetical.
pub fn sorted<'a>(list: impl Iterator<Item = &'a Resource>) -> Vec<&'a Resource> {
    let mut v: Vec<_> = list.collect();
    v.sort_by_key(|r| {
        (
            r.status != Status::Active,
            r.access != Access::Free,
            r.level,
            r.title.clone(),
        )
    });
    v
}

pub fn goal_groups(c: &Catalog) -> Vec<(&'static str, Vec<&Goal>)> {
    [
        (GoalKind::Start, "Start learning"),
        (GoalKind::Become, "Work toward a role"),
        (GoalKind::Build, "Build something"),
        (GoalKind::Move, "Move into another field"),
        (GoalKind::Certify, "Prepare for an AWS certification"),
        (GoalKind::Microcredential, "Earn a free AWS microcredential"),
        (GoalKind::Badge, "Earn a free AWS badge"),
    ]
    .into_iter()
    .map(|(kind, label)| (label, c.goals.iter().filter(|g| g.kind == kind).collect::<Vec<_>>()))
    .filter(|(_, v)| !v.is_empty())
    .collect()
}

#[derive(Clone)]
pub struct PartView {
    pub name: String,
    pub weight: u32,
    pub skills: Vec<(String, String)>,
}

#[derive(Clone)]
pub struct CredentialView {
    pub award: &'static str,
    pub facts: Vec<String>,
    pub url: String,
    pub note: String,
    pub checked_on: String,
    pub not_covered: Vec<String>,
    pub parts: Vec<PartView>,
}

pub fn credential(c: &Catalog, x: &Credential) -> CredentialView {
    let mut facts = Vec::new();
    facts.extend(x.code.as_ref().map(|code| format!("Exam {code}")));
    facts.push(
        x.fee_usd
            .map_or("Free".into(), |fee| format!("The exam costs {fee} USD before tax")),
    );
    CredentialView {
        award: x.award.label(),
        facts,
        url: x.url.clone(),
        note: x.note.clone(),
        checked_on: x.checked_on.clone(),
        not_covered: x.not_covered.clone(),
        parts: x
            .parts
            .iter()
            .map(|p| PartView {
                name: p.name.clone(),
                weight: p.weight,
                skills: names(c, &p.skills),
            })
            .collect(),
    }
}

/// Names of the fields a project joins; empty when it stays in one.
pub fn mix(c: &Catalog, p: &Project) -> String {
    if !c.mixes_fields(&p.skills) {
        return String::new();
    }
    let fields = c.domains_of_skills(&p.skills);
    let names: Vec<&str> = fields
        .iter()
        .filter_map(|d| c.domain(d))
        .map(|d| d.name.as_str())
        .collect();
    names.join(" + ")
}

/// Domains under their group headings, in catalog order.
pub fn domain_groups(c: &Catalog) -> Vec<(&str, Vec<&Domain>)> {
    let mut out: Vec<(&str, Vec<&Domain>)> = Vec::new();
    for d in &c.domains {
        match out.iter_mut().find(|(g, _)| *g == d.group) {
            Some((_, v)) => v.push(d),
            None => out.push((&d.group, vec![d])),
        }
    }
    out
}

/// Menu choices under their group headings. A family comes before its first
/// part, so people who know a field by its broad name find it at once.
pub fn field_choices(c: &Catalog) -> Vec<(String, Vec<(String, String)>)> {
    let mut seen = BTreeSet::new();
    domain_groups(c)
        .into_iter()
        .map(|(group, domains)| {
            let mut out = Vec::new();
            for d in domains {
                if let Some(f) = d.family.as_ref().filter(|f| seen.insert((*f).clone())) {
                    let name = c.field_name(f).unwrap_or(f);
                    out.push((f.clone(), format!("{name}: all parts")));
                }
                out.push((d.id.clone(), d.name.clone()));
            }
            (group.to_string(), out)
        })
        .collect()
}

pub struct DomainLinks {
    pub id: String,
    pub name: String,
    pub summary: String,
    pub builds_on: Vec<(String, String)>,
    pub leads_to: Vec<(String, String)>,
}

pub fn domain_links(c: &Catalog, d: &Domain) -> DomainLinks {
    let mut on = BTreeSet::new();
    let mut to = BTreeSet::new();
    for s in c.skills.values() {
        for r in s.requires.iter().filter_map(|r| c.skills.get(r)) {
            if s.domain == d.id && r.domain != d.id {
                on.insert(r.domain.as_str());
            }
            if r.domain == d.id && s.domain != d.id {
                to.insert(s.domain.as_str());
            }
        }
    }
    let resolve = |set: BTreeSet<&str>| {
        c.domains
            .iter()
            .filter(|x| set.contains(x.id.as_str()))
            .map(|x| (x.id.clone(), x.name.clone()))
            .collect()
    };
    DomainLinks {
        id: d.id.clone(),
        name: d.name.clone(),
        summary: d.summary.clone(),
        builds_on: resolve(on),
        leads_to: resolve(to),
    }
}

pub fn projects_of<'a>(c: &'a Catalog, domain: &str) -> Vec<&'a Project> {
    let mut v: Vec<_> = c.projects.values().filter(|p| p.domain == domain).collect();
    v.sort_by_key(|p| (p.level, p.cost != CostClass::Local, p.id.clone()));
    v
}

/// Skill id, name and domain name.
pub type SkillLink = (String, String, String);

pub fn skill_links(c: &Catalog, s: &Skill) -> Vec<(&'static str, Vec<SkillLink>)> {
    let row = |x: &Skill| {
        let domain = c.domain(&x.domain).map_or("", |d| &d.name);
        (x.id.clone(), x.name.clone(), domain.to_string())
    };
    let listed = |ids: &[String]| ids.iter().filter_map(|i| c.skills.get(i)).map(row).collect::<Vec<_>>();
    let unlocks = c
        .skills
        .values()
        .filter(|x| x.requires.contains(&s.id))
        .map(row)
        .collect();
    [
        ("Learn first", listed(&s.requires)),
        ("Helpful first", listed(&s.recommends)),
        ("What it opens up", unlocks),
        ("Related", listed(&s.related)),
    ]
    .into_iter()
    .filter(|(_, v)| !v.is_empty())
    .collect()
}
