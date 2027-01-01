//! Reads and writes the TOML catalog on disk.

use pathway_core::date::Date;
use pathway_core::model::{Catalog, DomainFile, FamilyFile, GoalFile, Resource, ResourceFile, SCHEMA_VERSION};
use serde::de::DeserializeOwned;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub type Result<T> = std::result::Result<T, String>;

/// Load every record under `dir`. Files are read in name order so results do
/// not depend on the file system.
pub fn load(dir: &Path) -> Result<Catalog> {
    let mut catalog = Catalog::default();
    let families = dir.join("families.toml");
    if families.exists() {
        let file: FamilyFile = read(&families)?;
        version(&families, file.schema_version)?;
        catalog.families = file.families;
    }
    for path in toml_files(&dir.join("domains"))? {
        let file: DomainFile = read(&path)?;
        version(&path, file.schema_version)?;
        catalog.add_domain_file(file);
    }
    for path in toml_files(&dir.join("resources"))? {
        let file: ResourceFile = read(&path)?;
        version(&path, file.schema_version)?;
        catalog.add_resources(file.resources);
    }
    for path in toml_files(&dir.join("goals"))? {
        let file: GoalFile = read(&path)?;
        version(&path, file.schema_version)?;
        catalog.add_goal_file(file);
    }
    Ok(catalog)
}

fn version(path: &Path, found: u32) -> Result<()> {
    if found == SCHEMA_VERSION {
        return Ok(());
    }
    Err(format!(
        "{}: schema_version is {found}, this build reads {SCHEMA_VERSION}",
        path.display()
    ))
}

pub fn toml_files(dir: &Path) -> Result<Vec<PathBuf>> {
    let entries = fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut out: Vec<PathBuf> = entries
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "toml"))
        .collect();
    out.sort();
    Ok(out)
}

fn read<T: DeserializeOwned>(path: &Path) -> Result<T> {
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    toml::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}

/// Insert or replace a resource. An existing record is updated in the file
/// that holds it; a new one goes to `home`. Rewriting drops comments, so
/// resource files should not carry any that matter.
pub fn upsert_resource(dir: &Path, home: &str, resource: Resource) -> Result<PathBuf> {
    let dir = dir.join("resources");
    for path in toml_files(&dir)? {
        let mut file: ResourceFile = read(&path)?;
        if let Some(slot) = file.resources.iter_mut().find(|r| r.id == resource.id) {
            *slot = resource;
            return write(path, file);
        }
    }
    let path = dir.join(format!("{home}.toml"));
    let mut file = if path.exists() {
        read(&path)?
    } else {
        ResourceFile {
            schema_version: SCHEMA_VERSION,
            resources: Vec::new(),
        }
    };
    file.resources.push(resource);
    write(path, file)
}

fn write(path: PathBuf, mut file: ResourceFile) -> Result<PathBuf> {
    file.resources.sort_by(|a, b| a.id.cmp(&b.id));
    let text = toml::to_string_pretty(&file).map_err(|e| e.to_string())?;
    // Write beside the target, then rename, so a crash cannot truncate it.
    let tmp = path.with_extension("toml.tmp");
    fs::write(&tmp, text).map_err(|e| format!("{}: {e}", tmp.display()))?;
    fs::rename(&tmp, &path).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(path)
}

/// Today in UTC, or `SOURCE_DATE_EPOCH` when set, for reproducible builds.
pub fn today() -> Date {
    let seconds = std::env::var("SOURCE_DATE_EPOCH")
        .ok()
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or_else(|| SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs()));
    Date::from_days((seconds / 86_400) as i64)
}
