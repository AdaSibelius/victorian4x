//! Definitions with some values of their rules changed, checked like any others.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{bail, Context as _};
use defs::{load_defs, Defs};
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::Value;

use super::options::Override;

pub fn load(data: &Path, set: &[Override]) -> anyhow::Result<Defs> {
    let defs = load_defs(data)?;
    if set.is_empty() {
        return Ok(defs);
    }
    let files = [
        ("ai", changed("ai", &defs.ai, set)?),
        ("budget", changed("budget", &defs.budget, set)?),
        ("diplomacy", changed("diplomacy", &defs.diplomacy, set)?),
    ];
    for Override { path, .. } in set {
        let file = path.split('.').next();
        if !files.iter().any(|(name, _)| Some(*name) == file) {
            bail!("cannot set {path}: only values of ai, budget, and diplomacy; for others give a changed copy of the data as --data");
        }
    }
    // Loading them from files is what checks them.
    let copy = Copy::of(data)?;
    for (name, text) in files {
        if let Some(text) = text {
            fs::write(copy.0.join(format!("{name}.ron")), text)?;
        }
    }
    let paths: Vec<&str> = set.iter().map(|change| change.path.as_str()).collect();
    load_defs(&copy.0).with_context(|| format!("with other values of {}", paths.join(", ")))
}

/// A copy of a data directory that goes away with this value.
struct Copy(PathBuf);

impl Copy {
    fn of(data: &Path) -> anyhow::Result<Self> {
        let name = format!("iron_ledger_measure_{}", std::process::id());
        let copy = Self(std::env::temp_dir().join(name));
        fs::create_dir(&copy.0).with_context(|| copy.0.display().to_string())?;
        for entry in fs::read_dir(data)? {
            let entry = entry?;
            if entry.path().is_file() {
                fs::copy(entry.path(), copy.0.join(entry.file_name()))?;
            }
        }
        Ok(copy)
    }
}

impl Drop for Copy {
    fn drop(&mut self) {
        if let Err(error) = fs::remove_dir_all(&self.0) {
            eprintln!("warning: {} is left over: {error}", self.0.display());
        }
    }
}

/// The text of the file `name` with everything set that belongs into it, or `None` if nothing does.
fn changed<T: Serialize + DeserializeOwned>(
    name: &str,
    rules: &T,
    set: &[Override],
) -> anyhow::Result<Option<String>> {
    let mut all = serde_json::to_value(rules)?;
    let mut any = false;
    for Override { path, value } in set {
        let mut keys = path.split('.');
        if keys.next() != Some(name) {
            continue;
        }
        let mut place = &mut all;
        for key in keys {
            let known = match &*place {
                Value::Object(fields) => fields.keys().cloned().collect::<Vec<_>>().join(", "),
                _ => String::from("nothing below it"),
            };
            place = place
                .get_mut(key)
                .with_context(|| format!("cannot set {path}: no `{key}`, only {known}"))?;
        }
        let new: Option<Value> = serde_json::from_str(value).ok();
        let new = new.filter(|new| {
            (new.is_number() && place.is_number()) || (new.is_boolean() && place.is_boolean())
        });
        *place = new.with_context(|| format!("cannot set {path} to {value}: it is {place}"))?;
        any = true;
    }
    if !any {
        return Ok(None);
    }
    let rules: T = serde_json::from_value(all).with_context(|| format!("values of {name}"))?;
    Ok(Some(ron::to_string(&rules)?))
}
