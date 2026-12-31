//! Learner scenarios run against the real catalog in `data/`.

use pathway_core::engine::*;
use pathway_core::model::{Access, Catalog, Status};
use std::collections::BTreeSet;
use std::path::Path;

fn catalog() -> Catalog {
    store::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data")).unwrap()
}

fn ids(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| (*s).into()).collect()
}

/// What must hold for every plan, whoever it is for.
fn check(c: &Catalog, req: &Request, p: &Plan) {
    let mut done: BTreeSet<&str> = p.mastered.iter().map(String::as_str).collect();
    let gaps: BTreeSet<&str> = p.gaps.iter().map(|g| g.skill.as_str()).collect();
    let mut week = 1;
    for s in &p.steps {
        assert!(!s.reasons.is_empty(), "{} has no reason", s.id);
        assert!(s.start_week >= week, "{} goes back in time", s.id);
        week = s.start_week;
        if let Some(r) = c.resources.get(&s.item) {
            assert_eq!(r.status, Status::Active, "{} is not usable", r.id);
            if req.access == AccessPreference::FreeOnly {
                assert_eq!(r.access, Access::Free, "{} is not confirmed free", r.id);
            }
            for skill in &s.skills {
                for need in &c.skills[skill].requires {
                    assert!(
                        done.contains(need.as_str())
                            || gaps.contains(need.as_str())
                            || s.skills.contains(need)
                            || !p.skills.contains(need),
                        "{}: {skill} comes before {need}",
                        s.id
                    );
                }
            }
            done.extend(s.skills.iter().map(String::as_str));
        }
    }
    for skill in &p.skills {
        assert!(
            done.contains(skill.as_str()) || gaps.contains(skill.as_str()),
            "{skill} was dropped silently"
        );
    }
}

fn run(c: &Catalog, req: &Request) -> Plan {
    let p = plan(c, req).unwrap();
    check(c, req, &p);
    assert_eq!(p, plan(c, req).unwrap(), "same input, same plan");
    p
}

fn request(goals: &[&str]) -> Request {
    Request {
        goals: ids(goals),
        minutes_per_week: 300,
        ..Request::default()
    }
}

#[test]
fn every_goal_has_a_complete_free_path() {
    let c = catalog();
    for g in &c.goals {
        let p = run(&c, &request(&[&g.id]));
        assert!(!p.steps.is_empty(), "{}", g.id);
        assert!(p.gaps.is_empty(), "{}: {:?}", g.id, p.gaps);
    }
}

#[test]
fn beginner_starts_with_the_basics() {
    let c = catalog();
    let p = run(&c, &request(&["start-from-zero"]));
    assert!(p.steps[0].skills.contains(&"cloud-concepts".to_string()));
    assert!(
        p.steps.iter().any(|s| c.projects.contains_key(&s.item)),
        "a project proves it"
    );
}

#[test]
fn experienced_learner_skips_what_they_know() {
    let c = catalog();
    let all = run(&c, &request(&["solutions-architect"]));
    let known = ids(&[
        "cloud-concepts",
        "aws-core-services",
        "iam-basics",
        "vpc-basics",
        "ec2-basics",
        "s3-basics",
    ]);
    let p = run(
        &c,
        &Request {
            known: known.clone(),
            ..request(&["solutions-architect"])
        },
    );
    assert!(p.total_minutes < all.total_minutes);
    assert!(p.skills.iter().all(|s| !known.contains(s)));
}

#[test]
fn mixed_goals_share_steps() {
    let c = catalog();
    let total = |goals: &[&str]| run(&c, &request(goals)).total_minutes;
    let both = total(&["cloud-engineer", "ml-engineer"]);
    assert!(
        both < total(&["cloud-engineer"]) + total(&["ml-engineer"]),
        "nothing is repeated"
    );
}

#[test]
fn a_missing_free_option_is_reported_not_invented() {
    let mut c = catalog();
    for r in c.resources.values_mut().filter(|r| r.skills.iter().any(|s| s == "rag")) {
        r.access = Access::Subscription;
    }
    let req = Request {
        skills: ids(&["rag"]),
        ..request(&[])
    };
    let p = run(&c, &req);
    let gap = p.gaps.iter().find(|g| g.skill == "rag").expect("reported");
    assert!(!gap.excluded.is_empty(), "names the paid options it left out");
}

#[test]
fn finishing_a_step_never_brings_it_back() {
    let c = catalog();
    let first = run(&c, &request(&["developer"]));
    let step = first.steps.iter().find(|s| c.resources.contains_key(&s.item)).unwrap();
    let done = Request {
        known: step.skills.clone(),
        completed_resources: vec![step.item.clone()],
        ..request(&["developer"])
    };
    let p = run(&c, &done);
    assert!(p.steps.iter().all(|s| s.item != step.item));
    assert!(p.total_minutes < first.total_minutes);
}
