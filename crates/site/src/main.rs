//! Builds, measures and previews the static site.

mod generate;
mod serve;
mod size;
mod views;

use pathway_core::validate::{Severity, validate};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

const HELP: &str = "\
Usage: cargo site <command> [options]

  build    Generate the site into dist/
  serve    Preview dist/ on this computer
  size     Report download sizes and enforce the budget

Options:
  --base PATH      Path the site is served under, such as /free_aws (default: none)
  --origin URL     Public origin, such as https://example.org; adds a sitemap
  --out DIR        Output folder (default: dist)
  --port N         Port for serve (default: 8080)";

struct Options {
    base: String,
    origin: Option<String>,
    out: PathBuf,
    port: u16,
}

fn main() -> ExitCode {
    match run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<bool, String> {
    let mut args = std::env::args().skip(1);
    let command = args.next().unwrap_or_default();
    let mut o = Options {
        base: String::new(),
        origin: None,
        out: "dist".into(),
        port: 8080,
    };
    while let Some(flag) = args.next() {
        let value = args.next().ok_or(format!("{flag} needs a value"))?;
        match flag.as_str() {
            "--base" => o.base = base(&value)?,
            "--origin" => o.origin = Some(value.trim_end_matches('/').into()),
            "--out" => o.out = value.into(),
            "--port" => o.port = value.parse().map_err(|_| "--port needs a number")?,
            _ => return Err(format!("unknown option {flag}\n\n{HELP}")),
        }
    }
    match command.as_str() {
        "build" => build(&o).map(|()| true),
        "serve" => serve::serve(o.out, o.base, o.port).map(|()| true),
        "size" => size::report(&o.out),
        _ => {
            println!("{HELP}");
            Ok(command == "help" || command == "--help")
        }
    }
}

fn base(value: &str) -> Result<String, String> {
    let v = value.trim_matches('/');
    let ok = v
        .split('/')
        .all(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b)));
    match (v.is_empty(), ok) {
        (true, _) => Ok(String::new()),
        (_, true) => Ok(format!("/{v}")),
        _ => Err(format!("--base \"{value}\" is not a plain path")),
    }
}

fn build(o: &Options) -> Result<(), String> {
    let catalog = store::load(Path::new("data"))?;
    let errors: Vec<_> = validate(&catalog, store::today())
        .into_iter()
        .filter(|i| i.severity == Severity::Error)
        .collect();
    if let Some(first) = errors.first() {
        return Err(format!(
            "the catalog has {} errors, starting with {}: {}. Run `cargo catalog validate`.",
            errors.len(),
            first.record,
            first.message
        ));
    }
    let mut assets = Vec::new();
    collect(Path::new("web"), "", &mut assets)?;
    let engine = Path::new("target/engine");
    compile_engine(engine)?;
    collect(engine, "engine/", &mut assets)?;

    // Only ever replace a folder this tool made.
    if o.out.exists() {
        let ours = o.out.join(".nojekyll").exists() || fs::read_dir(&o.out).is_ok_and(|mut d| d.next().is_none());
        if !ours {
            return Err(format!(
                "{} exists and was not made by this tool; remove it or choose another --out",
                o.out.display()
            ));
        }
        fs::remove_dir_all(&o.out).map_err(|e| e.to_string())?;
    }
    // Marks the folder as ours even if generation stops half way.
    generate::write(&o.out.join(".nojekyll"), "")?;
    let pages = generate::Site {
        catalog: &catalog,
        base: o.base.clone(),
        origin: o.origin.clone(),
        out: o.out.clone(),
        assets,
    }
    .generate()?;
    println!("{pages} pages written to {}", o.out.display());
    Ok(())
}

/// Compile the engine to WebAssembly and generate its JavaScript loader.
fn compile_engine(out: &Path) -> Result<(), String> {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let status = Command::new(cargo)
        .args([
            "build",
            "--locked",
            "--quiet",
            "-p",
            "wasm",
            "--lib",
            "--profile",
            "wasm",
            "--target",
            "wasm32-unknown-unknown",
        ])
        .status()
        .map_err(|e| format!("cargo: {e}"))?;
    if !status.success() {
        return Err("compiling the engine failed; is the wasm32-unknown-unknown target installed?".into());
    }
    let _ = fs::remove_dir_all(out);
    wasm_bindgen_cli_support::Bindgen::new()
        .input_path("target/wasm32-unknown-unknown/wasm/wasm.wasm")
        .out_name("engine")
        .typescript(false)
        .remove_name_section(true)
        .remove_producers_section(true)
        .web(true)
        .and_then(|b| b.generate(out))
        .map_err(|e| format!("wasm-bindgen: {e:#}"))
}

fn collect(dir: &Path, prefix: &str, out: &mut Vec<(String, Vec<u8>)>) -> Result<(), String> {
    for e in fs::read_dir(dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .flatten()
    {
        let (path, name) = (e.path(), e.file_name().to_string_lossy().into_owned());
        if path.is_dir() {
            collect(&path, &format!("{prefix}{name}/"), out)?;
        } else {
            out.push((format!("{prefix}{name}"), fs::read(&path).map_err(|e| e.to_string())?));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn base_paths() {
        assert_eq!(super::base("/free_aws/").unwrap(), "/free_aws");
        assert_eq!(super::base("/").unwrap(), "");
        assert!(super::base("/a/../b\"").is_err());
        assert!(super::base("a//b").is_err());
    }
}
