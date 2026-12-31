//! Writes the whole site from the catalog.

use crate::views::*;
use askama::Template;
use pathway_core::coverage::{DomainCoverage, Indexing, coverage};
use pathway_core::engine::{AccessPreference, Plan, Purpose, Request, StepKind, hours, plan};
use pathway_core::model::{Catalog, Domain, Goal, GoalKind, Level, Project, Skill, Status};
use pathway_core::{graph, layout};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

type Result<T> = std::result::Result<T, String>;

/// No inline code, no third parties. `wasm-unsafe-eval` permits compiling
/// WebAssembly only; it does not allow JavaScript `eval`.
pub const CSP: &str = "default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self' data:; font-src 'self'; connect-src 'self'; form-action 'self'; base-uri 'none'";

const PREBUILT_HOURS: u32 = 5;

macro_rules! page {
    ($name:ident, $path:literal, { $($field:ident : $ty:ty),* $(,)? }) => {
        #[derive(Template)]
        #[template(path = $path)]
        struct $name<'a> { p: &'a Page, $($field: $ty),* }
    };
}

type Goals<'a> = &'a [(&'static str, Vec<&'a Goal>)];
type Choices<'a> = &'a [(String, Vec<(String, String)>)];
type Groups<'a> = &'a [(&'a str, Vec<&'a Domain>)];

page!(Home, "home.html", { goals: Goals<'a>, main: Goals<'a>, more: Goals<'a>, groups: Groups<'a>, sample: Vec<(&'static str, StepView)>, domain_count: usize });
page!(Build, "build.html", { goals: Goals<'a>, moves: Vec<&'a Goal>, choices: Choices<'a> });
page!(Paths, "paths.html", { goals: Goals<'a>, groups: Groups<'a>, hours: u32 });
page!(PathPage, "path.html", {
    summary: &'a str, notice: &'a str, coming_from: &'a [&'a Domain], credential: Option<CredentialView>, facts: String, warnings: Vec<String>, query: String,
    steps: Vec<StepView>, graph: String, order: Vec<(String, String, String)>, next: Vec<(String, String)>,
});
page!(Map, "map.html", { groups: Vec<(&'a str, Vec<DomainLinks>)> });
page!(MapDomain, "map_domain.html", {
    domain: &'a Domain, groups: Groups<'a>, graph: String, skills: Vec<&'a Skill>, leads_to: Vec<(String, String, String)>,
});
page!(Explore, "explore.html", { goals: Goals<'a>, choices: Choices<'a>, total: usize, retired: usize, counts: Vec<(&'a Domain, usize, usize)> });
page!(Subject, "subject.html", {
    domain: &'a Domain, areas: Vec<(&'a str, Vec<&'a Skill>)>, projects: Vec<&'a Project>, moves: Vec<&'a Goal>, resources: Vec<ResourceView>,
});
page!(SkillPage, "skill.html", {
    domain: &'a Domain, skill: &'a Skill, links: Vec<(&'static str, Vec<(String, String, String)>)>,
    resources: Vec<ResourceView>, projects: Vec<&'a Project>,
});
page!(Projects, "projects.html", { choices: Choices<'a>, groups: Vec<(&'a Domain, Vec<(&'a Project, String, String)>)> });
page!(ProjectPage, "project.html", { x: &'a Project, mix: String, moves: Vec<&'a Goal>, skills: Vec<(String, String)>, json: String });
page!(My, "my.html", {});
page!(CoveragePage, "coverage.html", { rows: &'a [DomainCoverage], full: usize, partial: usize, none: usize });
page!(About, "about.html", {});
page!(Missing, "missing.html", {});

pub struct Site<'a> {
    pub catalog: &'a Catalog,
    /// Path prefix without a trailing slash, such as `/free_aws` or empty.
    pub base: String,
    /// Absolute origin for the sitemap, when known.
    pub origin: Option<String>,
    pub out: PathBuf,
    /// Files to publish under the versioned asset folder.
    pub assets: Vec<(String, Vec<u8>)>,
}

/// FNV-1a over names and contents: a cache key, not a security measure.
fn fingerprint(files: &[(String, Vec<u8>)]) -> String {
    let mut h = 0xcbf2_9ce4_8422_2325_u64;
    for (name, bytes) in files {
        for b in name.bytes().chain([0]).chain(bytes.iter().copied()).chain([0]) {
            h = (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
        }
    }
    format!("{h:016x}")
}

pub fn write(path: &Path, bytes: impl AsRef<[u8]>) -> Result<()> {
    let fail = |e| format!("{}: {e}", path.display());
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(fail)?;
    }
    fs::write(path, bytes).map_err(fail)
}

/// The catalog as the browser loads it: one graph file, one file per subject.
fn data_files(c: &Catalog) -> Result<Vec<(String, Vec<u8>)>> {
    let json = |v: &dyn erased::Json| v.json();
    let graph = Catalog {
        resources: Default::default(),
        // Left out: details that only the static pages and tools read.
        goals: c
            .goals
            .iter()
            .map(|g| Goal {
                credential: None,
                ..g.clone()
            })
            .collect(),
        domains: c
            .domains
            .iter()
            .map(|d| Domain {
                aws_categories: Vec::new(),
                keywords: Vec::new(),
                ..d.clone()
            })
            .collect(),
        ..c.clone()
    };
    let mut out = vec![("data/graph.json".to_string(), json(&graph)?)];
    for d in &c.domains {
        let list: Vec<_> = c
            .resources
            .values()
            .filter(|r| c.domains_of(r).contains(&d.id.as_str()))
            .collect();
        out.push((format!("data/resources/{}.json", d.id), json(&list)?));
    }
    Ok(out)
}

mod erased {
    pub trait Json {
        fn json(&self) -> Result<Vec<u8>, String>;
    }
    impl<T: serde::Serialize> Json for T {
        fn json(&self) -> Result<Vec<u8>, String> {
            serde_json::to_vec(self).map_err(|e| e.to_string())
        }
    }
}

impl Site<'_> {
    pub fn generate(mut self) -> Result<usize> {
        let c = self.catalog;
        self.assets.extend(data_files(c)?);
        self.assets.sort();
        let version = fingerprint(&self.assets);
        for (name, bytes) in &self.assets {
            write(&self.out.join("assets").join(&version).join(name), bytes)?;
        }
        let mut w = Writer {
            base: &self.base,
            assets: format!("{}/assets/{version}", self.base),
            out: &self.out,
            pages: Vec::new(),
        };
        self.pages(c, &mut w)?;
        let pages = w.pages;
        // Hosts that read these files add headers a <meta> tag cannot set.
        write(
            &self.out.join("_headers"),
            format!(
                "/*\n  Content-Security-Policy: {CSP}; frame-ancestors 'none'\n  X-Content-Type-Options: nosniff\n  Referrer-Policy: strict-origin-when-cross-origin\n  Permissions-Policy: camera=(), microphone=(), geolocation=()\n{}/assets/*\n  Cache-Control: public, max-age=31536000, immutable\n",
                self.base
            ),
        )?;
        write(&self.out.join(".nojekyll"), "")?;
        if let Some(origin) = &self.origin {
            let urls: String = pages
                .iter()
                .filter(|p| p.as_str() != "404.html")
                .map(|p| format!("<url><loc>{origin}{}/{p}</loc></url>", self.base))
                .collect();
            write(
                &self.out.join("sitemap.xml"),
                format!(
                    "<?xml version=\"1.0\" encoding=\"UTF-8\"?><urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">{urls}</urlset>\n"
                ),
            )?;
        }
        check_links(&self.out, &self.base)?;
        Ok(pages.len())
    }

    fn pages(&self, c: &Catalog, w: &mut Writer) -> Result<()> {
        let goals = goal_groups(c);
        let groups = domain_groups(c);
        let choices = field_choices(c);

        for g in &c.goals {
            let after: Vec<&Goal> = match g.kind {
                GoalKind::Start => c.goals.iter().filter(|x| x.kind == GoalKind::Become).take(4).collect(),
                GoalKind::Move => c
                    .goals
                    .iter()
                    .filter(|x| x.kind == GoalKind::Move)
                    .filter(|x| matches!((&x.from, &g.into), (Some(a), Some(b)) if c.overlap(a, b)))
                    .collect(),
                _ => Vec::new(),
            };
            let known = g
                .from
                .as_deref()
                .map_or(Vec::new(), |d| c.domain_targets(d, Level::Intermediate));
            self.path(
                c,
                w,
                PathSpec {
                    id: g.id.clone(),
                    title: g.name.clone(),
                    summary: &g.summary,
                    notice: "",
                    coming_from: g.from.as_deref().map_or(Vec::new(), |d| c.members(d).collect()),
                    credential: g.credential.as_ref().map(|x| credential(c, x)),
                    query: match &g.from {
                        Some(d) => format!("goal={}&from={d}:intermediate", g.id),
                        None => format!("goal={}", g.id),
                    },
                    request: Request {
                        goals: vec![g.id.clone()],
                        known,
                        purpose: if g.kind.is_credential() {
                            Purpose::Certification
                        } else {
                            Purpose::Projects
                        },
                        ..prebuilt()
                    },
                    next: after
                        .iter()
                        .map(|x| (format!("paths/{}", x.id), x.name.clone()))
                        .collect(),
                },
            )?;
        }
        for d in &c.domains {
            for level in Level::ALL {
                let mut next = Vec::new();
                if let Some(up) = Level::ALL.into_iter().find(|l| *l > level) {
                    next.push((
                        format!("paths/{}-{}", d.id, up.slug()),
                        format!("{}: {}", d.name, up.label().to_lowercase()),
                    ));
                }
                let links = domain_links(c, d);
                next.extend(
                    links
                        .leads_to
                        .into_iter()
                        .take(4)
                        .map(|(id, name)| (format!("subjects/{id}"), name)),
                );
                self.path(
                    c,
                    w,
                    PathSpec {
                        id: format!("{}-{}", d.id, level.slug()),
                        title: format!("{}: {}", d.name, level.label().to_lowercase()),
                        summary: &d.summary,
                        notice: d.notice.as_deref().unwrap_or(""),
                        coming_from: Vec::new(),
                        credential: None,
                        query: format!("subject={}:{}", d.id, level.slug()),
                        request: Request {
                            skills: c.domain_targets(&d.id, level),
                            ..prebuilt()
                        },
                        next,
                    },
                )?;
            }
        }

        let zero = c
            .goals
            .iter()
            .find(|g| g.kind == GoalKind::Start)
            .ok_or("the catalog needs a goal of kind \"start\"")?;
        let first = plan(
            c,
            &Request {
                goals: vec![zero.id.clone()],
                ..prebuilt()
            },
        )
        .map_err(|e| e.to_string())?;
        w.page("", "home", "core.js", "Learn AWS in the right order", "Free, independent learning paths for AWS: what to take first, what comes next and why, and a project that proves it.", |p| {
            // The long lists get names only, so the page stays short.
            let (main, more): (Vec<_>, Vec<_>) = goals.iter().cloned().partition(|(_, v)| {
                v.iter().all(|g| matches!(g.kind, GoalKind::Start | GoalKind::Become | GoalKind::Build))
            });
            Home { p, goals: &goals, main: &main, more: &more, groups: &groups, sample: sample(c, &p.base, &first), domain_count: c.domains.len() }.render()
        })?;
        w.page(
            "build/",
            "build",
            "build.js",
            "Build your path",
            "Answer six questions and get an ordered AWS learning path that fits your time, budget and experience.",
            |p| {
                let (moves, goals): (Vec<_>, Vec<_>) = goals
                    .iter()
                    .cloned()
                    .partition(|(_, v)| v.iter().all(|g| g.kind == GoalKind::Move));
                Build {
                    p,
                    goals: &goals,
                    moves: moves.into_iter().flat_map(|(_, v)| v).collect(),
                    choices: &choices,
                }
                .render()
            },
        )?;
        w.page(
            "paths/",
            "paths",
            "core.js",
            "Prebuilt paths",
            "Ready-made AWS learning paths for every goal and subject.",
            |p| {
                Paths {
                    p,
                    goals: &goals,
                    groups: &groups,
                    hours: PREBUILT_HOURS,
                }
                .render()
            },
        )?;
        w.page(
            "map/",
            "map",
            "core.js",
            "Learning map",
            "How AWS subjects build on each other.",
            |p| {
                let groups = groups
                    .iter()
                    .map(|(g, l)| (*g, l.iter().map(|d| domain_links(c, d)).collect()))
                    .collect();
                Map { p, groups }.render()
            },
        )?;
        let active = |d: &Domain| {
            c.resources
                .values()
                .filter(|r| r.status == Status::Active && c.domains_of(r).contains(&d.id.as_str()))
                .collect::<Vec<_>>()
        };
        w.page(
            "explore/",
            "explore",
            "explore.js",
            "Course explorer",
            "Search AWS courses, labs and documentation by subject, level, cost and time.",
            |p| {
                let counts = c
                    .domains
                    .iter()
                    .map(|d| {
                        let list = active(d);
                        let free = list
                            .iter()
                            .filter(|r| r.access == pathway_core::model::Access::Free)
                            .count();
                        (d, list.len(), free)
                    })
                    .collect();
                let total = c.resources.values().filter(|r| r.status == Status::Active).count();
                Explore {
                    p,
                    goals: &goals,
                    choices: &choices,
                    total,
                    retired: c.resources.len() - total,
                    counts,
                }
                .render()
            },
        )?;
        w.page(
            "projects/",
            "projects",
            "progress.js",
            "Project library",
            "Practical AWS projects with clear finish conditions and a no-cost way to do each.",
            |p| {
                Projects {
                    p,
                    choices: &choices,
                    groups: c
                        .domains
                        .iter()
                        .map(|d| {
                            let list = projects_of(c, &d.id).into_iter();
                            // Every id a filter may ask for: its fields and their families.
                            let ids = |x: &Project| {
                                let used = c.domains_of_skills(&x.skills).into_iter().filter_map(|i| c.domain(i));
                                let all = used.chain([d]).flat_map(|d| [Some(&d.id), d.family.as_ref()]);
                                let all: BTreeSet<&str> = all.flatten().map(String::as_str).collect();
                                all.into_iter().collect::<Vec<_>>().join(" ")
                            };
                            let row = |x| (x, mix(c, x), ids(x));
                            (d, list.map(row).collect())
                        })
                        .collect(),
                }
                .render()
            },
        )?;
        w.page(
            "my/",
            "my",
            "my.js",
            "My learning",
            "Your next step, progress and upcoming projects, stored only in your browser.",
            |p| My { p }.render(),
        )?;
        let rows = coverage(c);
        w.page(
            "coverage/",
            "",
            "core.js",
            "Catalog coverage",
            "Which AWS subjects are indexed and how each record was checked.",
            |p| {
                let n = |i: Indexing| rows.iter().filter(|r| r.indexing == i).count();
                CoveragePage {
                    p,
                    rows: &rows,
                    full: n(Indexing::Full),
                    partial: n(Indexing::Partial),
                    none: n(Indexing::Unverified),
                }
                .render()
            },
        )?;
        w.page(
            "about/",
            "",
            "core.js",
            "How this works",
            "How paths are made, where data comes from and what stays private.",
            |p| About { p }.render(),
        )?;
        w.page(
            "404.html",
            "",
            "core.js",
            "Page not found",
            "This page does not exist.",
            |p| Missing { p }.render(),
        )?;

        for d in &c.domains {
            let own: BTreeSet<String> = c
                .skills
                .values()
                .filter(|s| s.domain == d.id)
                .map(|s| s.id.clone())
                .collect();
            let mut shown = own.clone();
            for id in &own {
                shown.extend(c.skills[id].requires.iter().cloned());
            }
            let order = graph::order(c, &own).map_err(|e| format!("cycle near {}", e.join(", ")))?;
            let mut leads_to: Vec<(String, String, String)> = c
                .skills
                .values()
                .filter(|s| s.domain != d.id && s.requires.iter().any(|r| own.contains(r)))
                .map(|s| {
                    (
                        s.id.clone(),
                        s.name.clone(),
                        c.domain(&s.domain).map_or(String::new(), |x| x.name.clone()),
                    )
                })
                .collect();
            leads_to.sort_by(|a, b| (&a.2, &a.1).cmp(&(&b.2, &b.1)));
            w.page(
                &format!("map/{}/", d.id),
                "map",
                "map.js",
                &format!("{} map", d.name),
                &format!("Skills in {} and what each needs first.", d.name),
                |p| {
                    MapDomain {
                        p,
                        domain: d,
                        groups: &groups,
                        graph: layout::svg(
                            c,
                            &shown,
                            Some(&d.id),
                            &p.base,
                            &format!("Skills in {} and what each builds on", d.name),
                        ),
                        skills: order.iter().map(|s| &c.skills[s]).collect(),
                        leads_to: leads_to.clone(),
                    }
                    .render()
                },
            )?;
            let mut areas: Vec<(&str, Vec<&Skill>)> = Vec::new();
            for id in &order {
                let s = &c.skills[id];
                match areas.iter_mut().find(|(a, _)| *a == s.area) {
                    Some((_, v)) => v.push(s),
                    None => areas.push((&s.area, vec![s])),
                }
            }
            w.page(
                &format!("subjects/{}/", d.id),
                "explore",
                "core.js",
                &d.name,
                &d.summary,
                |p| {
                    let list = sorted(
                        c.resources
                            .values()
                            .filter(|r| c.domains_of(r).contains(&d.id.as_str())),
                    );
                    Subject {
                        p,
                        domain: d,
                        areas: areas.clone(),
                        projects: projects_of(c, &d.id),
                        moves: c
                            .goals
                            .iter()
                            .filter(|g| [&g.from, &g.into].into_iter().flatten().any(|x| c.overlap(x, &d.id)))
                            .collect(),
                        resources: list.into_iter().map(|r| resource(c, r)).collect(),
                    }
                    .render()
                },
            )?;
        }
        for s in c.skills.values() {
            let domain = c.domain(&s.domain).ok_or("skill without a domain")?;
            w.page(&format!("skills/{}/", s.id), "", "core.js", &s.name, &s.summary, |p| {
                SkillPage {
                    p,
                    domain,
                    skill: s,
                    links: skill_links(c, s),
                    resources: sorted(c.resources_for(&s.id))
                        .into_iter()
                        .map(|r| resource(c, r))
                        .collect(),
                    projects: c.projects.values().filter(|x| x.skills.contains(&s.id)).collect(),
                }
                .render()
            })?;
        }
        for x in c.projects.values() {
            w.page(
                &format!("projects/{}/", x.id),
                "projects",
                "progress.js",
                &x.title,
                &x.brief,
                |p| {
                    ProjectPage {
                        p,
                        x,
                        mix: mix(c, x),
                        moves: c.goals.iter().filter(|g| g.projects.contains(&x.id)).collect(),
                        skills: names(c, &x.skills),
                        json: tick(
                            &format!("project:{}", x.id),
                            &x.title,
                            "project",
                            &x.id,
                            &x.skills,
                            x.hours * 60,
                        ),
                    }
                    .render()
                },
            )?;
        }
        Ok(())
    }

    fn path(&self, c: &Catalog, w: &mut Writer, spec: PathSpec) -> Result<()> {
        let result = plan(c, &spec.request).map_err(|e| format!("path {}: {e}", spec.id))?;
        let learn = result.steps.iter().filter(|s| s.kind == StepKind::Learn).count();
        let projects = result.steps.iter().filter(|s| s.kind == StepKind::Project).count();
        let s = |n: usize| if n == 1 { "" } else { "s" };
        let facts = format!(
            "{learn} thing{} to study, {projects} project{}, about {} in total. At {PREBUILT_HOURS} hours a week that is {} week{}.",
            s(learn),
            s(projects),
            hours(result.total_minutes),
            result.total_weeks,
            s(result.total_weeks as usize)
        );
        let set: BTreeSet<String> = result.skills.iter().cloned().collect();
        let order = result
            .skills
            .iter()
            .map(|id| {
                let k = &c.skills[id];
                let after: Vec<&str> = k.requires.iter().map(|r| c.skills[r].name.as_str()).collect();
                (id.clone(), k.name.clone(), after.join(", "))
            })
            .collect::<Vec<_>>();
        w.page(
            &format!("paths/{}/", spec.id),
            "paths",
            "progress.js",
            &spec.title,
            spec.summary,
            |p| {
                PathPage {
                    p,
                    summary: spec.summary,
                    notice: spec.notice,
                    coming_from: &spec.coming_from,
                    credential: spec.credential.clone(),
                    facts: facts.clone(),
                    warnings: result.warnings.iter().map(|x| x.message.clone()).collect(),
                    query: spec.query.clone(),
                    steps: result.steps.iter().map(|x| step(c, &p.base, x)).collect(),
                    graph: layout::svg(c, &set, None, &p.base, "Skills in this path and what each builds on"),
                    order: order.clone(),
                    next: spec.next.clone(),
                }
                .render()
            },
        )
    }
}

struct PathSpec<'a> {
    id: String,
    title: String,
    summary: &'a str,
    notice: &'a str,
    /// The field this path assumes the learner already works in.
    coming_from: Vec<&'a Domain>,
    credential: Option<CredentialView>,
    query: String,
    request: Request,
    next: Vec<(String, String)>,
}

fn prebuilt() -> Request {
    Request {
        minutes_per_week: PREBUILT_HOURS * 60,
        access: AccessPreference::FreeOnly,
        ..Request::default()
    }
}

/// The three questions the home page answers, taken from the real path.
fn sample(c: &Catalog, base: &str, plan: &Plan) -> Vec<(&'static str, StepView)> {
    let mut learn = plan.steps.iter().filter(|s| s.kind == StepKind::Learn);
    let mut out = Vec::new();
    for (ask, s) in [
        ("Start here", learn.next()),
        ("Then this, and here is why", learn.next()),
        ("Prove it", plan.steps.iter().find(|s| s.kind == StepKind::Project)),
    ] {
        out.extend(s.map(|s| (ask, step(c, base, s))));
    }
    out
}

struct Writer<'a> {
    base: &'a str,
    assets: String,
    out: &'a Path,
    pages: Vec<String>,
}

impl Writer<'_> {
    fn page(
        &mut self,
        path: &str,
        nav: &'static str,
        script: &'static str,
        title: &str,
        description: &str,
        render: impl FnOnce(&Page) -> askama::Result<String>,
    ) -> Result<()> {
        let page = Page {
            base: self.base.into(),
            assets: self.assets.clone(),
            csp: CSP,
            repo: REPO,
            nav,
            script,
            title: title.into(),
            description: description.into(),
        };
        let html = render(&page).map_err(|e| format!("{path}: {e}"))?;
        let file = if path.ends_with(".html") {
            path.to_string()
        } else {
            format!("{path}index.html")
        };
        write(&self.out.join(file), html)?;
        self.pages.push(path.into());
        Ok(())
    }
}

/// Every internal link and asset must exist in the output.
fn check_links(out: &Path, base: &str) -> Result<()> {
    let mut broken = BTreeSet::new();
    let mut dirs = vec![out.to_path_buf()];
    while let Some(dir) = dirs.pop() {
        for e in fs::read_dir(&dir).map_err(|e| e.to_string())?.flatten() {
            let path = e.path();
            if path.is_dir() {
                dirs.push(path);
                continue;
            }
            if path.extension().is_none_or(|x| x != "html") {
                continue;
            }
            let html = fs::read_to_string(&path).map_err(|e| e.to_string())?;
            for attr in ["href=\"", "src=\"", "action=\""] {
                for part in html.split(attr).skip(1) {
                    let link = part.split('"').next().unwrap_or("");
                    if link.starts_with("https://") || link.starts_with('#') {
                        continue;
                    }
                    let target = link.split(['?', '#']).next().unwrap_or("");
                    let ok = target
                        .strip_prefix(base)
                        .and_then(|t| t.strip_prefix('/'))
                        .is_some_and(|t| {
                            let f = out.join(t);
                            if t.is_empty() || t.ends_with('/') {
                                f.join("index.html").is_file()
                            } else {
                                f.is_file()
                            }
                        });
                    if !ok {
                        broken.insert(format!(
                            "{} in {}",
                            link,
                            path.strip_prefix(out).unwrap_or(&path).display()
                        ));
                    }
                }
            }
        }
    }
    if broken.is_empty() {
        return Ok(());
    }
    let shown: Vec<String> = broken.iter().take(20).cloned().collect();
    Err(format!(
        "{} broken internal links:\n  {}",
        broken.len(),
        shown.join("\n  ")
    ))
}
