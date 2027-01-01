//! Learner scenarios run against the real catalog in `data/`.

use pathway_core::engine::*;
use pathway_core::model::{Access, Catalog, GoalKind, Kind, Level, Project, Status};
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
            // The plan may only promise material at the right level if it lists some.
            if s.reasons
                .iter()
                .any(|x| x.contains("alternatives include material at this step's level"))
            {
                let fits = |id: &String| {
                    let level = c.resources[id].level;
                    level != r.level && s.skills.iter().any(|k| c.skills[k].level == level)
                };
                assert!(s.alternatives.iter().any(fits), "{} lists nothing at its level", s.id);
            }
            if let Some(note) = &r.status_note {
                assert!(s.reasons.contains(note), "{} hides its note", s.id);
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

#[test]
fn every_move_includes_work_in_both_fields() {
    let c = catalog();
    let moves: Vec<_> = c.goals.iter().filter(|g| g.kind == GoalKind::Move).collect();
    assert!(moves.len() >= 24);
    for g in moves {
        let from = g.from.as_deref().unwrap();
        let known = c.domain_targets(from, Level::Intermediate);
        let fresh = run(&c, &request(&[&g.id]));
        let p = run(
            &c,
            &Request {
                known: known.clone(),
                ..request(&[&g.id])
            },
        );
        for id in &g.projects {
            assert!(p.steps.iter().any(|s| s.item == *id), "{}: {id} is missing", g.id);
            assert!(c.mixes_fields(&c.projects[id].skills), "{id} is in one field");
        }
        assert!(
            p.total_minutes < fresh.total_minutes,
            "{}: experience saves nothing",
            g.id
        );
    }
}

#[test]
fn a_known_field_brings_a_mixed_project_without_a_ready_made_move() {
    let c = catalog();
    for g in c.goals.iter().filter(|g| g.kind == GoalKind::Move) {
        let (from, into) = (g.from.as_deref().unwrap(), g.into.as_deref().unwrap());
        // The project may use an advanced skill of the field they come from.
        let mut known = c.domain_targets(from, Level::Intermediate);
        let used = g.projects.iter().flat_map(|x| &c.projects[x].skills);
        known.extend(used.filter(|s| c.overlap(from, &c.skills[*s].domain)).cloned());
        let p = run(
            &c,
            &Request {
                known,
                skills: c.domain_targets(into, Level::Advanced),
                ..request(&[])
            },
        );
        let mixed = p.steps.iter().filter_map(|s| c.projects.get(&s.item)).any(|x| {
            let fields = c.domains_of_skills(&x.skills);
            let uses = |id: &str| fields.iter().any(|f| c.overlap(id, f));
            uses(from) && uses(into)
        });
        assert!(mixed, "{from} into {into} has no project that joins them");
    }
}

#[test]
fn a_learner_who_knows_everything_still_gets_the_award_step() {
    let c = catalog();
    let g = c.goals.iter().find(|g| g.kind == GoalKind::Microcredential).unwrap();
    let req = Request {
        known: c.skills.keys().cloned().collect(),
        ..request(&[&g.id])
    };
    let p = run(&c, &req);
    let award = p.steps.iter().find(|s| s.item == g.finish[0]).expect("award step");
    // The browser loads only these files, so the award must be in one of them.
    let shards = c.shards_for(&relevant_skills(&c, &req).unwrap());
    let r = &c.resources[&award.item];
    assert!(c.domains_of(r).iter().any(|d| shards.contains(*d)));
}

#[test]
fn award_resources_live_in_a_domain_their_goal_loads() {
    let c = catalog();
    for g in &c.goals {
        let shards = c.shards_for(&relevant_skills(&c, &request(&[&g.id])).unwrap());
        for f in &g.finish {
            let found = c.domains_of(&c.resources[f]).iter().any(|d| shards.contains(*d));
            assert!(found, "{}: the browser never loads {f}", g.id);
        }
    }
}

#[test]
fn a_field_expert_new_to_aws_keeps_the_basics() {
    let c = catalog();
    let base = Request {
        known: ids(&["ml-concepts", "responsible-ai"]),
        skills: ids(&["model-training"]),
        ..request(&[])
    };
    assert!(!run(&c, &base).skills.contains(&"cloud-concepts".into()));
    let new = Request {
        lacking: ids(&["cloud-concepts", "ml-concepts"]),
        ..base
    };
    let p = run(&c, &new);
    assert!(p.skills.contains(&"cloud-concepts".into()));
    assert!(!p.skills.contains(&"ml-concepts".into()), "stated knowledge wins");
}

#[test]
fn a_required_project_stays_when_everything_is_known() {
    let c = catalog();
    let g = c.goals.iter().find(|g| g.kind == GoalKind::Move).unwrap();
    let all = run(&c, &request(&[&g.id])).skills;
    let p = run(
        &c,
        &Request {
            known: all,
            ..request(&[&g.id])
        },
    );
    assert!(p.skills.is_empty());
    assert!(p.steps.iter().any(|s| s.item == g.projects[0]));
}

#[test]
fn a_badge_or_microcredential_path_ends_with_the_award() {
    let c = catalog();
    for g in c
        .goals
        .iter()
        .filter(|g| matches!(g.kind, GoalKind::Microcredential | GoalKind::Badge))
    {
        let award = g.credential.as_ref().unwrap().award;
        let p = run(&c, &request(&[&g.id]));
        assert!(
            p.steps
                .iter()
                .filter_map(|s| c.resources.get(&s.item))
                .any(|r| r.awards == Some(award)),
            "{} never reaches its award",
            g.id
        );
    }
}

#[test]
fn knowing_one_field_shortens_the_study_for_another() {
    let c = catalog();
    let study = |p: &Plan| {
        let learn = p.steps.iter().filter(|s| s.kind == StepKind::Learn);
        learn.map(|s| s.minutes).sum::<u32>()
    };
    for into in &c.domains {
        let fresh = Request {
            skills: c.domain_targets(&into.id, Level::Advanced),
            ..request(&[])
        };
        let all = study(&run(&c, &fresh));
        for from in c.domains.iter().filter(|d| d.id != into.id) {
            let p = run(
                &c,
                &Request {
                    known: c.domain_targets(&from.id, Level::Advanced),
                    ..fresh.clone()
                },
            );
            assert!(p.gaps.is_empty(), "{} into {}", from.id, into.id);
            assert!(study(&p) <= all, "{} into {}", from.id, into.id);
            let joins = |x: &&Project| {
                let f = c.domains_of_skills(&x.skills);
                f.contains(&from.id.as_str()) && f.contains(&into.id.as_str())
            };
            let n = p
                .steps
                .iter()
                .filter_map(|s| c.projects.get(&s.item))
                .filter(joins)
                .count();
            assert!(n <= 1, "{} into {}: {n} mixed projects", from.id, into.id);
        }
    }
}

#[test]
fn a_broad_field_means_all_of_its_parts() {
    let c = catalog();
    // Saved answers and links used these ids when each was a single field.
    for id in [
        "data-analytics",
        "machine-learning",
        "generative-ai",
        "operations",
        "migration",
        "security",
        "space-geospatial",
        "enterprise-workloads",
        "health-life-sciences",
    ] {
        assert!(c.domain(id).is_none() && c.field_name(id).is_some(), "{id}");
        let mut parts: Vec<String> = c
            .members(id)
            .flat_map(|d| c.domain_targets(&d.id, Level::Advanced))
            .collect();
        parts.sort();
        assert!(c.members(id).count() > 1, "{id}");
        assert_eq!(parts, c.domain_targets(id, Level::Advanced), "{id}");
    }
    assert!(c.overlap("security", "identity-access") && c.overlap("identity-access", "security"));
    assert!(!c.overlap("identity-access", "threat-response"));
    // Two parts of one broad field are not a mixed project.
    assert!(!c.mixes_fields(&ids(&["iam-policies", "data-protection"])));
    assert!(c.mixes_fields(&ids(&["iam-policies", "rag"])));
}

/// A course about one product may fill a step only when nothing broader at the
/// step's own level, and free, teaches the skill.
#[test]
fn a_narrow_course_never_replaces_a_broad_one() {
    let c = catalog();
    for d in &c.domains {
        let p = run(
            &c,
            &Request {
                skills: c.domain_targets(&d.id, Level::Advanced),
                minutes_per_week: 300,
                ..Request::default()
            },
        );
        for s in p.steps.iter().filter(|s| s.kind == StepKind::Learn) {
            let Some(r) = c.resources.get(&s.item).filter(|r| r.narrow) else {
                continue;
            };
            for skill in &s.skills {
                let level = c.skills[skill].level;
                let broad = c.resources.values().find(|b| {
                    !b.narrow
                        && b.status == Status::Active
                        && b.access == Access::Free
                        && b.kind != Kind::Assessment
                        && b.level == level
                        && b.skills.first() == Some(skill)
                });
                assert!(
                    broad.is_none(),
                    "{}: {} teaches {skill} although {} is broader",
                    d.id,
                    r.id,
                    broad.unwrap().id
                );
            }
        }
    }
}
