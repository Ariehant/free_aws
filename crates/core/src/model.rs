//! Versioned catalog records.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Bump when a record's shape changes incompatibly.
pub const SCHEMA_VERSION: u32 = 1;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "kebab-case")]
pub enum Level {
    Beginner,
    Intermediate,
    Advanced,
}

impl Level {
    pub const ALL: [Level; 3] = [Level::Beginner, Level::Intermediate, Level::Advanced];
    pub fn slug(self) -> &'static str {
        match self {
            Level::Beginner => "beginner",
            Level::Intermediate => "intermediate",
            Level::Advanced => "advanced",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Level::Beginner => "Beginner",
            Level::Intermediate => "Intermediate",
            Level::Advanced => "Advanced",
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    Course,
    Lab,
    LearningPlan,
    Assessment,
    Documentation,
    Workshop,
    Game,
}

impl Kind {
    pub fn slug(self) -> &'static str {
        match self {
            Kind::Course => "course",
            Kind::Lab => "lab",
            Kind::LearningPlan => "learning-plan",
            Kind::Assessment => "assessment",
            Kind::Documentation => "documentation",
            Kind::Workshop => "workshop",
            Kind::Game => "game",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Kind::Course => "Course",
            Kind::Lab => "Lab",
            Kind::LearningPlan => "Learning plan",
            Kind::Assessment => "Assessment",
            Kind::Documentation => "Documentation",
            Kind::Workshop => "Workshop",
            Kind::Game => "Game-based",
        }
    }
    /// Planning allowance used only when the publisher states no duration.
    pub fn assumed_minutes(self) -> u32 {
        match self {
            Kind::Course => 90,
            Kind::Lab => 60,
            Kind::LearningPlan => 600,
            Kind::Assessment => 60,
            Kind::Documentation => 90,
            Kind::Workshop => 180,
            Kind::Game => 240,
        }
    }
}

/// What it costs to open the *training*. Cloud charges are separate: see
/// [`Resource::own_account`] and [`CostClass`].
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "kebab-case")]
pub enum Access {
    Free,
    Mixed,
    Subscription,
    Unverified,
}

impl Access {
    pub fn slug(self) -> &'static str {
        match self {
            Access::Free => "free",
            Access::Mixed => "mixed",
            Access::Subscription => "subscription",
            Access::Unverified => "unverified",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Access::Free => "Free",
            Access::Mixed => "Partly free",
            Access::Subscription => "Subscription",
            Access::Unverified => "Access unverified",
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "kebab-case")]
pub enum Status {
    #[default]
    Active,
    /// The exact URL has not been confirmed; never recommended by the engine.
    Unverified,
    Deprecated,
    Unavailable,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum EvidenceMethod {
    /// The resource's own public page was read.
    OfficialPage,
    /// An official AWS index, guide or announcement names the resource.
    OfficialListing,
    /// A search engine's index of the official page was read, not the page.
    SearchIndex,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Evidence {
    pub url: String,
    pub method: EvidenceMethod,
    /// Which facts this source supports.
    pub supports: String,
}

/// Something AWS awards. Finishing a path here never awards anything itself.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "kebab-case")]
pub enum Award {
    Certification,
    Microcredential,
    Badge,
}

impl Award {
    pub fn slug(self) -> &'static str {
        match self {
            Award::Certification => "certification",
            Award::Microcredential => "microcredential",
            Award::Badge => "badge",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Award::Certification => "Certification",
            Award::Microcredential => "Microcredential",
            Award::Badge => "Badge",
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Resource {
    pub id: String,
    pub title: String,
    #[serde(default = "aws")]
    pub provider: String,
    pub url: String,
    pub kind: Kind,
    pub level: Level,
    /// `None` means the publisher's duration is unknown. Never guessed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub minutes: Option<u32>,
    pub access: Access,
    /// What AWS gives a learner who completes or passes this.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub awards: Option<Award>,
    /// True when following along creates resources in the learner's own AWS
    /// account, which can be billed.
    #[serde(default, skip_serializing_if = "is_false")]
    pub own_account: bool,
    /// True when it covers only part of its skills: one product, one case or a
    /// short overview. A broader resource is chosen first; this one is offered
    /// as an alternative.
    #[serde(default, skip_serializing_if = "is_false")]
    pub narrow: bool,
    #[serde(default = "english")]
    pub languages: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub services: Vec<String>,
    /// Skills taught, most important first.
    pub skills: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub prerequisites: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub outcomes: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verified_on: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub evidence: Vec<Evidence>,
    #[serde(default)]
    pub status: Status,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status_note: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub replaced_by: Option<String>,
}

fn aws() -> String {
    "AWS".into()
}
fn english() -> Vec<String> {
    vec!["en".into()]
}
fn is_false(b: &bool) -> bool {
    !*b
}

impl Resource {
    pub fn planning_minutes(&self) -> u32 {
        self.minutes.unwrap_or(self.kind.assumed_minutes())
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Skill {
    pub id: String,
    pub name: String,
    pub summary: String,
    /// Filled from the domain file that declares the skill.
    #[serde(default)]
    pub domain: String,
    pub area: String,
    pub level: Level,
    /// Must be learned first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub requires: Vec<String>,
    /// Helpful first, never blocking.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub recommends: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub related: Vec<String>,
    /// Completes the sentence "I can ...". Used for self-assessment.
    pub check: String,
    /// People can have this skill without ever using AWS.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub without_aws: bool,
}

/// What a project can cost to carry out.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum CostClass {
    /// Runs on the learner's machine; no AWS account.
    Local,
    /// Uses an AWS account. Small if cleaned up, but can be billed.
    LowCost,
    /// Uses services with meaningful charges.
    Billable,
}

impl CostClass {
    pub fn slug(self) -> &'static str {
        match self {
            CostClass::Local => "local",
            CostClass::LowCost => "low-cost",
            CostClass::Billable => "billable",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            CostClass::Local => "No AWS account needed",
            CostClass::LowCost => "AWS account: small charges possible",
            CostClass::Billable => "AWS account: billable",
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Project {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub domain: String,
    pub level: Level,
    pub hours: u32,
    pub cost: CostClass,
    pub brief: String,
    pub skills: Vec<String>,
    /// Objective completion criteria.
    pub criteria: Vec<String>,
    /// Suggested portfolio artifacts.
    pub artifacts: Vec<String>,
    /// How to practise the same thing locally or without charges.
    pub free_option: String,
}

/// An official count to measure coverage against.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Census {
    pub count: u32,
    pub counted_on: String,
    pub source: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Domain {
    pub id: String,
    pub name: String,
    pub summary: String,
    /// Position in listings and tie-breaking; ties fall back to the id.
    pub order: u32,
    /// Broad heading on index pages. Free text: new groups need no code.
    pub group: String,
    /// The broad field this is a part of, if people also know it by one name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub family: Option<String>,
    /// AWS's own category names that map here.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub aws_categories: Vec<String>,
    /// Lowercase words and phrases used to classify new records.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keywords: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub census: Option<Census>,
    /// Something learners must know, such as a retired service.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notice: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "kebab-case")]
pub enum GoalKind {
    Start,
    Become,
    Build,
    Certify,
    Microcredential,
    Badge,
    /// From one field into another.
    Move,
}

impl GoalKind {
    /// Goals that end with something AWS awards.
    pub fn is_credential(self) -> bool {
        matches!(self, GoalKind::Certify | GoalKind::Microcredential | GoalKind::Badge)
    }
}

/// One scored section of an exam, and the skills here that prepare for it.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ExamPart {
    pub name: String,
    /// Percent of the scored content.
    pub weight: u32,
    /// Empty when the catalog teaches nothing for this section.
    #[serde(default)]
    pub skills: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Credential {
    pub award: Award,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// The official page that describes it.
    pub url: String,
    /// Exam fee before tax. `None` means no fee is stated; the note says more.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fee_usd: Option<u32>,
    pub checked_on: String,
    /// How it is earned, in our own words.
    pub note: String,
    /// What the learner must study elsewhere.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub not_covered: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty", rename = "part")]
    pub parts: Vec<ExamPart>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Goal {
    pub id: String,
    pub name: String,
    pub kind: GoalKind,
    pub summary: String,
    pub skills: Vec<String>,
    /// Domains or families a [`GoalKind::Move`] starts and ends in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub into: Option<String>,
    /// Projects the plan must include. Their skills become targets too.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub projects: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credential: Option<Credential>,
    /// Resources to finish with, such as official practice questions.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub finish: Vec<String>,
}

/// A broad field, such as security, whose parts are domains of their own.
/// Wherever a domain id is accepted from a person, a family id means all parts.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Family {
    pub id: String,
    pub name: String,
}

/// `data/families.toml`.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct FamilyFile {
    pub schema_version: u32,
    #[serde(default, rename = "family")]
    pub families: Vec<Family>,
}

/// One `data/domains/*.toml` file. Adding a domain means adding a file.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct DomainFile {
    pub schema_version: u32,
    pub domain: Domain,
    #[serde(default, rename = "skill")]
    pub skills: Vec<Skill>,
    #[serde(default, rename = "project")]
    pub projects: Vec<Project>,
}

/// One `data/resources/*.toml` file. The file name groups records for
/// maintainers; the domains a resource appears in come from its skills.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct ResourceFile {
    pub schema_version: u32,
    #[serde(default, rename = "resource")]
    pub resources: Vec<Resource>,
}

/// One `data/goals/*.toml` file. Projects that mix fields live beside the
/// goals that use them; each names its home domain.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct GoalFile {
    pub schema_version: u32,
    #[serde(default, rename = "goal")]
    pub goals: Vec<Goal>,
    #[serde(default, rename = "project")]
    pub projects: Vec<Project>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Catalog {
    #[serde(default)]
    pub families: Vec<Family>,
    pub domains: Vec<Domain>,
    pub skills: BTreeMap<String, Skill>,
    #[serde(default)]
    pub resources: BTreeMap<String, Resource>,
    pub projects: BTreeMap<String, Project>,
    pub goals: Vec<Goal>,
    /// Ids declared more than once, kept for the validator.
    #[serde(skip)]
    pub duplicates: Vec<String>,
}

impl Catalog {
    pub fn add_domain_file(&mut self, file: DomainFile) {
        let domain = file.domain.id.clone();
        for mut skill in file.skills {
            skill.domain = domain.clone();
            let id = skill.id.clone();
            if self.skills.insert(id.clone(), skill).is_some() {
                self.duplicates.push(format!("skill {id}"));
            }
        }
        for mut project in file.projects {
            project.domain = domain.clone();
            self.add_project(project);
        }
        if self.domains.iter().any(|d| d.id == domain) {
            self.duplicates.push(format!("domain {domain}"));
        }
        self.domains.push(file.domain);
        self.domains.sort_by(|a, b| (a.order, &a.id).cmp(&(b.order, &b.id)));
    }

    fn add_project(&mut self, project: Project) {
        let id = project.id.clone();
        if self.projects.insert(id.clone(), project).is_some() {
            self.duplicates.push(format!("project {id}"));
        }
    }

    pub fn add_goal_file(&mut self, file: GoalFile) {
        self.goals.extend(file.goals);
        for p in file.projects {
            self.add_project(p);
        }
    }

    pub fn add_resources(&mut self, resources: impl IntoIterator<Item = Resource>) {
        for r in resources {
            let id = r.id.clone();
            if self.resources.insert(id.clone(), r).is_some() {
                self.duplicates.push(format!("resource {id}"));
            }
        }
    }

    pub fn domain(&self, id: &str) -> Option<&Domain> {
        self.domains.iter().find(|d| d.id == id)
    }

    /// The domains an id stands for: itself, or every part of a family.
    pub fn members<'a>(&'a self, id: &'a str) -> impl Iterator<Item = &'a Domain> {
        self.domains
            .iter()
            .filter(move |d| d.id == id || d.family.as_deref() == Some(id))
    }

    pub fn field_name(&self, id: &str) -> Option<&str> {
        let family = || self.families.iter().find(|f| f.id == id).map(|f| f.name.as_str());
        self.domain(id).map(|d| d.name.as_str()).or_else(family)
    }

    /// Whether two ids, each a domain or a family, share a domain.
    pub fn overlap(&self, a: &str, b: &str) -> bool {
        self.members(a).any(|d| d.id == b || d.family.as_deref() == Some(b))
    }

    pub fn goal(&self, id: &str) -> Option<&Goal> {
        self.goals.iter().find(|g| g.id == id)
    }

    /// Every domain a resource belongs to, primary first. Derived from its
    /// skills, so cross-domain courses are never stored twice.
    pub fn domains_of(&self, r: &Resource) -> Vec<&str> {
        self.domains_of_skills(&r.skills)
    }

    /// Domains that `skills` come from, in order of first use.
    pub fn domains_of_skills(&self, skills: &[String]) -> Vec<&str> {
        let mut out: Vec<&str> = Vec::new();
        for s in skills {
            if let Some(skill) = self.skills.get(s)
                && !out.contains(&skill.domain.as_str())
            {
                out.push(&skill.domain);
            }
        }
        out
    }

    /// Whether `skills` join separate fields. Two parts of one family do not.
    pub fn mixes_fields(&self, skills: &[String]) -> bool {
        let mut roots = skills
            .iter()
            .filter_map(|s| self.domain(&self.skills.get(s)?.domain))
            .map(|d| d.family.as_deref().unwrap_or(&d.id));
        roots.next().is_some_and(|first| roots.any(|r| r != first))
    }

    /// Skills to master for a domain or family at a level, that level and below.
    pub fn domain_targets(&self, domain: &str, level: Level) -> Vec<String> {
        self.skills
            .values()
            .filter(|s| s.level <= level && self.members(domain).any(|d| d.id == s.domain))
            .map(|s| s.id.clone())
            .collect()
    }

    pub fn resources_for<'a>(&'a self, skill: &'a str) -> impl Iterator<Item = &'a Resource> {
        self.resources
            .values()
            .filter(move |r| r.skills.iter().any(|s| s == skill))
    }

    /// Domains whose resource shards can teach any of `skills`.
    pub fn shards_for(&self, skills: &BTreeSet<String>) -> BTreeSet<String> {
        skills
            .iter()
            .filter_map(|s| self.skills.get(s))
            .map(|s| s.domain.clone())
            .collect()
    }
}
