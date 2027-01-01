//! Turns a goal, existing skills and constraints into an ordered plan.
//!
//! The steps are: collect target skills, take the prerequisite closure, drop
//! what is mastered, order the rest, choose resources greedily by score,
//! insert checks and projects, then fit everything into the weekly budget.
//! Each choice records its reasons so the interface can show them verbatim.

use crate::graph;
use crate::model::{Access, Catalog, CostClass, Kind, Level, Resource, Skill, Status};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// Above this, a "week" of study is not a plan.
pub const MAX_WEEKLY_MINUTES: u32 = 80 * 60;
const CHECK_MINUTES: u32 = 20;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "kebab-case")]
pub enum AccessPreference {
    #[default]
    FreeOnly,
    Any,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "kebab-case")]
pub enum Purpose {
    #[default]
    Projects,
    Employment,
    Certification,
    Research,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct Request {
    pub goals: Vec<String>,
    /// Extra target skills beyond the goals.
    pub skills: Vec<String>,
    pub known: Vec<String>,
    /// Skills not to assume from `known`. Someone can know machine learning
    /// well and still need the AWS basics that its AWS courses build on.
    #[serde(default)]
    pub lacking: Vec<String>,
    /// Not offered again. The skills they taught belong in `known`: finishing
    /// a course and having the skill are separate claims.
    pub completed_resources: Vec<String>,
    pub completed_projects: Vec<String>,
    /// Resources the learner asked not to be offered.
    pub avoid: Vec<String>,
    pub minutes_per_week: u32,
    pub access: AccessPreference,
    pub purpose: Purpose,
    pub max_weeks: Option<u32>,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum StepKind {
    Learn,
    Check,
    Project,
    Gap,
    Finish,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Step {
    /// Stable across regenerations, so progress survives them.
    pub id: String,
    pub kind: StepKind,
    /// Resource, project or skill id.
    pub item: String,
    pub title: String,
    pub skills: Vec<String>,
    pub minutes: u32,
    /// False when `minutes` is a planning allowance, not a published duration.
    pub minutes_published: bool,
    pub start_week: u32,
    pub end_week: u32,
    pub reasons: Vec<String>,
    pub alternatives: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum GapReason {
    /// Something teaches it, but not free of charge.
    NoFreeResource,
    /// Something may be free, but that has not been confirmed.
    AccessUnverified,
    /// The catalog has nothing usable.
    NoResource,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Gap {
    pub skill: String,
    pub reason: GapReason,
    pub message: String,
    /// Resources that were excluded by the learner's constraints.
    pub excluded: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Warning {
    pub code: String,
    pub message: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Plan {
    pub steps: Vec<Step>,
    /// Skills to learn, in order.
    pub skills: Vec<String>,
    /// Skills in the closure that were skipped as already mastered.
    pub mastered: Vec<String>,
    pub gaps: Vec<Gap>,
    pub warnings: Vec<Warning>,
    pub total_minutes: u32,
    /// Portion of `total_minutes` based on allowances, not published figures.
    pub assumed_minutes: u32,
    pub total_weeks: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlanError {
    NoGoal,
    UnknownGoal(String),
    UnknownSkill(String),
    NoStudyTime,
    TooMuchStudyTime,
    Cycle(Vec<String>),
}

impl PlanError {
    pub fn code(&self) -> &'static str {
        match self {
            PlanError::NoGoal => "no-goal",
            PlanError::UnknownGoal(_) => "unknown-goal",
            PlanError::UnknownSkill(_) => "unknown-skill",
            PlanError::NoStudyTime => "no-study-time",
            PlanError::TooMuchStudyTime => "too-much-study-time",
            PlanError::Cycle(_) => "cycle",
        }
    }
}

impl fmt::Display for PlanError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PlanError::NoGoal => write!(f, "Choose at least one goal or skill."),
            PlanError::UnknownGoal(id) => write!(f, "The catalog has no goal \"{id}\"."),
            PlanError::UnknownSkill(id) => write!(f, "The catalog has no skill \"{id}\"."),
            PlanError::NoStudyTime => write!(f, "Set at least some study time each week."),
            PlanError::TooMuchStudyTime => write!(f, "Weekly study time cannot exceed 80 hours."),
            PlanError::Cycle(path) => write!(f, "The catalog has a circular prerequisite: {}.", path.join(" → ")),
        }
    }
}

impl std::error::Error for PlanError {}

/// Skills a plan for `req` could need, before resources are considered.
/// Lets a caller load only the resource shards that matter.
pub fn needed_skills(catalog: &Catalog, req: &Request) -> Result<BTreeSet<String>, PlanError> {
    let known = known_skills(catalog, req);
    let everything = graph::closure(catalog, targets(catalog, req)?, &BTreeSet::new());
    Ok(everything.difference(&known).cloned().collect())
}

/// What the learner can do, including what it builds on, except the skills
/// they say they lack.
fn known_skills(catalog: &Catalog, req: &Request) -> BTreeSet<String> {
    let mut known = graph::expand_known(catalog, req.known.iter().cloned());
    known.retain(|s| req.known.contains(s) || !req.lacking.contains(s));
    known
}

/// Skills whose domains hold every resource a plan can mention: a learner who
/// already knows everything still needs the step that earns the award.
pub fn relevant_skills(catalog: &Catalog, req: &Request) -> Result<BTreeSet<String>, PlanError> {
    let mut out = needed_skills(catalog, req)?;
    let goals = || req.goals.iter().filter_map(|g| catalog.goal(g));
    if goals().any(|g| !g.finish.is_empty()) {
        out.extend(targets(catalog, req)?);
    }
    Ok(out)
}

fn targets(catalog: &Catalog, req: &Request) -> Result<BTreeSet<String>, PlanError> {
    let mut out = BTreeSet::new();
    for id in &req.goals {
        let goal = catalog.goal(id).ok_or_else(|| PlanError::UnknownGoal(id.clone()))?;
        out.extend(goal.skills.iter().cloned());
        // A required project is only useful with the skills it uses.
        for p in goal.projects.iter().filter_map(|p| catalog.projects.get(p)) {
            out.extend(p.skills.iter().cloned());
        }
    }
    out.extend(req.skills.iter().cloned());
    if out.is_empty() {
        return Err(PlanError::NoGoal);
    }
    match out.iter().find(|s| !catalog.skills.contains_key(*s)) {
        Some(bad) => Err(PlanError::UnknownSkill(bad.clone())),
        None => Ok(out),
    }
}

pub fn plan(catalog: &Catalog, req: &Request) -> Result<Plan, PlanError> {
    if req.minutes_per_week == 0 {
        return Err(PlanError::NoStudyTime);
    }
    if req.minutes_per_week > MAX_WEEKLY_MINUTES {
        return Err(PlanError::TooMuchStudyTime);
    }
    let targets = targets(catalog, req)?;
    if let Some(cycle) = graph::find_cycle(catalog) {
        return Err(PlanError::Cycle(cycle));
    }
    // Unknown ids in `known` are ignored on purpose: a saved profile must keep
    // working after a skill is renamed or removed from the catalog.
    let known = known_skills(catalog, req);
    let everything = graph::closure(catalog, targets.iter().cloned(), &BTreeSet::new());
    let needed: BTreeSet<String> = everything.difference(&known).cloned().collect();
    let order = graph::order(catalog, &needed).map_err(PlanError::Cycle)?;

    let builder = |needed, covered| Builder {
        catalog,
        req,
        targets: &targets,
        needed,
        covered,
        steps: Vec::new(),
        gaps: Vec::new(),
    };
    let mut b = builder(&needed, known.clone());
    b.choose_resources(&order, &BTreeMap::new());
    if needed.len() < everything.len() {
        // Choosing one resource at a time can make a learner who knows more
        // study longer. So also try what a newcomer would get, without the
        // parts already known, and keep whichever is shorter.
        let all = graph::order(catalog, &everything).map_err(PlanError::Cycle)?;
        let mut newcomer = builder(&everything, BTreeSet::new());
        newcomer.choose_resources(&all, &BTreeMap::new());
        let choices: BTreeMap<String, String> = newcomer
            .steps
            .iter()
            .flat_map(|s| s.skills.iter().map(|k| (k.clone(), s.item.clone())))
            .collect();
        // Same order as the newcomer's steps, or a resource could be needed
        // before everything it teaches is ready.
        let place = |id: &String| {
            let taught = |s: &Step| s.skills.contains(id);
            let first = newcomer.steps.iter().find(|s| taught(s)).map_or(id, |s| &s.skills[0]);
            all.iter().position(|x| x == first)
        };
        let mut sequence = order.clone();
        sequence.sort_by_key(|id| place(id));
        let mut other = builder(&needed, known.clone());
        other.choose_resources(&sequence, &choices);
        let cost = |b: &Builder| (b.gaps.len(), b.steps.iter().map(|s| s.minutes).sum::<u32>());
        if cost(&other) < cost(&b) {
            b = other;
        }
    }
    b.insert_projects(&known);
    b.insert_checks();
    b.finish_resources();

    let (steps, gaps) = (b.steps, b.gaps);
    let mut plan = Plan {
        steps,
        skills: order,
        mastered: everything.intersection(&known).cloned().collect(),
        gaps,
        ..Plan::default()
    };
    schedule(&mut plan, req);
    add_warnings(catalog, req, &mut plan);
    Ok(plan)
}

struct Builder<'a> {
    catalog: &'a Catalog,
    req: &'a Request,
    targets: &'a BTreeSet<String>,
    needed: &'a BTreeSet<String>,
    /// Mastered, taught by an earlier step, or reported as a gap.
    covered: BTreeSet<String>,
    steps: Vec<Step>,
    gaps: Vec<Gap>,
}

struct Candidate<'a> {
    resource: &'a Resource,
    gain: Vec<String>,
    score: i64,
}

impl<'a> Builder<'a> {
    /// `choices` names the resource to use for a skill, when it can teach it.
    fn choose_resources(&mut self, order: &[String], choices: &BTreeMap<String, String>) {
        for id in order {
            if self.covered.contains(id) {
                continue;
            }
            let skill = &self.catalog.skills[id];
            let mut candidates = self.candidates(skill);
            candidates.sort_by(|a, b| (b.score, &a.resource.id).cmp(&(a.score, &b.resource.id)));
            if let Some(i) = candidates.iter().position(|c| choices.get(id) == Some(&c.resource.id)) {
                candidates[..=i].rotate_right(1);
            }
            let mut candidates = candidates.into_iter();
            let Some(best) = candidates.next() else {
                self.report_gap(skill);
                continue;
            };
            let rest: Vec<&Resource> = candidates.map(|c| c.resource).collect();
            let mut alternatives: Vec<String> = rest.iter().take(3).map(|r| r.id.clone()).collect();
            // When the best fit sits at another level, always offer one at this level.
            let at_level = rest.iter().position(|r| r.level == skill.level);
            if let Some(i) = at_level.filter(|i| *i >= 3 && best.resource.level != skill.level) {
                alternatives[2] = rest[i].id.clone();
            }
            let reasons = self.reasons(skill, &best, at_level.is_some());
            self.covered.extend(best.gain.iter().cloned());
            self.steps.push(Step {
                id: format!("learn:{}", best.resource.id),
                kind: StepKind::Learn,
                item: best.resource.id.clone(),
                title: best.resource.title.clone(),
                skills: best.gain,
                minutes: best.resource.planning_minutes(),
                minutes_published: best.resource.minutes.is_some(),
                start_week: 0,
                end_week: 0,
                reasons,
                alternatives,
            });
        }
    }

    fn accessible(&self, r: &Resource) -> bool {
        match self.req.access {
            AccessPreference::Any => true,
            // Only confirmed free access counts as free.
            AccessPreference::FreeOnly => r.access == Access::Free,
        }
    }

    /// Resources that can teach a skill at all, ignoring cost.
    fn teachable(&self, skill: &'a Skill) -> impl Iterator<Item = &'a Resource> {
        self.catalog.resources_for(&skill.id).filter(|r| {
            r.status == Status::Active
                && r.kind != Kind::Assessment
                && !self.req.avoid.contains(&r.id)
                && !self.req.completed_resources.contains(&r.id)
        })
    }

    fn candidates(&self, skill: &'a Skill) -> Vec<Candidate<'a>> {
        self.teachable(skill)
            .filter(|r| self.accessible(r))
            .map(|resource| {
                let gain = self.gain(resource);
                let score = self.score(resource, skill, &gain);
                Candidate { resource, gain, score }
            })
            .collect()
    }

    /// Needed skills this resource can teach now: each one's prerequisites are
    /// covered already or taught by the same resource.
    fn gain(&self, r: &Resource) -> Vec<String> {
        let mut gain: Vec<String> = Vec::new();
        loop {
            let before = gain.len();
            for id in &r.skills {
                if gain.contains(id) || self.covered.contains(id) || !self.needed.contains(id) {
                    continue;
                }
                let ready = self.catalog.skills[id]
                    .requires
                    .iter()
                    .all(|p| self.covered.contains(p) || gain.contains(p));
                if ready {
                    gain.push(id.clone());
                }
            }
            if gain.len() == before {
                return gain;
            }
        }
    }

    fn unmet<'r>(&self, r: &'r Resource) -> Vec<&'r String> {
        r.prerequisites.iter().filter(|p| !self.covered.contains(*p)).collect()
    }

    fn score(&self, r: &Resource, skill: &Skill, gain: &[String]) -> i64 {
        let gained = gain.len().max(1) as i64;
        let mut s = 25 * gained + 20 * gained / r.skills.len().max(1) as i64;
        if r.skills.first() == Some(&skill.id) {
            s += 15;
        }
        s += match r.access {
            Access::Free => 25,
            Access::Mixed => 10,
            Access::Subscription => 0,
            Access::Unverified => -15,
        };
        s += match (r.level as i64 - skill.level as i64).abs() {
            0 => 20,
            1 => 5,
            _ => -20,
        };
        // Long courses must earn their time through the skills they cover.
        s -= (i64::from(r.planning_minutes()) / gained / 30).min(24);
        s += if r.verified_on.is_some() { 10 } else { 0 };
        s += match r.kind {
            Kind::Course => 14,
            Kind::Workshop => 6,
            Kind::Lab => 4,
            Kind::LearningPlan | Kind::Game => 2,
            Kind::Documentation => 0,
            Kind::Assessment => -100,
        };
        s += match (self.req.purpose, r.kind) {
            (Purpose::Projects | Purpose::Employment, Kind::Lab | Kind::Workshop) => 8,
            (Purpose::Research, Kind::Documentation) => 12,
            (Purpose::Certification, Kind::Course | Kind::LearningPlan) => 6,
            _ => 0,
        };
        // One product or case should not stand in for a whole skill when
        // something broader fits.
        if r.narrow {
            s -= 45;
        }
        // A plan that earns a badge should be the way its skills are learned.
        if self.finishes_goal(&r.id) {
            s += 200;
        }
        s - 25 * self.unmet(r).len() as i64
    }

    fn finishes_goal(&self, resource: &str) -> bool {
        self.req
            .goals
            .iter()
            .filter_map(|g| self.catalog.goal(g))
            .any(|g| g.kind.is_credential() && g.finish.iter().any(|f| f == resource))
    }

    fn name(&self, skill: &str) -> &'a str {
        self.catalog
            .skills
            .get(skill)
            .map_or("a skill outside the catalog", |s| s.name.as_str())
    }

    fn list(&self, ids: impl IntoIterator<Item = &'a String>) -> String {
        let names: Vec<&str> = ids.into_iter().map(|i| self.name(i)).collect();
        join(&names)
    }

    fn reasons(&self, skill: &Skill, c: &Candidate, at_level: bool) -> Vec<String> {
        let r = c.resource;
        let mut out = Vec::new();
        // Why now: what this unlocks, or that it is itself the goal.
        let gained: BTreeSet<&String> = c.gain.iter().collect();
        let unlocks: Vec<&str> = self
            .needed
            .iter()
            .filter(|n| !gained.contains(n))
            .filter_map(|n| self.catalog.skills.get(n))
            .filter(|n| n.requires.iter().any(|p| gained.contains(p)))
            .map(|n| n.name.as_str())
            .collect();
        let is_target = c.gain.iter().any(|g| self.targets.contains(g));
        if !unlocks.is_empty() {
            let shown = &unlocks[..unlocks.len().min(3)];
            let more = unlocks.len() - shown.len();
            out.push(if more > 0 {
                format!("Do this first: you need it for {} and {more} more.", shown.join(", "))
            } else {
                format!("Do this first: you need it for {}.", join(shown))
            });
        } else if is_target {
            out.push(format!("{} is one of the skills your goal calls for.", skill.name));
        }
        if c.gain.len() > 1 {
            let names: Vec<&str> = c.gain.iter().map(|g| self.name(g)).collect();
            out.push(format!(
                "Covers {} needed skills at once: {}.",
                c.gain.len(),
                join(&names)
            ));
        }
        if let Some(award) = r.awards {
            out.push(format!("Completing it earns an AWS {}.", award.label().to_lowercase()));
        }
        out.push(match r.access {
            Access::Free => "Free to take.".into(),
            Access::Mixed => "Partly free; some of it needs a subscription.".into(),
            Access::Subscription => "Needs a paid AWS Skill Builder subscription.".into(),
            Access::Unverified => "We have not confirmed whether this is free.".into(),
        });
        if let Some(note) = &r.status_note {
            out.push(note.clone());
        }
        if r.level != skill.level {
            out.push(format!(
                "Published at {} level, while this step is {}. {}",
                r.level.label().to_lowercase(),
                skill.level.label().to_lowercase(),
                if at_level {
                    "The alternatives include material at this step's level."
                } else {
                    "Nothing at this step's level fits your settings."
                }
            ));
        }
        if r.narrow {
            out.push("Covers one product or case within this skill.".into());
        }
        if r.own_account {
            out.push("Uses your own AWS account, so cloud charges are possible.".into());
        }
        if r.minutes.is_none() {
            out.push(format!(
                "AWS's duration is not confirmed; the plan allows {}.",
                hours(r.planning_minutes())
            ));
        }
        let unmet = self.unmet(r);
        if !unmet.is_empty() {
            let names: Vec<&str> = unmet.iter().map(|u| self.name(u)).collect();
            out.push(format!(
                "It also assumes some {}, which is not in this plan.",
                join(&names)
            ));
        }
        out
    }

    fn report_gap(&mut self, skill: &'a Skill) {
        let excluded: Vec<&Resource> = self.teachable(skill).filter(|r| !self.accessible(r)).collect();
        let reason = if excluded.is_empty() {
            GapReason::NoResource
        } else if excluded.iter().any(|r| r.access == Access::Unverified) {
            GapReason::AccessUnverified
        } else {
            GapReason::NoFreeResource
        };
        let message = match reason {
            GapReason::NoFreeResource => format!(
                "No confirmed free resource teaches {}. Without it you will not have learned to {}.",
                skill.name, skill.check
            ),
            GapReason::AccessUnverified => format!(
                "Something teaches {}, but we have not confirmed that it is free. Check its page before relying on it.",
                skill.name
            ),
            GapReason::NoResource => format!(
                "The catalog has no usable resource for {} yet. You would still need to learn to {}.",
                skill.name, skill.check
            ),
        };
        let excluded: Vec<String> = excluded.iter().map(|r| r.id.clone()).collect();
        self.gaps.push(Gap {
            skill: skill.id.clone(),
            reason,
            message: message.clone(),
            excluded: excluded.clone(),
        });
        self.steps.push(Step {
            id: format!("gap:{}", skill.id),
            kind: StepKind::Gap,
            item: skill.id.clone(),
            title: skill.name.clone(),
            skills: vec![skill.id.clone()],
            minutes: 0,
            minutes_published: false,
            start_week: 0,
            end_week: 0,
            reasons: vec![message],
            alternatives: excluded,
        });
        // Later skills stay in the plan; the gap is shown before them.
        self.covered.insert(skill.id.clone());
    }

    /// Add projects that practise what the plan teaches, each placed right
    /// after the last step it depends on.
    fn insert_projects(&mut self, known: &BTreeSet<String>) {
        let taught: BTreeMap<&str, usize> = self
            .steps
            .iter()
            .enumerate()
            .filter(|(_, s)| s.kind == StepKind::Learn)
            .flat_map(|(i, s)| s.skills.iter().map(move |k| (k.as_str(), i)))
            .collect();
        struct Fit<'c> {
            project: &'c crate::model::Project,
            /// Position to insert at.
            at: usize,
            required: bool,
            mixes: bool,
            on_target: usize,
        }
        let required: BTreeSet<&String> = self
            .req
            .goals
            .iter()
            .filter_map(|g| self.catalog.goal(g))
            .flat_map(|g| &g.projects)
            .collect();
        let has_required = !required.is_empty();
        // Fields the learner comes from. Basics that every field shares do not
        // count, nor do skills they have only because another one builds on them.
        let implied: BTreeSet<&String> = known.iter().flat_map(|k| &self.catalog.skills[k].requires).collect();
        let brings: BTreeSet<&str> = known
            .iter()
            .filter(|k| !self.needed.contains(*k) && !implied.contains(k))
            .filter(|k| self.catalog.skills[*k].level > Level::Beginner)
            .map(|k| self.catalog.skills[k].domain.as_str())
            .collect();
        let mut fits: Vec<Fit> = self
            .catalog
            .projects
            .values()
            .filter(|p| !self.req.completed_projects.contains(&p.id))
            .filter(|p| {
                p.skills
                    .iter()
                    .all(|s| known.contains(s) || taught.contains_key(s.as_str()))
            })
            .filter_map(|p| {
                let required = required.contains(&p.id);
                let at = match p.skills.iter().filter_map(|s| taught.get(s.as_str())).max() {
                    Some(last) => last + 1,
                    // Nothing new to learn for it, but the goal asks for it.
                    None if required => self.steps.len(),
                    None => return None,
                };
                let domain = |s: &String| self.catalog.skills[s].domain.as_str();
                let mixes = p
                    .skills
                    .iter()
                    .filter(|s| self.targets.contains(*s) && taught.contains_key(s.as_str()))
                    .any(|new| {
                        p.skills.iter().any(|old| {
                            known.contains(old) && brings.contains(domain(old)) && domain(old) != domain(new)
                        })
                    });
                // A goal that names its own mixed project needs no others.
                if mixes && has_required && !required {
                    return None;
                }
                Some(Fit {
                    project: p,
                    at,
                    required,
                    mixes,
                    on_target: p.skills.iter().filter(|s| self.targets.contains(*s)).count(),
                })
            })
            .collect();
        // Required ones, then those that join a known field to the new one, then
        // the closest to the goal; locally runnable breaks ties.
        fits.sort_by_key(|f| {
            (
                !f.required,
                !f.mixes,
                std::cmp::Reverse(f.on_target),
                f.project.cost != CostClass::Local,
                f.project.id.clone(),
            )
        });
        // One project that joins the fields makes the point; more only add hours.
        let mut joined = false;
        fits.retain(|f| !f.mixes || f.required || !std::mem::replace(&mut joined, true));
        let limit = match self.req.purpose {
            Purpose::Projects => 6,
            Purpose::Employment => 5,
            Purpose::Certification | Purpose::Research => 3,
        };
        // One per level before any level gets a second.
        let extra = fits.partition_point(|f| f.required);
        let mut chosen: Vec<Fit> = fits.drain(..extra).collect();
        let mut round = 0;
        while chosen.len() < limit && !fits.is_empty() && round < limit {
            for level in Level::ALL {
                if chosen.len() < limit
                    && let Some(i) = fits.iter().position(|f| f.project.level == level)
                {
                    chosen.push(fits.remove(i));
                }
            }
            round += 1;
        }
        // Insert from the end so earlier positions stay valid.
        chosen.sort_by(|a, b| (b.at, b.project.level, &b.project.id).cmp(&(a.at, a.project.level, &a.project.id)));
        for f in chosen {
            let p = f.project;
            let mut reasons = vec![format!(
                "You will have covered everything it uses: {}.",
                self.list(self.catalog.projects[&p.id].skills.iter())
            )];
            if self.catalog.mixes_fields(&p.skills) {
                let fields = self.catalog.domains_of_skills(&p.skills);
                let names: Vec<&str> = fields
                    .iter()
                    .filter_map(|d| self.catalog.domain(d))
                    .map(|d| d.name.as_str())
                    .collect();
                reasons.push(format!("Mixes fields: {}.", join(&names)));
            }
            reasons.push(match p.cost {
                CostClass::Local => "Runs on your own computer; no AWS account needed.".into(),
                CostClass::LowCost | CostClass::Billable => {
                    format!("Uses billable AWS infrastructure. Without charges: {}", p.free_option)
                }
            });
            self.steps.insert(
                f.at,
                Step {
                    id: format!("project:{}", p.id),
                    kind: StepKind::Project,
                    item: p.id.clone(),
                    title: p.title.clone(),
                    skills: p.skills.clone(),
                    minutes: p.hours * 60,
                    minutes_published: false,
                    start_week: 0,
                    end_week: 0,
                    reasons,
                    alternatives: Vec::new(),
                },
            );
        }
    }

    /// Self-checks at natural breaks: before a project, or after six skills.
    fn insert_checks(&mut self) {
        let steps = std::mem::take(&mut self.steps);
        let mut pending: Vec<String> = Vec::new();
        let mut out = Vec::with_capacity(steps.len() + 8);
        let flush = |pending: &mut Vec<String>, out: &mut Vec<Step>| {
            if pending.is_empty() {
                return;
            }
            let skills = std::mem::take(pending);
            out.push(Step {
                id: format!("check:{}", skills[skills.len() - 1]),
                kind: StepKind::Check,
                item: skills[skills.len() - 1].clone(),
                title: "Check yourself before moving on".into(),
                reasons: vec!["Later steps assume these. If one feels shaky, go back now while it is cheap.".into()],
                skills,
                minutes: CHECK_MINUTES,
                minutes_published: false,
                start_week: 0,
                end_week: 0,
                alternatives: Vec::new(),
            });
        };
        for step in steps {
            match step.kind {
                StepKind::Learn => {
                    if pending.len() >= 6 {
                        flush(&mut pending, &mut out);
                    }
                    pending.extend(step.skills.iter().cloned());
                }
                StepKind::Project => flush(&mut pending, &mut out),
                _ => {}
            }
            out.push(step);
        }
        flush(&mut pending, &mut out);
        self.steps = out;
    }

    /// Exam preparation closes the plan when a goal or purpose asks for it.
    fn finish_resources(&mut self) {
        let mut added: BTreeSet<&str> = BTreeSet::new();
        for goal in self.req.goals.iter().filter_map(|g| self.catalog.goal(g)) {
            if !goal.kind.is_credential() && self.req.purpose != Purpose::Certification {
                continue;
            }
            for id in &goal.finish {
                let Some(r) = self.catalog.resources.get(id) else {
                    continue;
                };
                let done = self.req.completed_resources.contains(id) || self.req.avoid.contains(id);
                let planned = self.steps.iter().any(|s| s.item == *id);
                if done || planned || r.status != Status::Active || !self.accessible(r) || !added.insert(id) {
                    continue;
                }
                self.steps.push(Step {
                    id: format!("finish:{id}"),
                    kind: StepKind::Finish,
                    item: id.clone(),
                    title: r.title.clone(),
                    skills: Vec::new(),
                    minutes: r.planning_minutes(),
                    minutes_published: r.minutes.is_some(),
                    start_week: 0,
                    end_week: 0,
                    reasons: vec![match r.awards {
                        Some(a) => format!("Pass this and AWS gives you the {}.", a.label().to_lowercase()),
                        None => format!("Official preparation for \"{}\".", goal.name),
                    }],
                    alternatives: Vec::new(),
                });
            }
        }
    }
}

fn schedule(plan: &mut Plan, req: &Request) {
    let budget = req.minutes_per_week;
    let mut elapsed = 0u32;
    for step in &mut plan.steps {
        step.start_week = elapsed / budget + 1;
        elapsed = elapsed.saturating_add(step.minutes);
        // A step that ends exactly on a boundary belongs to the earlier week.
        step.end_week = (elapsed.saturating_sub(1) / budget + 1).max(step.start_week);
        if matches!(step.kind, StepKind::Learn | StepKind::Finish) && !step.minutes_published {
            plan.assumed_minutes += step.minutes;
        }
    }
    // A trailing gap takes no time and must not start a week of its own.
    let last = elapsed.saturating_sub(1) / budget + 1;
    for step in &mut plan.steps {
        step.start_week = step.start_week.min(last);
        step.end_week = step.end_week.min(last);
    }
    plan.total_minutes = elapsed;
    plan.total_weeks = if plan.steps.is_empty() { 0 } else { last };
}

fn add_warnings(catalog: &Catalog, req: &Request, plan: &mut Plan) {
    let mut warn = |code: &str, message: String| {
        plan.warnings.push(Warning {
            code: code.into(),
            message,
        });
    };
    if plan.skills.is_empty() {
        let next = if plan.steps.is_empty() {
            "Pick a more advanced goal or a project."
        } else {
            "What is left is to prove it."
        };
        warn(
            "nothing-to-learn",
            format!("You already have every skill this goal needs. {next}"),
        );
        if plan.steps.is_empty() {
            return;
        }
    }
    if let Some(max) = req.max_weeks
        && plan.total_weeks > max
    {
        let needed = plan.total_minutes.div_ceil(max.max(1));
        warn(
            "over-deadline",
            format!(
                "This takes about {} weeks at your pace, longer than the {max} you allowed. You would need about {} a week, or a smaller goal.",
                plan.total_weeks,
                hours(needed.div_ceil(60) * 60)
            ),
        );
    }
    let left_out: BTreeSet<&str> = req
        .goals
        .iter()
        .filter_map(|g| catalog.goal(g))
        .filter(|g| g.kind.is_credential() && req.access == AccessPreference::FreeOnly)
        .flat_map(|g| &g.finish)
        .filter_map(|f| catalog.resources.get(f))
        .filter(|r| r.status == Status::Active && r.access != Access::Free)
        .map(|r| r.title.as_str())
        .collect();
    for title in left_out {
        warn(
            "preparation-not-free",
            format!("Left out of this free path because it is not confirmed as free throughout: {title}."),
        );
    }
    if !plan.gaps.is_empty() {
        let n = plan.gaps.len();
        warn(
            "gaps",
            format!(
                "{n} {} no resource that fits your choices. {} marked in the plan so you know what is missing.",
                if n == 1 { "skill has" } else { "skills have" },
                if n == 1 { "It is" } else { "They are" }
            ),
        );
    }
    let billable = plan.steps.iter().any(|s| match s.kind {
        StepKind::Learn => catalog.resources.get(&s.item).is_some_and(|r| r.own_account),
        StepKind::Project => catalog
            .projects
            .get(&s.item)
            .is_some_and(|p| p.cost != CostClass::Local),
        _ => false,
    });
    if billable {
        warn(
            "cloud-charges",
            "Some steps use your own AWS account. The training is separate from cloud charges: set a budget alert first and delete what you create.".into(),
        );
    }
    if !plan.steps.iter().any(|s| s.kind == StepKind::Project) {
        warn(
            "no-project",
            "No project in the library fits this plan yet, so there is no practical proof step.".into(),
        );
    }
}

pub fn hours(minutes: u32) -> String {
    match (minutes / 60, minutes % 60) {
        (0, m) => format!("{m} min"),
        (h, 0) => format!("{h} h"),
        (h, m) => format!("{h} h {m} min"),
    }
}

fn join(names: &[&str]) -> String {
    match names {
        [] => String::new(),
        [one] => one.to_string(),
        [first @ .., last] => format!("{} and {last}", first.join(", ")),
    }
}
