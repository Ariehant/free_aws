//! Prints a plan: `cargo run -p store --example show_plan -- goal [known,skills] [finished,resources]`
use pathway_core::engine::*;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let c = store::load(std::path::Path::new("data")).unwrap();
    let list = |i: usize| a.get(i).map_or(vec![], |s| s.split(',').map(String::from).collect());
    let req = Request {
        goals: list(0),
        known: list(1),
        completed_resources: list(2),
        minutes_per_week: 300,
        ..Request::default()
    };
    let p = plan(&c, &req).unwrap();
    for s in &p.steps {
        println!(
            "w{:<3} {:?} {} [{}] {}min{}",
            s.start_week,
            s.kind,
            s.title,
            s.skills.join(","),
            s.minutes,
            if s.minutes_published { "" } else { "?" }
        );
    }
    println!(
        "{} weeks, {} ({} assumed); gaps {}",
        p.total_weeks,
        hours(p.total_minutes),
        hours(p.assumed_minutes),
        p.gaps.len()
    );
}
