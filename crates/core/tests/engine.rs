//! Engine behaviour on a small hand-made catalog, independent of real data.

use pathway_core::classify::{RawRecord, classify, emerging};
use pathway_core::date::Date;
use pathway_core::engine::*;
use pathway_core::ics::{Schedule, calendar};
use pathway_core::model::*;
use pathway_core::validate::{Severity, validate};
use pathway_core::{coverage, graph, layout};
use serde_json::{Value, json};
use std::collections::BTreeSet;

fn skill(id: &str, level: &str, requires: &[&str]) -> Skill {
    serde_json::from_value(json!({
        "id": id, "name": id, "summary": "s", "domain": "d", "area": "a",
        "level": level, "requires": requires, "check": format!("do {id}")
    }))
    .unwrap()
}

fn resource(id: &str, skills: &[&str], extra: Value) -> Resource {
    let mut v = json!({
        "id": id, "title": id, "url": format!("https://skillbuilder.aws/{id}"),
        "kind": "course", "level": "beginner", "minutes": 60, "access": "free",
        "skills": skills, "verified_on": "2026-01-01",
        "evidence": [{"url": "https://skillbuilder.aws/", "method": "official-page", "supports": "all"}]
    });
    for (k, x) in extra.as_object().unwrap() {
        v[k] = x.clone();
    }
    serde_json::from_value(v).unwrap()
}

fn project(id: &str, level: &str, skills: &[&str]) -> Project {
    serde_json::from_value(json!({
        "id": id, "title": id, "domain": "d", "level": level, "hours": 2, "cost": "local",
        "brief": "b", "skills": skills, "criteria": ["c1", "c2"], "artifacts": ["a"], "free_option": "local"
    }))
    .unwrap()
}

/// cloud -> network -> vpc, cloud -> compute, {vpc, compute} -> scale
fn catalog() -> Catalog {
    let mut c = Catalog::default();
    c.domains.push(
        serde_json::from_value(json!({
            "id": "d", "name": "D", "summary": "s", "order": 1, "group": "g",
            "aws_categories": ["Networking"], "keywords": ["vpc", "route 53"]
        }))
        .unwrap(),
    );
    for s in [
        skill("cloud", "beginner", &[]),
        skill("network", "beginner", &["cloud"]),
        skill("vpc", "intermediate", &["network"]),
        skill("compute", "beginner", &["cloud"]),
        skill("scale", "advanced", &["vpc", "compute"]),
    ] {
        c.skills.insert(s.id.clone(), s);
    }
    c.add_resources([
        resource("r-cloud", &["cloud"], json!({})),
        resource("r-network", &["network"], json!({})),
        resource("r-vpc", &["vpc"], json!({"level": "intermediate"})),
        resource("r-compute", &["compute"], json!({})),
        resource(
            "r-scale-paid",
            &["scale"],
            json!({"level": "advanced", "access": "subscription"}),
        ),
    ]);
    for p in [
        project("p1", "beginner", &["cloud"]),
        project("p2", "intermediate", &["vpc"]),
        project("p3", "advanced", &["scale"]),
    ] {
        c.projects.insert(p.id.clone(), p);
    }
    c.goals = vec![
        serde_json::from_value(json!({"id": "g", "name": "G", "kind": "become", "summary": "s", "skills": ["scale"]}))
            .unwrap(),
        serde_json::from_value(json!({"id": "h", "name": "H", "kind": "build", "summary": "s", "skills": ["network"]}))
            .unwrap(),
    ];
    c
}

fn request() -> Request {
    Request {
        goals: vec!["g".into()],
        minutes_per_week: 120,
        ..Request::default()
    }
}

fn learned(p: &Plan) -> Vec<&str> {
    p.steps
        .iter()
        .filter(|s| s.kind == StepKind::Learn)
        .map(|s| s.item.as_str())
        .collect()
}

#[test]
fn beginner_gets_prerequisites_in_order() {
    let req = Request {
        access: AccessPreference::Any,
        ..request()
    };
    let p = plan(&catalog(), &req).unwrap();
    assert_eq!(
        learned(&p),
        ["r-cloud", "r-compute", "r-network", "r-vpc", "r-scale-paid"]
    );
    assert!(p.gaps.is_empty());
    let at = |id: &str| p.steps.iter().position(|s| s.item == id).unwrap();
    assert!(at("p1") > at("r-cloud") && at("p2") > at("r-vpc") && at("p3") > at("r-scale-paid"));
    assert!(p.steps.iter().all(|s| !s.reasons.is_empty()));
    assert!(p.steps[0].reasons[0].contains("you need it for"));
}

#[test]
fn experienced_engineer_skips_what_is_implied() {
    // Knowing "vpc" implies "network" and "cloud".
    let req = Request {
        known: vec!["vpc".into()],
        access: AccessPreference::Any,
        ..request()
    };
    let p = plan(&catalog(), &req).unwrap();
    assert_eq!(learned(&p), ["r-compute", "r-scale-paid"]);
    assert_eq!(p.mastered, ["cloud", "network", "vpc"]);
}

#[test]
fn everything_known_is_not_an_error() {
    let req = Request {
        known: vec!["scale".into()],
        ..request()
    };
    let p = plan(&catalog(), &req).unwrap();
    assert!(p.steps.is_empty());
    assert_eq!(p.total_weeks, 0);
    assert_eq!(p.warnings[0].code, "nothing-to-learn");
}

#[test]
fn free_only_reports_the_missing_outcome() {
    let p = plan(&catalog(), &request()).unwrap();
    assert!(!learned(&p).contains(&"r-scale-paid"));
    assert_eq!(p.gaps.len(), 1);
    assert_eq!(p.gaps[0].reason, GapReason::NoFreeResource);
    assert_eq!(p.gaps[0].excluded, ["r-scale-paid"]);
    assert!(p.gaps[0].message.contains("do scale"));
    // A project must not claim to rest on a skill the plan never taught.
    assert!(!p.steps.iter().any(|s| s.item == "p3"));
    assert!(p.warnings.iter().any(|w| w.code == "gaps"));
}

#[test]
fn unverified_access_is_never_treated_as_free() {
    let mut c = catalog();
    c.resources.get_mut("r-scale-paid").unwrap().access = Access::Unverified;
    let p = plan(&c, &request()).unwrap();
    assert_eq!(p.gaps[0].reason, GapReason::AccessUnverified);
}

#[test]
fn retired_resources_and_assessments_do_not_teach() {
    let mut c = catalog();
    c.resources.get_mut("r-vpc").unwrap().status = Status::Deprecated;
    c.add_resources([resource("quiz", &["vpc"], json!({"kind": "assessment"}))]);
    let p = plan(&c, &request()).unwrap();
    assert!(
        p.gaps
            .iter()
            .any(|g| g.skill == "vpc" && g.reason == GapReason::NoResource)
    );
}

#[test]
fn mixed_goals_share_prerequisites_once() {
    let req = Request {
        goals: vec!["g".into(), "h".into()],
        ..request()
    };
    let p = plan(&catalog(), &req).unwrap();
    let ids = learned(&p);
    let unique: BTreeSet<_> = ids.iter().collect();
    assert_eq!(ids.len(), unique.len());
}

#[test]
fn one_resource_can_cover_several_skills_but_not_out_of_order() {
    let mut c = catalog();
    c.add_resources([
        resource("combo", &["cloud", "network", "compute"], json!({"minutes": 90})),
        // Teaches the last skill too early to be credited for it.
        resource("overreach", &["cloud", "scale"], json!({})),
    ]);
    let p = plan(&c, &request()).unwrap();
    assert_eq!(learned(&p)[0], "combo");
    assert_eq!(p.steps[0].skills, ["cloud", "network", "compute"]);
    let taught_scale = p
        .steps
        .iter()
        .find(|s| s.kind == StepKind::Learn && s.skills.contains(&"scale".into()))
        .unwrap();
    assert_eq!(taught_scale.item, "overreach");
    let vpc = p.steps.iter().position(|s| s.item == "r-vpc").unwrap();
    assert!(p.steps.iter().position(|s| s.item == "overreach").unwrap() > vpc);
}

#[test]
fn cycles_are_reported_with_their_path() {
    let mut c = catalog();
    c.skills.get_mut("cloud").unwrap().requires = vec!["vpc".into()];
    let Err(PlanError::Cycle(path)) = plan(&c, &request()) else {
        panic!("expected a cycle")
    };
    assert_eq!(path.first(), path.last());
    assert_eq!(path.len(), 4);
    assert!(
        validate(&c, Date::parse("2026-01-02").unwrap())
            .iter()
            .any(|i| i.code == "cycle")
    );
}

#[test]
fn bad_requests_are_rejected() {
    let c = catalog();
    let err = |r: Request| plan(&c, &r).unwrap_err().code();
    assert_eq!(
        err(Request {
            minutes_per_week: 0,
            ..request()
        }),
        "no-study-time"
    );
    assert_eq!(
        err(Request {
            minutes_per_week: 5000,
            ..request()
        }),
        "too-much-study-time"
    );
    assert_eq!(
        err(Request {
            goals: vec![],
            ..request()
        }),
        "no-goal"
    );
    assert_eq!(
        err(Request {
            goals: vec!["zzz".into()],
            ..request()
        }),
        "unknown-goal"
    );
    assert_eq!(
        err(Request {
            skills: vec!["zzz".into()],
            ..request()
        }),
        "unknown-skill"
    );
    // A stale profile must keep working.
    assert!(
        plan(
            &c,
            &Request {
                known: vec!["zzz".into()],
                ..request()
            }
        )
        .is_ok()
    );
}

#[test]
fn weeks_respect_the_budget_and_deadline_is_flagged() {
    let req = Request {
        max_weeks: Some(1),
        ..request()
    };
    let p = plan(&catalog(), &req).unwrap();
    assert!(p.warnings.iter().any(|w| w.code == "over-deadline"));
    assert_eq!(p.total_weeks, p.total_minutes.div_ceil(120));
    for pair in p.steps.windows(2) {
        assert!(pair[0].start_week <= pair[1].start_week && pair[0].end_week <= pair[1].end_week);
    }
    assert_eq!(p.steps.last().unwrap().end_week, p.total_weeks);
}

#[test]
fn unknown_durations_are_declared() {
    let mut c = catalog();
    c.resources.get_mut("r-cloud").unwrap().minutes = None;
    let p = plan(&c, &request()).unwrap();
    assert!(!p.steps[0].minutes_published);
    assert_eq!(p.assumed_minutes, 90);
    assert!(p.steps[0].reasons.iter().any(|r| r.contains("not confirmed")));
}

#[test]
fn regeneration_keeps_completed_work_out() {
    let c = catalog();
    let first = plan(&c, &request()).unwrap();
    let req = Request {
        known: first.steps[0].skills.clone(),
        completed_resources: vec![first.steps[0].item.clone()],
        completed_projects: vec!["p1".into()],
        ..request()
    };
    let second = plan(&c, &req).unwrap();
    assert!(!second.steps.iter().any(|s| s.item == "r-cloud" || s.item == "p1"));
    // Ids of remaining steps are unchanged, so notes and ticks still match.
    let ids: BTreeSet<_> = first.steps.iter().map(|s| &s.id).collect();
    assert!(
        second
            .steps
            .iter()
            .filter(|s| s.kind == StepKind::Learn)
            .all(|s| ids.contains(&s.id))
    );
}

#[test]
fn plans_are_deterministic() {
    let a = plan(&catalog(), &request()).unwrap();
    let b = plan(&catalog(), &request()).unwrap();
    assert_eq!(a, b);
}

#[test]
fn validator_catches_bad_records() {
    let today = Date::parse("2026-01-02").unwrap();
    let codes = |c: &Catalog| -> Vec<&'static str> {
        validate(c, today)
            .iter()
            .filter(|i| i.severity == Severity::Error)
            .map(|i| i.code)
            .collect()
    };
    assert_eq!(codes(&catalog()), Vec::<&str>::new());
    let with = |f: &dyn Fn(&mut Resource)| {
        let mut c = catalog();
        f(c.resources.get_mut("r-vpc").unwrap());
        codes(&c)
    };
    assert_eq!(with(&|r| r.url = "javascript:alert(1)".into()), ["bad-url"]);
    assert_eq!(with(&|r| r.url = "https://example.com/".into()), ["unofficial-url"]);
    assert_eq!(
        with(&|r| r.url = "https://skillbuilder.aws/r-cloud".into()),
        ["duplicate-url"]
    );
    assert_eq!(with(&|r| r.title = "<b>x</b>".into()), ["bad-text"]);
    assert_eq!(with(&|r| r.evidence.clear()), ["no-evidence"]);
    assert_eq!(with(&|r| r.verified_on = Some("2027-01-01".into())), ["bad-date"]);
    assert_eq!(with(&|r| r.verified_on = None), ["unverified-active"]);
    assert_eq!(with(&|r| r.skills.push("ghost".into())), ["missing-prerequisite"]);
    assert_eq!(with(&|r| r.minutes = Some(0)), ["bad-duration"]);
    let mut c = catalog();
    c.skills.get_mut("vpc").unwrap().requires.push("ghost".into());
    assert_eq!(codes(&c), ["missing-prerequisite"]);
    let mut c = catalog();
    c.add_resources([resource("r-vpc", &["vpc"], json!({}))]);
    assert_eq!(codes(&c), ["duplicate-id"]);
}

#[test]
fn stale_records_are_flagged() {
    let issues = validate(&catalog(), Date::parse("2026-12-31").unwrap());
    assert!(issues.iter().any(|i| i.code == "stale"));
}

#[test]
fn classification_and_emerging_topics() {
    let c = catalog();
    let rec = |title: &str, category: &str| RawRecord {
        title: title.into(),
        category: category.into(),
        ..RawRecord::default()
    };
    assert_eq!(classify(&c, &rec("Amazon VPC basics", ""))[0].domain, "d");
    assert_eq!(classify(&c, &rec("Anything", "networking"))[0].domain, "d");
    // Whole words only.
    assert!(classify(&c, &rec("vpcx", "")).is_empty());
    let found = emerging(
        &c,
        &[
            rec("Holographic storage intro", ""),
            rec("Holographic compute lab", ""),
            rec("VPC lab", ""),
        ],
    );
    assert_eq!(found[0].topic, "holographic");
    assert_eq!(found[0].records.len(), 2);
}

#[test]
fn coverage_is_full_only_against_an_official_count() {
    let mut c = catalog();
    assert_eq!(coverage::coverage(&c)[0].indexing, coverage::Indexing::Partial);
    c.domains[0].census = Some(Census {
        count: 5,
        counted_on: "2026-01-01".into(),
        source: "https://skillbuilder.aws/".into(),
    });
    assert_eq!(coverage::coverage(&c)[0].indexing, coverage::Indexing::Full);
    c.resources.clear();
    assert_eq!(coverage::coverage(&c)[0].indexing, coverage::Indexing::Unverified);
}

#[test]
fn calendar_covers_every_minute_on_the_chosen_days() {
    let c = catalog();
    let p = plan(&c, &request()).unwrap();
    let s = Schedule {
        start: "2026-01-01".into(), // a Thursday
        weekdays: vec![0, 2],
        start_minute: 19 * 60,
        minutes_per_week: 120,
        stamp: "20260101T000000Z".into(),
    };
    let ics = calendar(&c, &p, &s).unwrap();
    assert!(ics.starts_with("BEGIN:VCALENDAR\r\n") && ics.ends_with("END:VCALENDAR\r\n"));
    assert!(ics.split("\r\n").all(|l| l.len() <= 75));
    assert!(ics.contains("DTSTART:20260105T190000\r\n"), "first Monday");
    assert_eq!(ics.matches("BEGIN:VEVENT").count() as u32, p.total_minutes.div_ceil(60));
    assert!(
        calendar(
            &c,
            &p,
            &Schedule {
                weekdays: vec![],
                ..s.clone()
            }
        )
        .is_err()
    );
    assert!(
        calendar(
            &c,
            &p,
            &Schedule {
                start: "2026-02-30".into(),
                ..s.clone()
            }
        )
        .is_err()
    );
    assert!(
        calendar(
            &c,
            &p,
            &Schedule {
                minutes_per_week: 1200,
                ..s
            }
        )
        .is_err(),
        "past midnight"
    );
}

#[test]
fn graph_drawing_escapes_and_links() {
    let mut c = catalog();
    c.skills.get_mut("vpc").unwrap().name = "<script>&\"".into();
    let all: BTreeSet<String> = c.skills.keys().cloned().collect();
    let svg = layout::svg(&c, &all, Some("d"), "/base", "Map");
    assert!(!svg.contains("<script>"));
    assert!(svg.contains("href=\"/base/skills/vpc/\""));
    assert_eq!(svg.matches("class=\"node").count(), 5);
    assert_eq!(svg.matches("edge req").count(), 5);
}

#[test]
fn closure_stops_at_known_skills() {
    let c = catalog();
    let known = BTreeSet::from(["vpc".to_string()]);
    let got = graph::closure(&c, ["scale".to_string()], &known);
    assert_eq!(got.into_iter().collect::<Vec<_>>(), ["cloud", "compute", "scale"]);
}

#[test]
fn moves_and_credentials_must_be_honest() {
    let codes = |goal: Value| {
        let mut c = catalog();
        c.goals.push(serde_json::from_value(goal).unwrap());
        validate(&c, Date::parse("2026-01-02").unwrap())
            .into_iter()
            .filter(|i| i.severity == Severity::Error && i.record.contains("new"))
            .map(|i| i.code)
            .collect::<Vec<_>>()
    };
    let goal = |kind: &str, more: Value| {
        let mut v = json!({"id": "new", "name": "N", "kind": kind, "summary": "s", "skills": ["cloud"]});
        for (k, x) in more.as_object().unwrap() {
            v[k] = x.clone();
        }
        v
    };
    // A move needs work in two fields, and only a move has them.
    assert!(codes(goal("move", json!({"from": "d", "into": "d", "projects": ["p1"]}))).contains(&"bad-move"));
    assert!(codes(goal("build", json!({"from": "d", "into": "d"}))).contains(&"bad-move"));
    assert!(codes(goal("build", json!({"projects": ["nope"]}))).contains(&"missing-project"));

    assert!(codes(goal("badge", json!({}))).contains(&"no-credential"));
    let exam = |weight: u32, skill: &str| {
        json!({"credential": {
            "award": "certification", "url": "https://aws.amazon.com/x", "checked_on": "2026-01-01", "note": "n",
            "part": [{"name": "One", "weight": weight, "skills": [skill]}]
        }})
    };
    assert_eq!(codes(goal("certify", exam(100, "cloud"))), Vec::<&str>::new());
    assert_eq!(codes(goal("certify", exam(90, "cloud"))), ["bad-credential"], "weights");
    assert_eq!(
        codes(goal("certify", exam(100, "scale"))),
        ["bad-credential"],
        "claims an untaught skill"
    );
    // A badge path has to reach something that awards the badge.
    let badge = json!({"finish": ["r-cloud"], "credential": {
        "award": "badge", "url": "https://aws.amazon.com/x", "checked_on": "2026-01-01", "note": "n"
    }});
    assert_eq!(codes(goal("badge", badge)), ["bad-credential"]);
}
