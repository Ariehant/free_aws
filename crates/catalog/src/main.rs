//! Validates, measures and updates the learning catalog.

mod html;
mod robots;
mod web;

use clap::{Parser, Subcommand};
use pathway_core::classify::{RawRecord, classify, emerging};
use pathway_core::coverage::{DomainCoverage, coverage};
use pathway_core::model::{Catalog, Resource, Status};
use pathway_core::validate::{Severity, validate};
use std::fmt::Write as _;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;
use web::Web;

#[derive(Parser)]
#[command(about = "Validate, measure and update the learning catalog", version)]
struct Cli {
    /// Catalog directory.
    #[arg(long, default_value = "data", global = true)]
    data: PathBuf,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Check every record. Fails on errors, and on warnings with --strict.
    Validate {
        #[arg(long)]
        strict: bool,
        /// Print each warning instead of a count per kind.
        #[arg(long)]
        verbose: bool,
    },
    /// Print the coverage report, or write docs/COVERAGE.md.
    Coverage {
        #[arg(long)]
        write: bool,
        /// Fail if docs/COVERAGE.md is out of date.
        #[arg(long)]
        check: bool,
    },
    /// Classify raw public metadata (JSON array) and propose emerging topics.
    Discover { records: PathBuf },
    /// Read metadata from documentation pages and print draft records.
    Fetch {
        #[arg(required = true)]
        urls: Vec<String>,
        #[command(flatten)]
        http: Http,
    },
    /// Merge reviewed records (TOML, same shape as data/resources) into the catalog.
    Import {
        file: PathBuf,
        #[arg(long)]
        dry_run: bool,
    },
    /// Request documentation links, oldest check first, and report broken,
    /// moved or renamed pages. Lists the links a person has to open.
    CheckLinks {
        /// Most pages to request in one run.
        #[arg(long, default_value_t = 25)]
        limit: usize,
        /// Mark records whose page is gone (404/410) as unavailable.
        #[arg(long)]
        apply: bool,
        /// Only check ids containing this text.
        #[arg(long, default_value = "")]
        only: String,
        #[command(flatten)]
        http: Http,
    },
}

#[derive(clap::Args)]
struct Http {
    #[arg(long, default_value = ".cache/http")]
    cache: PathBuf,
    /// Reuse cached pages younger than this.
    #[arg(long, default_value_t = 7)]
    max_age_days: u64,
    /// Seconds between requests to one host.
    #[arg(long, default_value_t = 2)]
    delay: u64,
    /// Also request this AWS host. Only use it if AWS has given you permission.
    #[arg(long = "permitted-host", value_name = "HOST")]
    permitted: Vec<String>,
}

impl Http {
    fn open(self) -> Web {
        Web::new(self.cache, self.max_age_days, self.delay, self.permitted)
    }
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(2)
        }
    }
}

fn run(cli: Cli) -> Result<bool, String> {
    let catalog = store::load(&cli.data)?;
    match cli.command {
        Command::Validate { strict, verbose } => Ok(report(&catalog, strict, verbose)),
        Command::Coverage { write, check } => {
            let text = markdown(&coverage(&catalog));
            let path = "docs/COVERAGE.md";
            if check {
                let same = fs::read_to_string(path).is_ok_and(|old| old == text);
                if !same {
                    eprintln!("{path} is out of date; run `cargo catalog coverage --write`");
                }
                return Ok(same);
            }
            if write {
                fs::write(path, text).map_err(|e| format!("{path}: {e}"))?;
                println!("wrote {path}");
            } else {
                print!("{text}");
            }
            Ok(true)
        }
        Command::Discover { records } => {
            let text = fs::read_to_string(&records).map_err(|e| e.to_string())?;
            let records: Vec<RawRecord> = serde_json::from_str(&text).map_err(|e| e.to_string())?;
            discover(&catalog, &records);
            Ok(true)
        }
        Command::Fetch { urls, http } => {
            let mut web = http.open();
            let mut ok = true;
            for url in urls {
                match web.get(&url) {
                    Ok(p) if p.status == 200 => draft(&catalog, &html::record(&p.final_url, &p.body)),
                    Ok(p) => {
                        eprintln!("{url}: HTTP {}", p.status);
                        ok = false;
                    }
                    Err(e) => {
                        eprintln!("{url}: {e}");
                        ok = false;
                    }
                }
            }
            Ok(ok)
        }
        Command::Import { file, dry_run } => import(&cli.data, catalog, &file, dry_run),
        Command::CheckLinks {
            limit,
            apply,
            only,
            http,
        } => check_links(&cli.data, &catalog, http.open(), apply, &only, limit),
    }
}

fn report(catalog: &Catalog, strict: bool, verbose: bool) -> bool {
    let issues = validate(catalog, store::today());
    let (errors, warnings): (Vec<_>, Vec<_>) = issues.iter().partition(|i| i.severity == Severity::Error);
    for i in &errors {
        println!("error[{}] {}: {}", i.code, i.record, i.message);
    }
    if verbose {
        for i in &warnings {
            println!("warning[{}] {}: {}", i.code, i.record, i.message);
        }
    } else {
        let mut codes: Vec<&str> = warnings.iter().map(|i| i.code).collect();
        codes.sort_unstable();
        for group in codes.chunk_by(|a, b| a == b) {
            println!("warning[{}] x{}", group[0], group.len());
        }
    }
    println!(
        "{} domains, {} skills, {} resources, {} projects, {} goals: {} errors, {} warnings",
        catalog.domains.len(),
        catalog.skills.len(),
        catalog.resources.len(),
        catalog.projects.len(),
        catalog.goals.len(),
        errors.len(),
        warnings.len()
    );
    errors.is_empty() && (!strict || warnings.is_empty())
}

fn markdown(rows: &[DomainCoverage]) -> String {
    let mut out = String::from(
        "# Catalog coverage\n\n\
        Generated by `cargo catalog coverage --write`. Do not edit by hand.\n\n\
        A domain counts as fully indexed only when AWS publishes a count for it and this catalog holds at least \
        that many checked records. Without a published count, the most a domain can be is partially indexed.\n\n\
        \"Indirect\" records were confirmed through a search engine's copy of the official page, not the page itself.\n\n\
        | Domain | Status | Records | Free | Access unverified | Duration unknown | Indirect | Retired | Official count | Skills taught | Taught free | Oldest check |\n\
        |---|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|---|\n",
    );
    for r in rows {
        let _ = writeln!(
            out,
            "| {} | {} | {} | {} | {} | {} | {} | {} | {} | {}/{} | {}/{} | {} |",
            r.name,
            r.indexing.label(),
            r.records,
            r.free,
            r.access_unverified,
            r.duration_unknown,
            r.indirect,
            r.retired,
            r.official_count.map_or("not published".into(), |n| n.to_string()),
            r.skills_taught,
            r.skills,
            r.skills_taught_free,
            r.skills,
            r.oldest_check.as_deref().unwrap_or("never")
        );
    }
    out
}

fn discover(catalog: &Catalog, records: &[RawRecord]) {
    let known: Vec<&str> = catalog.resources.values().map(|r| r.url.as_str()).collect();
    for r in records {
        let places = classify(catalog, r);
        let places: Vec<String> = places.iter().map(|p| format!("{} ({})", p.domain, p.score)).collect();
        println!(
            "{} {}\n    {}",
            if known.contains(&r.url.as_str()) {
                "known"
            } else {
                "new  "
            },
            r.title,
            if places.is_empty() {
                "unclassified".into()
            } else {
                places.join(", ")
            }
        );
    }
    let topics = emerging(catalog, records);
    if !topics.is_empty() {
        println!("\nPossible emerging topics (no domain claims these records):");
        for t in topics {
            println!("  {}: {}", t.topic, t.records.join("; "));
        }
    }
}

fn slug(title: &str) -> String {
    let mut out = String::new();
    for c in title.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    out.truncate(70);
    out.trim_end_matches('-').into()
}

/// A starting point for a reviewer. Unknown facts are left as TODO comments
/// so that a draft cannot be imported by accident.
fn draft(catalog: &Catalog, r: &RawRecord) {
    let q = |s: &str| toml::Value::String(s.into()).to_string();
    let domains: Vec<String> = classify(catalog, r).into_iter().map(|p| p.domain).collect();
    println!("[[resource]]");
    println!("id = {}", q(&slug(&r.title)));
    println!("title = {}", q(&r.title));
    println!("url = {}", q(&r.url));
    println!(
        "# likely domains: {}",
        if domains.is_empty() {
            "none matched".into()
        } else {
            domains.join(", ")
        }
    );
    println!("# page summary: {}", r.description);
    println!("# TODO kind, level, minutes (omit if unknown), access, skills, outcomes, evidence, verified_on");
    println!("status = \"unverified\"\n");
}

fn import(data: &std::path::Path, mut catalog: Catalog, file: &PathBuf, dry_run: bool) -> Result<bool, String> {
    let text = fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))?;
    let incoming: pathway_core::model::ResourceFile = toml::from_str(&text).map_err(|e| e.to_string())?;
    let before = validate(&catalog, store::today());
    let ids: Vec<String> = incoming.resources.iter().map(|r| r.id.clone()).collect();
    for r in &incoming.resources {
        catalog.resources.insert(r.id.clone(), r.clone());
    }
    // Only problems this import introduces should block it.
    let fresh: Vec<_> = validate(&catalog, store::today())
        .into_iter()
        .filter(|i| i.severity == Severity::Error && !before.contains(i))
        .collect();
    for i in &fresh {
        println!("error[{}] {}: {}", i.code, i.record, i.message);
    }
    if !fresh.is_empty() {
        println!("nothing imported");
        return Ok(false);
    }
    for r in incoming.resources {
        let home = catalog
            .domains_of(&r)
            .first()
            .map(|d| d.to_string())
            .ok_or("record has no domain")?;
        if dry_run {
            println!("would write {} to {home}", r.id);
        } else {
            let path = store::upsert_resource(data, &home, r)?;
            println!("wrote {}", path.display());
        }
    }
    println!("{} records checked", ids.len());
    Ok(true)
}

/// Words a page title and a record title share, as a share of the record's.
fn same_title(record: &str, page: &str) -> bool {
    let words = |s: &str| -> Vec<String> {
        s.to_lowercase()
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| w.len() > 2)
            .map(String::from)
            .collect()
    };
    let (want, have) = (words(record), words(page));
    let shared = want.iter().filter(|w| have.contains(w)).count();
    shared * 2 >= want.len()
}

fn check_links(
    data: &std::path::Path,
    catalog: &Catalog,
    mut web: Web,
    apply: bool,
    only: &str,
    limit: usize,
) -> Result<bool, String> {
    let (mut ok, mut broken, mut unsure) = (0, 0, 0);
    let (mut open, by_hand): (Vec<&Resource>, Vec<&Resource>) = catalog
        .resources
        .values()
        .filter(|r| r.id.contains(only) && r.status == Status::Active)
        .partition(|r| web.permits(&r.url));
    open.sort_by_key(|r| (&r.verified_on, &r.id));
    for r in open.into_iter().take(limit) {
        match web.get(&r.url) {
            Ok(p) if matches!(p.status, 404 | 410) => {
                broken += 1;
                println!("broken   {} HTTP {} {}", r.id, p.status, r.url);
                if apply {
                    let gone = Resource {
                        status: Status::Unavailable,
                        status_note: Some(format!("The page returned HTTP {}.", p.status)),
                        ..r.clone()
                    };
                    let home = catalog
                        .domains_of(r)
                        .first()
                        .map_or_else(String::new, |d| d.to_string());
                    store::upsert_resource(data, &home, gone)?;
                }
            }
            Ok(p) if p.status != 200 => {
                unsure += 1;
                println!("unsure   {} HTTP {} {}", r.id, p.status, r.url);
            }
            Ok(p) => {
                let title = html::title(&p.body);
                if p.final_url != r.url {
                    unsure += 1;
                    println!("moved    {} {} -> {}", r.id, r.url, p.final_url);
                } else if !same_title(&r.title, &title) {
                    // Single-page apps answer 200 for anything, so an
                    // unexpected title is not proof that the link works.
                    unsure += 1;
                    println!("untitled {} page says \"{title}\"", r.id);
                } else {
                    ok += 1;
                }
            }
            Err(e) => {
                unsure += 1;
                println!("unsure   {} {e}", r.id);
            }
        }
    }
    for r in &by_hand {
        println!("by hand  {} {}", r.id, r.url);
    }
    println!(
        "{ok} confirmed, {broken} broken, {unsure} need a person to look, {} to open by hand",
        by_hand.len()
    );
    Ok(broken == 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titles_and_slugs() {
        assert!(same_title(
            "AWS Cloud Practitioner Essentials",
            "AWS Cloud Practitioner Essentials - AWS Skill Builder"
        ));
        assert!(!same_title("Getting Started with DynamoDB", "Home - AWS Skill Builder"));
        assert_eq!(slug("Intro to AWS: IoT & More!"), "intro-to-aws-iot-more");
    }
}
