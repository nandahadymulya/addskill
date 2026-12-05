use crate::args::{Client, SyncArgs};
use crate::catalog::{portable_component, valid_slug, Files, MAX_INSTALL};
use crate::install::{
    ensure_dir, fetch_snapshot, is_real_dir, require_absent, write_files, Reference, Target,
};
use crate::Result;
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{ErrorKind, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const MAX_MANIFEST: u64 = 64 * 1024;
const MAX_DEPENDENCIES: usize = 64;

fn read_bounded(reader: impl Read) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    reader
        .take(MAX_MANIFEST + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| format!("Cannot read manifest: {e}"))?;
    if bytes.len() as u64 > MAX_MANIFEST {
        return Err("Manifest exceeds 64 KiB.".into());
    }
    Ok(bytes)
}

fn github_contents(url: &str) -> Result<String> {
    let invalid = "Use a GitHub file URL ending in .json, preferably a commit permalink.";
    let path = url.strip_prefix("https://github.com/").ok_or(invalid)?;
    let mut parts = path.split('/');
    let [Some(owner), Some(repo), Some("blob"), Some(reference)] =
        [parts.next(), parts.next(), parts.next(), parts.next()]
    else {
        return Err(invalid.into());
    };
    let safe = |part: &str| {
        !part.is_empty()
            && part != "."
            && part != ".."
            && part
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"-_.".contains(&c))
    };
    let file: Vec<_> = parts.collect();
    if path.len() > 2048
        || !safe(owner)
        || !safe(repo)
        || !safe(reference)
        || file.is_empty()
        || !file.iter().all(|part| safe(part))
        || !file.last().is_some_and(|last| last.ends_with(".json"))
    {
        return Err(invalid.into());
    }
    Ok(format!(
        "repos/{owner}/{repo}/contents/{}?ref={reference}",
        file.join("/")
    ))
}

fn read_manifest(input: &str, root: &Path) -> Result<Vec<u8>> {
    if input.contains("://") {
        let endpoint = github_contents(input)?;
        let mut gh = Command::new("gh")
            .args([
                "api",
                "--hostname",
                "github.com",
                "-H",
                "Accept: application/vnd.github.raw+json",
            ])
            .arg(endpoint)
            .env("GH_PROMPT_DISABLED", "1")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| {
                if e.kind() == ErrorKind::NotFound {
                    "GitHub links require gh. Install GitHub CLI and run gh auth login.".into()
                } else {
                    format!("Could not start gh: {e}")
                }
            })?;
        let output = read_bounded(gh.stdout.take().expect("stdout is piped"));
        if output.is_err() {
            let _ = gh.kill();
        }
        let status = gh.wait().map_err(|e| e.to_string())?;
        let bytes = output?;
        if !status.success() {
            return Err("Could not read the GitHub manifest. Check the link and your GitHub read access (gh auth status).".into());
        }
        return Ok(bytes);
    }
    let path = root.join(input);
    let meta =
        fs::symlink_metadata(&path).map_err(|e| format!("Cannot open {}: {e}", path.display()))?;
    if !meta.is_file() {
        return Err("Expected a regular manifest file.".into());
    }
    read_bounded(fs::File::open(&path).map_err(|e| format!("Cannot open {}: {e}", path.display()))?)
}

fn dependency_value<'a>(entry: &'a Map<String, Value>, key: &str) -> Result<Option<&'a str>> {
    entry
        .get(key)
        .map(|value| {
            value
                .as_str()
                .ok_or_else(|| format!("{key} must be a string."))
        })
        .transpose()
}

fn named(value: &str, max: usize) -> bool {
    valid_slug(value, max) && portable_component(value)
}

pub(crate) fn adjust(
    files: &mut Files,
    original: &str,
    alias: &str,
    claude: bool,
    exposed: bool,
) -> Result<()> {
    if original == alias && !claude {
        return Ok(());
    }
    let (raw, _) = files
        .get_mut(Path::new("SKILL.md"))
        .ok_or("Missing SKILL.md.")?;
    let text = std::str::from_utf8(raw).map_err(|_| "SKILL.md must be UTF-8.")?;
    let text = text.replace("\r\n", "\n");
    let (front, body) = text
        .strip_prefix("---\n")
        .and_then(|s| s.split_once("\n---\n"))
        .ok_or("Missing SKILL.md frontmatter.")?;
    let mut name_found = false;
    let mut out = String::from("---\n");
    for line in front.lines() {
        if let Some(value) = line.strip_prefix("name:") {
            let value = value.trim();
            let value = value
                .strip_prefix('"')
                .and_then(|s| s.strip_suffix('"'))
                .or_else(|| value.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')))
                .unwrap_or(value);
            if name_found || value != original {
                return Err(format!("Unexpected SKILL.md name for {original}."));
            }
            name_found = true;
            out.push_str(&format!("name: {alias}\n"));
        } else if !line.starts_with("user-invocable:") || !claude {
            out.push_str(line);
            out.push('\n');
        }
    }
    if !name_found {
        return Err(format!(
            "{original} has no simple top-level name in SKILL.md."
        ));
    }
    if claude {
        out.push_str(&format!("user-invocable: {exposed}\n"));
    }
    out.push_str("---\n");
    out.push_str(body);
    *raw = out.into_bytes();
    Ok(())
}

fn ensure_existing_directory(path: &Path) -> Result<()> {
    match fs::symlink_metadata(path) {
        Ok(meta) if is_real_dir(&meta) => Ok(()),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
        Ok(_) => Err(format!("Expected a real directory at {}.", path.display())),
        Err(e) => Err(e.to_string()),
    }
}

struct Selected {
    upstream: String,
    version: String,
    commit: String,
    exposed: bool,
    files: Files,
}

fn select(
    root: &Path,
    input: &str,
    local_source: Option<&Path>,
) -> Result<BTreeMap<String, Selected>> {
    let manifest: Value = serde_json::from_slice(&read_manifest(input, root)?)
        .map_err(|e| format!("Invalid team manifest: {e}"))?;
    if manifest["$schema"] != "../../schemas/v1/plugin.schema.json"
        || !manifest["name"]
            .as_str()
            .is_some_and(|name| named(name, 64))
    {
        return Err("Expected an AddSkill v1 plugin manifest with a valid name.".into());
    }
    let entries = manifest["dependencies"]
        .as_array()
        .filter(|items| !items.is_empty() && items.len() <= MAX_DEPENDENCIES)
        .ok_or("Declare 1–64 dependencies in the plugin manifest.")?;
    let mut selected = BTreeMap::new();
    let mut bytes = 0;
    for value in entries {
        let entry = value
            .as_object()
            .ok_or("Expected an object in dependencies.")?;
        if entry
            .keys()
            .any(|k| !["marketplace", "version", "skill", "domain", "expose"].contains(&k.as_str()))
        {
            return Err("Unknown dependency field.".into());
        }
        if entry.get("marketplace").and_then(Value::as_str) != Some("addskill") {
            return Err(
                "This sync command only resolves dependencies from the addskill marketplace."
                    .into(),
            );
        }
        let version =
            dependency_value(entry, "version")?.ok_or("Dependency is missing version.")?;
        let tag = format!("v{version}");
        let reference = Reference::tag(&tag)?;
        let target = match (
            dependency_value(entry, "skill")?,
            dependency_value(entry, "domain")?,
        ) {
            (Some(name), None) if named(name, 64) => Target::Skill(name),
            (None, Some(name)) if named(name, 55) => Target::Domain(name),
            _ => return Err("A dependency must select exactly one valid skill or domain.".into()),
        };
        let expose = entry.get("expose");
        if expose.is_some_and(|v| !v.is_boolean() && !v.as_object().is_some_and(|o| !o.is_empty()))
        {
            return Err("expose must be true, false, or a nonempty alias map.".into());
        }
        let aliases = expose.and_then(Value::as_object);
        let source = fetch_snapshot(root, local_source, &reference, &target, true)?;
        if let Some(aliases) = aliases {
            for (name, alias) in aliases {
                if !source.skills.contains_key(name)
                    || !alias.as_str().is_some_and(|a| named(a, 64))
                {
                    return Err(format!("Invalid alias or unselected skill: {name}."));
                }
            }
        }
        for (upstream, mut files) in source.skills {
            let alias = aliases
                .and_then(|m| m.get(&upstream))
                .and_then(Value::as_str);
            let exposed = expose == Some(&Value::Bool(true)) || alias.is_some();
            let alias = alias.unwrap_or(&upstream).to_owned();
            if selected.contains_key(&alias) {
                return Err(format!("Conflicting skill name: {alias}."));
            }
            for (path, notice) in &source.notices {
                if files.insert(path.clone(), notice.clone()).is_some() {
                    return Err(format!(
                        "Skill contains a reserved notice path: {}.",
                        path.display()
                    ));
                }
            }
            bytes += files.values().map(|(data, _)| data.len()).sum::<usize>();
            if bytes > MAX_INSTALL {
                return Err("Selected dependencies exceed the total size limit.".into());
            }
            selected.insert(
                alias,
                Selected {
                    upstream,
                    version: version.into(),
                    commit: source.commit.clone(),
                    exposed,
                    files,
                },
            );
        }
    }
    Ok(selected)
}

struct Destination {
    directory: &'static str,
    skills: BTreeMap<String, Selected>,
}

pub(crate) struct Plan {
    root: PathBuf,
    destinations: Vec<Destination>,
}

impl Plan {
    pub(crate) fn prepare(
        root: &Path,
        input: &str,
        local_source: Option<&Path>,
        clients: &[Client],
    ) -> Result<Self> {
        if clients.is_empty() {
            return Err("Choose at least one client.".into());
        }
        let selected = select(root, input, local_source)?;
        let mut directories = BTreeSet::new();
        let mut destinations = Vec::new();
        for client in clients {
            let directory = client.directory();
            if !directories.insert(directory) {
                continue;
            }
            let mut skills = BTreeMap::new();
            for (alias, item) in &selected {
                let mut files = item.files.clone();
                adjust(
                    &mut files,
                    &item.upstream,
                    alias,
                    matches!(client, Client::Claude),
                    item.exposed,
                )?;
                skills.insert(
                    alias.clone(),
                    Selected {
                        upstream: item.upstream.clone(),
                        version: item.version.clone(),
                        commit: item.commit.clone(),
                        exposed: item.exposed,
                        files,
                    },
                );
            }
            destinations.push(Destination { directory, skills });
        }
        let plan = Self {
            root: root.to_owned(),
            destinations,
        };
        plan.check()?;
        Ok(plan)
    }

    fn check(&self) -> Result<()> {
        for dest in &self.destinations {
            let client = self.root.join(dest.directory);
            let skills = client.join("skills");
            ensure_existing_directory(&client)?;
            ensure_existing_directory(&skills)?;
            for name in dest.skills.keys() {
                require_absent(&skills.join(name))?;
            }
        }
        Ok(())
    }

    pub(crate) fn apply(&self) -> Result<()> {
        self.check()?;
        let mut created = Vec::new();
        let result = (|| {
            for dest in &self.destinations {
                let client = self.root.join(dest.directory);
                let skills = client.join("skills");
                ensure_dir(&client)?;
                ensure_dir(&skills)?;
                for (name, item) in &dest.skills {
                    let path = skills.join(name);
                    fs::create_dir(&path)
                        .map_err(|e| format!("Cannot create {}: {e}", path.display()))?;
                    created.push(path.clone());
                    write_files(&path, &item.files)?;
                }
            }
            Ok(())
        })();
        if let Err(error) = result {
            let failed: Vec<_> = created
                .iter()
                .filter(|dir| fs::remove_dir_all(dir).is_err())
                .collect();
            return if failed.is_empty() {
                Err(error)
            } else {
                Err(format!("{error} Could not clean up {failed:?}."))
            };
        }
        Ok(())
    }

    pub(crate) fn print(&self, verb: &str) {
        for dest in &self.destinations {
            for (alias, item) in &dest.skills {
                let path = Path::new(dest.directory).join("skills").join(alias);
                println!(
                    "{verb} {} {} → {} ({})",
                    item.upstream,
                    item.version,
                    path.display(),
                    item.commit
                );
            }
        }
    }
}

pub fn run(root: &Path, args: &SyncArgs) -> Result<()> {
    let plan = Plan::prepare(root, &args.manifest, args.source.as_deref(), &[args.client])?;
    if args.apply {
        plan.apply()?;
        plan.print("Installed");
    } else {
        plan.print("Would install");
        println!("Preview only. Add --apply to write files.");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::github_contents;

    #[test]
    fn restricts_authenticated_requests_to_github_file_links() {
        let url = "https://github.com/team/private/blob/main/plugins/brain/plugin.json";
        assert_eq!(
            github_contents(url).unwrap(),
            "repos/team/private/contents/plugins/brain/plugin.json?ref=main"
        );
        for bad in [
            "https://github.com.evil.invalid/team/private/blob/main/plugin.json",
            "https://github.com/team/private/blob/main/../plugin.json",
            "https://github.com/team/private/blob/main/plugin.json?ref=other",
            "https://github.com/team/private/tree/main/plugin.json",
            "https://github.com/team/private/blob/main/plugin.yaml",
        ] {
            assert!(github_contents(bad).is_err(), "{bad}");
        }
    }
}
