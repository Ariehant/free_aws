//! Checks that a catalog is internally consistent and honest about sources.

use crate::date::Date;
use crate::graph;
use crate::model::{Access, Award, Catalog, Goal, GoalKind, Level, Status};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "kebab-case")]
pub enum Severity {
    Error,
    Warning,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Issue {
    pub severity: Severity,
    pub code: &'static str,
    pub record: String,
    pub message: String,
}

/// Records not re-checked for this long are flagged.
pub const STALE_AFTER_DAYS: i64 = 180;

/// Hosts AWS publishes on. A record whose provider is AWS must link to one.
const AWS_HOSTS: &[&str] = &[
    "aws.amazon.com",
    "skillbuilder.aws",
    "workshops.aws",
    "awsstatic.com",
    "awseducate.com",
    "opendata.aws",
    "docs.amplify.aws",
    "awsacademy.com",
];
/// GitHub organisations run by AWS.
const AWS_GITHUB: &[&str] = &[
    "aws",
    "aws-samples",
    "awslabs",
    "aws-solutions-library-samples",
    "aws-robotics",
    "aws-greengrass",
    "amazon-braket",
    "aws-ia",
];

/// Host and path of a safe link: https, no credentials, no odd characters.
pub fn safe_url(url: &str) -> Option<(&str, &str)> {
    let rest = url.strip_prefix("https://")?;
    if url.len() > 500
        || !url.is_ascii()
        || url
            .bytes()
            .any(|b| b <= b' ' || b == 127 || matches!(b, b'"' | b'\'' | b'<' | b'>' | b'\\' | b'`'))
    {
        return None;
    }
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let (host, path) = rest.split_at(end);
    let host_ok = host.contains('.')
        && !host.starts_with('.')
        && !host.ends_with('.')
        && host
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'.' || b == b'-');
    host_ok.then_some((host, path))
}

pub fn is_official(url: &str) -> bool {
    let Some((host, path)) = safe_url(url) else {
        return false;
    };
    if host == "github.com" {
        let org = path.trim_start_matches('/').split('/').next().unwrap_or("");
        return AWS_GITHUB.contains(&org);
    }
    AWS_HOSTS
        .iter()
        .any(|h| host == *h || host.strip_suffix(h).is_some_and(|p| p.ends_with('.')))
}

fn is_slug(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 80
        && !id.starts_with('-')
        && !id.ends_with('-')
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// Plain text only: markup in imported metadata is rejected, not cleaned.
fn is_plain(s: &str) -> bool {
    !s.trim().is_empty()
        && s.trim() == s
        && !s.chars().any(|c| {
            c == '<'
                || c == '>'
                || c.is_control()
                || ('\u{202a}'..='\u{202e}').contains(&c)
                || ('\u{2066}'..='\u{2069}').contains(&c)
        })
}

struct Report(Vec<Issue>);

impl Report {
    fn error(&mut self, code: &'static str, record: &str, message: impl Into<String>) {
        self.push(Severity::Error, code, record, message.into());
    }
    fn warn(&mut self, code: &'static str, record: &str, message: impl Into<String>) {
        self.push(Severity::Warning, code, record, message.into());
    }
    fn push(&mut self, severity: Severity, code: &'static str, record: &str, message: String) {
        self.0.push(Issue {
            severity,
            code,
            record: record.into(),
            message,
        });
    }
    fn id(&mut self, kind: &str, id: &str) {
        if !is_slug(id) {
            self.error(
                "bad-id",
                &format!("{kind} {id}"),
                "ids use lowercase letters, digits and hyphens",
            );
        }
    }
    fn text(&mut self, record: &str, field: &str, value: &str) {
        if !is_plain(value) {
            self.error(
                "bad-text",
                record,
                format!("{field} must be plain, trimmed, non-empty text"),
            );
        }
    }
}

/// `today` is passed in to keep validation reproducible.
pub fn validate(c: &Catalog, today: Date) -> Vec<Issue> {
    let mut r = Report(Vec::new());
    for d in &c.duplicates {
        r.error("duplicate-id", d, "declared more than once");
    }
    let skill_exists = |id: &String| c.skills.contains_key(id);

    for f in &c.families {
        let rec = format!("family {}", f.id);
        r.id("family", &f.id);
        r.text(&rec, "name", &f.name);
        if c.domain(&f.id).is_some() || c.families.iter().filter(|x| x.id == f.id).count() > 1 {
            r.error("duplicate-id", &rec, "another domain or family has this id");
        }
        if c.members(&f.id).count() < 2 {
            r.error("small-family", &rec, "needs at least two domains");
        }
    }
    for d in &c.domains {
        let rec = format!("domain {}", d.id);
        r.id("domain", &d.id);
        if let Some(f) = &d.family
            && !c.families.iter().any(|x| x.id == *f)
        {
            r.error("unknown-family", &rec, format!("belongs to unknown family \"{f}\""));
        }
        r.text(&rec, "name", &d.name);
        r.text(&rec, "summary", &d.summary);
        r.text(&rec, "group", &d.group);
        if let Some(census) = &d.census {
            if Date::parse(&census.counted_on).is_none_or(|x| x > today) {
                r.error("bad-date", &rec, "census date is invalid or in the future");
            }
            if !is_official(&census.source) {
                r.error("bad-source", &rec, "census source must be an official AWS page");
            }
        }
        for level in Level::ALL {
            if !c.projects.values().any(|p| p.domain == d.id && p.level == level) {
                r.error("missing-project", &rec, format!("has no {} project", level.slug()));
            }
            if !c.skills.values().any(|s| s.domain == d.id && s.level == level) {
                r.warn("missing-level", &rec, format!("has no {} skill", level.slug()));
            }
        }
    }

    for s in c.skills.values() {
        let rec = format!("skill {}", s.id);
        r.id("skill", &s.id);
        r.text(&rec, "name", &s.name);
        r.text(&rec, "summary", &s.summary);
        r.text(&rec, "area", &s.area);
        r.text(&rec, "check", &s.check);
        for (field, ids) in [
            ("requires", &s.requires),
            ("recommends", &s.recommends),
            ("related", &s.related),
        ] {
            for id in ids {
                if !skill_exists(id) {
                    r.error("missing-prerequisite", &rec, format!("{field} unknown skill \"{id}\""));
                } else if *id == s.id {
                    r.error("self-reference", &rec, format!("{field} itself"));
                }
            }
        }
        for id in &s.requires {
            if c.skills.get(id).is_some_and(|p| p.level > s.level) {
                r.warn(
                    "level-inversion",
                    &rec,
                    format!("requires \"{id}\", which is a higher level"),
                );
            }
        }
        if !c.resources_for(&s.id).any(|x| x.status == Status::Active) {
            r.warn("untaught-skill", &rec, "no active resource teaches it");
        } else if !c
            .resources_for(&s.id)
            .any(|x| x.status == Status::Active && x.access == Access::Free)
        {
            r.warn("no-free-resource", &rec, "no confirmed free resource teaches it");
        }
    }
    if let Some(cycle) = graph::find_cycle(c) {
        r.error(
            "cycle",
            &format!("skill {}", cycle[0]),
            format!("circular prerequisite: {}", cycle.join(" -> ")),
        );
    }

    let mut urls: BTreeMap<&str, &str> = BTreeMap::new();
    for x in c.resources.values() {
        let rec = format!("resource {}", x.id);
        r.id("resource", &x.id);
        r.text(&rec, "title", &x.title);
        r.text(&rec, "provider", &x.provider);
        for o in &x.outcomes {
            r.text(&rec, "outcomes", o);
        }
        if safe_url(&x.url).is_none() {
            r.error("bad-url", &rec, "url must be a plain https link");
        } else if x.provider == "AWS" && !is_official(&x.url) {
            r.error("unofficial-url", &rec, "an AWS resource must link to an AWS site");
        }
        if let Some(other) = urls.insert(&x.url, &x.id) {
            r.error("duplicate-url", &rec, format!("same url as \"{other}\""));
        }
        if x.skills.is_empty() {
            r.error("no-skills", &rec, "must teach at least one skill");
        }
        for id in x.skills.iter().chain(&x.prerequisites) {
            if !skill_exists(id) {
                r.error(
                    "missing-prerequisite",
                    &rec,
                    format!("refers to unknown skill \"{id}\""),
                );
            }
        }
        for id in &x.prerequisites {
            if x.skills.contains(id) {
                r.error("self-reference", &rec, format!("both teaches and requires \"{id}\""));
            }
        }
        if x.minutes.is_some_and(|m| m == 0 || m > 200 * 60) {
            r.error(
                "bad-duration",
                &rec,
                "minutes must be between 1 and 12000; leave it out when unknown",
            );
        }
        for e in &x.evidence {
            r.text(&rec, "evidence.supports", &e.supports);
            if safe_url(&e.url).is_none() {
                r.error("bad-url", &rec, "evidence url must be a plain https link");
            }
        }
        // The two claims learners rely on most must be traceable.
        if x.evidence.is_empty() && (x.access != Access::Unverified || x.minutes.is_some() || x.verified_on.is_some()) {
            r.error(
                "no-evidence",
                &rec,
                "states access, duration or verification without evidence",
            );
        }
        match x.verified_on.as_deref().map(Date::parse) {
            None if x.status == Status::Active => r.error("unverified-active", &rec, "active records need verified_on"),
            None => {}
            Some(None) => r.error("bad-date", &rec, "verified_on must be YYYY-MM-DD"),
            Some(Some(d)) if d > today => r.error("bad-date", &rec, "verified_on is in the future"),
            Some(Some(d)) if today.days() - d.days() > STALE_AFTER_DAYS => {
                r.warn(
                    "stale",
                    &rec,
                    format!("not re-checked for over {STALE_AFTER_DAYS} days"),
                );
            }
            Some(Some(_)) => {}
        }
        if let Some(id) = &x.replaced_by
            && !c.resources.contains_key(id)
        {
            r.error(
                "missing-replacement",
                &rec,
                format!("replaced_by unknown resource \"{id}\""),
            );
        }
        if x.status == Status::Deprecated && x.status_note.is_none() {
            r.error("no-status-note", &rec, "say why it is deprecated");
        }
    }

    for p in c.projects.values() {
        let rec = format!("project {}", p.id);
        r.id("project", &p.id);
        for (f, v) in [
            ("title", &p.title),
            ("brief", &p.brief),
            ("free_option", &p.free_option),
        ] {
            r.text(&rec, f, v);
        }
        for v in p.criteria.iter().chain(&p.artifacts) {
            r.text(&rec, "criteria/artifacts", v);
        }
        if p.criteria.len() < 2 || p.artifacts.is_empty() || p.hours == 0 {
            r.error(
                "incomplete-project",
                &rec,
                "needs hours, two or more criteria and an artifact",
            );
        }
        if c.domain(&p.domain).is_none() {
            r.error(
                "unknown-domain",
                &rec,
                format!("belongs to unknown domain \"{}\"", p.domain),
            );
        }
        for id in &p.skills {
            if !skill_exists(id) {
                r.error("missing-prerequisite", &rec, format!("uses unknown skill \"{id}\""));
            }
        }
    }

    let mut seen: Vec<&str> = Vec::new();
    for g in &c.goals {
        let rec = format!("goal {}", g.id);
        r.id("goal", &g.id);
        if seen.contains(&g.id.as_str()) {
            r.error("duplicate-id", &rec, "declared more than once");
        }
        seen.push(&g.id);
        r.text(&rec, "name", &g.name);
        r.text(&rec, "summary", &g.summary);
        if g.skills.is_empty() {
            r.error("no-skills", &rec, "needs target skills");
        }
        for id in &g.skills {
            if !skill_exists(id) {
                r.error("missing-prerequisite", &rec, format!("targets unknown skill \"{id}\""));
            }
        }
        for id in &g.projects {
            if !c.projects.contains_key(id) {
                r.error("missing-project", &rec, format!("needs unknown project \"{id}\""));
            }
        }
        check_move(c, g, &rec, &mut r);
        check_credential(c, g, &rec, today, &mut r);
        for id in &g.finish {
            if !c.resources.contains_key(id) {
                r.error(
                    "missing-resource",
                    &rec,
                    format!("finishes with unknown resource \"{id}\""),
                );
            }
        }
    }
    let mut out = r.0;
    out.sort_by(|a, b| (a.severity, &a.record, a.code).cmp(&(b.severity, &b.record, b.code)));
    out
}

/// A move must name two real fields and prove itself with work in both.
fn check_move(c: &Catalog, g: &Goal, rec: &str, r: &mut Report) {
    let (GoalKind::Move, Some(from), Some(into)) = (g.kind, &g.from, &g.into) else {
        if g.kind == GoalKind::Move || g.from.is_some() || g.into.is_some() {
            r.error("bad-move", rec, "a move, and only a move, needs both from and into");
        }
        return;
    };
    for d in [from, into] {
        if c.field_name(d).is_none() {
            r.error("bad-move", rec, format!("unknown domain or family \"{d}\""));
        }
    }
    let mixes = g.projects.iter().filter_map(|p| c.projects.get(p)).any(|p| {
        let fields = c.domains_of_skills(&p.skills);
        let uses = |id: &str| fields.iter().any(|f| c.overlap(id, f));
        uses(from) && uses(into)
    });
    if c.overlap(from, into) || !mixes {
        r.error("bad-move", rec, "needs a project that uses skills from both fields");
    }
}

fn check_credential(c: &Catalog, g: &Goal, rec: &str, today: Date, r: &mut Report) {
    let Some(x) = &g.credential else {
        if g.kind.is_credential() {
            r.error("no-credential", rec, "say what AWS awards and where it is described");
        }
        return;
    };
    let expected = match x.award {
        Award::Certification => GoalKind::Certify,
        Award::Microcredential => GoalKind::Microcredential,
        Award::Badge => GoalKind::Badge,
    };
    if g.kind != expected {
        r.error("bad-credential", rec, "goal kind and award do not match");
    }
    if !is_official(&x.url) {
        r.error("bad-credential", rec, "url must be an official AWS page");
    }
    r.text(rec, "credential.note", &x.note);
    for t in &x.not_covered {
        r.text(rec, "credential.not_covered", t);
    }
    match Date::parse(&x.checked_on) {
        Some(d) if d > today => r.error("bad-date", rec, "checked_on is in the future"),
        Some(d) if today.days() - d.days() > STALE_AFTER_DAYS => {
            r.warn("stale", rec, format!("not re-checked for over {STALE_AFTER_DAYS} days"));
        }
        Some(_) => {}
        None => r.error("bad-date", rec, "checked_on must be YYYY-MM-DD"),
    }
    if x.award == Award::Certification && x.parts.iter().map(|p| p.weight).sum::<u32>() != 100 {
        r.error("bad-credential", rec, "exam sections must add up to 100 percent");
    }
    let taught = graph::closure(c, g.skills.iter().cloned(), &BTreeSet::new());
    for p in &x.parts {
        r.text(rec, "credential.part.name", &p.name);
        for s in p.skills.iter().filter(|s| !taught.contains(*s)) {
            r.error(
                "bad-credential",
                rec,
                format!("\"{}\" counts \"{s}\", which the path does not teach", p.name),
            );
        }
    }
    // The award itself must be reachable, or the path has no end.
    if x.award != Award::Certification
        && !g
            .finish
            .iter()
            .filter_map(|f| c.resources.get(f))
            .any(|f| f.awards == Some(x.award))
    {
        r.error("bad-credential", rec, "must finish with a resource that awards it");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_safety() {
        assert!(safe_url("https://skillbuilder.aws/learn/x?a=1").is_some());
        for bad in [
            "http://aws.amazon.com/",
            "javascript:alert(1)",
            "data:text/html,x",
            "https://user@aws.amazon.com/",
            "https://aws.amazon.com:8443/",
            "https://aws.amazon.com/\"onclick=",
            "https://aws.amazon.com/a b",
            "https://localhost/",
            "https://AWS.amazon.com/",
            "//aws.amazon.com",
        ] {
            assert!(safe_url(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn official_hosts_cannot_be_spoofed() {
        assert!(is_official("https://docs.aws.amazon.com/x"));
        assert!(is_official("https://github.com/aws-samples/x"));
        assert!(!is_official("https://notskillbuilder.aws/"));
        assert!(!is_official("https://aws.amazon.com.evil.example/"));
        assert!(!is_official("https://github.com/someone/aws-samples"));
    }
}
