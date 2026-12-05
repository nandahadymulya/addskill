//! Decides which team manifests `sync` accepts, as far as the manifest alone can
//! tell. The plugin schema mirrors these rules where JSON Schema can express them.

use crate::catalog::{portable_component, valid_slug};
use crate::install::{Reference, Target};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet};

pub(crate) const MAX_BYTES: u64 = 64 * 1024;
const MAX_DEPENDENCIES: usize = 64;
const SCHEMA: &str = "../../schemas/v1/plugin.schema.json";
const FIELDS: [&str; 5] = ["marketplace", "version", "skill", "domain", "expose"];

pub(crate) enum Selector {
    Skill(String),
    Domain(String),
}

pub(crate) struct Dependency {
    pub(crate) version: String,
    /// The release tag for `version`.
    pub(crate) tag: String,
    pub(crate) selector: Selector,
    /// `expose: true`, which keeps names and makes every selected skill visible.
    pub(crate) expose_all: bool,
    /// Upstream skill name to project name.
    pub(crate) aliases: BTreeMap<String, String>,
}

impl Dependency {
    pub(crate) fn target(&self) -> Target<'_> {
        match &self.selector {
            Selector::Skill(name) => Target::Skill(name),
            Selector::Domain(name) => Target::Domain(name),
        }
    }
}

fn named(value: &str, max: usize) -> bool {
    valid_slug(value, max) && portable_component(value)
}

/// Returns the dependencies, or every problem found without reading the catalog.
/// Fields that `sync` does not use are ignored.
pub(crate) fn read(bytes: &[u8]) -> Result<Vec<Dependency>, Vec<String>> {
    let manifest: Value =
        serde_json::from_slice(bytes).map_err(|e| vec![format!("Not valid JSON: {e}")])?;
    let mut problems = Vec::new();
    if manifest["$schema"] != SCHEMA {
        problems.push(format!("$schema must be {SCHEMA}"));
    }
    if !manifest["name"]
        .as_str()
        .is_some_and(|name| named(name, 64))
    {
        problems.push("name is not a valid name".into());
    }
    let entries = manifest["dependencies"]
        .as_array()
        .filter(|items| !items.is_empty() && items.len() <= MAX_DEPENDENCIES);
    if entries.is_none() {
        problems.push(format!(
            "Declare 1–{MAX_DEPENDENCIES} dependencies in the plugin manifest."
        ));
    }
    let mut dependencies = Vec::new();
    let mut names = BTreeSet::new();
    for (index, value) in entries.into_iter().flatten().enumerate() {
        let mut report =
            |problem: String| problems.push(format!("dependencies[{index}]: {problem}"));
        let Some(entry) = value.as_object() else {
            report("expected an object".into());
            continue;
        };
        let Some(dependency) = read_dependency(entry, &mut report) else {
            continue;
        };
        // A domain's other names are known only after it is fetched.
        let known: Vec<_> = match &dependency.selector {
            Selector::Skill(name) => vec![dependency.aliases.get(name).unwrap_or(name)],
            Selector::Domain(_) => dependency.aliases.values().collect(),
        };
        for name in known {
            if !names.insert(name.clone()) {
                report(format!("conflicting skill name {name}"));
            }
        }
        dependencies.push(dependency);
    }
    if problems.is_empty() {
        Ok(dependencies)
    } else {
        Err(problems)
    }
}

/// Returns the entry only when it has no problems.
fn read_dependency(
    entry: &Map<String, Value>,
    report: &mut dyn FnMut(String),
) -> Option<Dependency> {
    let mut valid = true;
    let mut fail = |problem: String| {
        valid = false;
        report(problem);
    };
    for key in entry.keys().filter(|key| !FIELDS.contains(&key.as_str())) {
        fail(format!("unknown field {key}"));
    }
    if entry.get("marketplace").and_then(Value::as_str) != Some("addskill") {
        fail("marketplace must be addskill".into());
    }
    let version = entry
        .get("version")
        .and_then(Value::as_str)
        .map(|version| (version, format!("v{version}")))
        .filter(|(_, tag)| Reference::tag(tag).is_ok());
    if version.is_none() {
        fail("version must be an exact stable version such as 0.1.0".into());
    }
    let selector = match (entry.get("skill"), entry.get("domain")) {
        (Some(skill), None) => match skill.as_str().filter(|name| named(name, 64)) {
            Some(name) => Some(Selector::Skill(name.into())),
            None => {
                fail("skill is not a valid name".into());
                None
            }
        },
        (None, Some(domain)) => match domain.as_str().filter(|name| named(name, 55)) {
            Some(name) => Some(Selector::Domain(name.into())),
            None => {
                fail("domain is not a valid name".into());
                None
            }
        },
        _ => {
            fail("select exactly one skill or domain".into());
            None
        }
    };
    let mut aliases = BTreeMap::new();
    let expose_all = match entry.get("expose") {
        None => false,
        Some(Value::Bool(all)) => *all,
        Some(Value::Object(map)) if !map.is_empty() => {
            for (name, alias) in map {
                if !valid_slug(name, 64) {
                    fail(format!("expose names {name}, which is not a skill name"));
                } else if matches!(&selector, Some(Selector::Skill(skill)) if skill != name) {
                    fail(format!(
                        "expose names {name}, which this dependency does not select"
                    ));
                }
                match alias.as_str().filter(|alias| named(alias, 64)) {
                    Some(alias) => {
                        aliases.insert(name.clone(), alias.to_owned());
                    }
                    None => fail(format!("alias for {name} is not a valid name")),
                }
            }
            false
        }
        Some(_) => {
            fail("expose must be true, false, or a nonempty alias map".into());
            false
        }
    };
    let (version, tag) = version?;
    let selector = selector?;
    valid.then(|| Dependency {
        version: version.into(),
        tag,
        selector,
        expose_all,
        aliases,
    })
}
