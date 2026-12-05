//! Decides what an installable catalog is, for a Git commit or a working directory.

use crate::install::{Target, PIN_FILE};
use crate::sync::adjust;
use crate::Result;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::Command;

const MAX_FILE: usize = 8 * 1024 * 1024;
pub(crate) const MAX_INSTALL: usize = 32 * 1024 * 1024;
const NOTICES: [&str; 2] = ["LICENSE", "NOTICE"];
/// `addskill install <name>` reads these as subcommands.
const RESERVED_SKILLS: [&str; 2] = ["domain", "help"];

pub(crate) type Files = BTreeMap<PathBuf, (Vec<u8>, bool)>;
pub(crate) type SkillFiles = BTreeMap<String, Files>;

/// Receives each problem. Returning the error stops at the first one.
type Report<'a> = dyn FnMut(String) -> Result<()> + 'a;

pub(crate) fn valid_slug(value: &str, limit: usize) -> bool {
    value.len() <= limit
        && value.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
        && value.split('-').all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        })
}

/// Whether a new skill may take this name.
pub(crate) fn publishable_skill_name(name: &str) -> bool {
    valid_slug(name, 64) && portable_component(name) && !RESERVED_SKILLS.contains(&name)
}

fn safe_relative(path: &str) -> bool {
    path.split('/').all(portable_component)
}

pub(crate) fn portable_component(name: &str) -> bool {
    if name.is_empty()
        || name.ends_with([' ', '.'])
        || name.eq_ignore_ascii_case(".git")
        || name.contains(['<', '>', ':', '"', '\\', '|', '?', '*'])
        || name.chars().any(char::is_control)
    {
        return false;
    }
    let stem = name
        .split('.')
        .next()
        .unwrap_or_default()
        .trim_end()
        .to_ascii_uppercase();
    !matches!(
        stem.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) && !["COM", "LPT"].into_iter().any(|prefix| {
        stem.strip_prefix(prefix).is_some_and(|unit| {
            matches!(
                unit,
                "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
            )
        })
    })
}

pub(crate) struct Entry {
    path: String,
    /// The executable bit of a regular file; `None` for anything else.
    executable: Option<bool>,
    size: usize,
    object: String,
}

/// The files of one catalog revision.
pub(crate) trait Tree {
    /// Files at or under `path`, as Git records them.
    fn list(&self, path: &str) -> Result<Vec<Entry>>;
    fn read(&self, entry: &Entry) -> Result<Vec<u8>>;
}

pub(crate) struct CommitTree<'a> {
    pub(crate) repo: &'a Path,
    pub(crate) commit: &'a str,
}

impl Tree for CommitTree<'_> {
    fn list(&self, path: &str) -> Result<Vec<Entry>> {
        let output = git(
            self.repo,
            &["ls-tree", "-r", "-l", "-z", self.commit, "--", path],
        )?;
        output
            .split(|b| *b == 0)
            .filter(|record| !record.is_empty())
            .map(|record| {
                let record =
                    std::str::from_utf8(record).map_err(|_| "Invalid UTF-8 skill path.")?;
                let (meta, path) = record.split_once('\t').ok_or("Invalid Git tree entry.")?;
                let fields: Vec<_> = meta.split_ascii_whitespace().collect();
                let [mode, _, object, size] = fields.as_slice() else {
                    return Err("Invalid Git tree entry.".into());
                };
                Ok(Entry {
                    path: path.into(),
                    executable: match *mode {
                        "100644" => Some(false),
                        "100755" => Some(true),
                        _ => None,
                    },
                    size: size.parse().unwrap_or(0),
                    object: (*object).into(),
                })
            })
            .collect()
    }

    fn read(&self, entry: &Entry) -> Result<Vec<u8>> {
        git(self.repo, &["cat-file", "blob", &entry.object])
    }
}

/// A checkout as Git would commit it: tracked files and untracked files that
/// are not ignored. It uses the contributor's Git settings, including their
/// ignore rules.
pub(crate) struct WorkingTree<'a> {
    pub(crate) root: &'a Path,
}

impl Tree for WorkingTree<'_> {
    fn list(&self, path: &str) -> Result<Vec<Entry>> {
        let output = Command::new("git")
            .current_dir(self.root)
            .args(["ls-files", "-z", "--cached", "--others"])
            .args(["--exclude-standard", "--", path])
            .output()
            .map_err(|e| format!("Could not start Git: {e}"))?;
        if !output.status.success() {
            return Err(format!(
                "Git ls-files failed: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            ));
        }
        let mut paths = BTreeSet::new();
        for record in output.stdout.split(|b| *b == 0).filter(|r| !r.is_empty()) {
            paths.insert(std::str::from_utf8(record).map_err(|_| "Invalid UTF-8 skill path.")?);
        }
        let mut entries = Vec::new();
        for path in paths {
            let meta = match fs::symlink_metadata(self.root.join(path)) {
                Ok(meta) => meta,
                // Deleted in the working directory.
                Err(e) if e.kind() == ErrorKind::NotFound => continue,
                Err(e) => return Err(format!("Cannot check {path}: {e}")),
            };
            entries.push(Entry {
                path: path.into(),
                executable: meta.is_file().then(|| is_executable(&meta)),
                size: usize::try_from(meta.len()).unwrap_or(usize::MAX),
                object: String::new(),
            });
        }
        Ok(entries)
    }

    fn read(&self, entry: &Entry) -> Result<Vec<u8>> {
        fs::read(self.root.join(&entry.path))
            .map_err(|e| format!("Cannot read {}: {e}", entry.path))
    }
}

#[cfg(unix)]
fn is_executable(meta: &fs::Metadata) -> bool {
    use std::os::unix::fs::PermissionsExt;
    meta.permissions().mode() & 0o111 != 0
}

#[cfg(not(unix))]
fn is_executable(_: &fs::Metadata) -> bool {
    false
}

fn read_domains(tree: &dyn Tree, report: &mut Report<'_>) -> Result<BTreeSet<String>> {
    let entry = tree
        .list("marketplace.json")?
        .into_iter()
        .find(|entry| entry.path == "marketplace.json")
        .ok_or("Missing marketplace.json.")?;
    if entry.executable.is_none() {
        return Err("Expected a regular marketplace.json.".into());
    }
    if entry.size > MAX_FILE {
        return Err("Invalid marketplace.json size.".into());
    }
    let marketplace: Value = serde_json::from_slice(&tree.read(&entry)?)
        .map_err(|e| format!("Invalid marketplace.json: {e}"))?;
    let values = marketplace["plugins"]
        .as_array()
        .ok_or("Expected a marketplace plugins list.")?;
    let mut domains = BTreeSet::new();
    for value in values {
        match domain_name(value) {
            Ok(domain) => {
                if !domains.insert(domain.to_owned()) {
                    report(format!("Duplicate marketplace domain: {domain}"))?;
                }
            }
            Err(error) => report(error)?,
        }
    }
    Ok(domains)
}

fn domain_name(value: &Value) -> Result<&str> {
    let domain = if let Some(legacy) = value.as_str() {
        legacy
    } else {
        let domain = value["source"]
            .as_str()
            .and_then(|source| source.strip_prefix("./plugins/"))
            .ok_or("Invalid marketplace plugin source; use ./plugins/<domain>.")?;
        if value["name"]
            .as_str()
            .and_then(|name| name.strip_prefix("addskill-"))
            != Some(domain)
        {
            return Err("Marketplace plugin name does not match its source.".into());
        }
        domain
    };
    if !valid_slug(domain, 55) {
        return Err(format!("Invalid marketplace domain: {domain}"));
    }
    Ok(domain)
}

/// Reads one domain's skills, or only the skill named `wanted`.
fn read_domain(
    tree: &dyn Tree,
    domain: &str,
    wanted: Option<&str>,
    total: &mut usize,
    report: &mut Report<'_>,
) -> Result<SkillFiles> {
    let prefix = format!("plugins/{domain}/skills/");
    let mut skills = SkillFiles::new();
    for entry in tree.list(&prefix)? {
        let path = &entry.path;
        let Some((name, relative)) = path
            .strip_prefix(&prefix)
            .and_then(|path| path.split_once('/'))
        else {
            report(format!("Invalid skill path: {path}"))?;
            continue;
        };
        if wanted.is_some_and(|wanted| wanted != name) {
            continue;
        }
        if !valid_slug(name, 64)
            || !portable_component(name)
            || !safe_relative(relative)
            || relative
                .split('/')
                .any(|p| p.eq_ignore_ascii_case(PIN_FILE))
        {
            report(format!("Invalid bundled path: {path}"))?;
            continue;
        }
        let Some(executable) = entry.executable else {
            report(format!("Only regular files may be installed: {path}"))?;
            continue;
        };
        if entry.size > MAX_FILE {
            report(format!("Bundled file exceeds size limit: {path}"))?;
            continue;
        }
        let before = *total;
        *total += entry.size;
        if before <= MAX_INSTALL && *total > MAX_INSTALL {
            report(format!(
                "plugins/{domain}/skills exceeds the total size limit."
            ))?;
        }
        skills
            .entry(name.into())
            .or_default()
            .insert(relative.into(), (tree.read(&entry)?, executable));
    }
    for (name, files) in &skills {
        if !files.contains_key(Path::new("SKILL.md")) {
            report(format!("{prefix}{name} is missing SKILL.md."))?;
        }
    }
    Ok(skills)
}

/// Reads the skills a target selects, stopping at the first problem.
pub(crate) fn read_skills(target: &Target<'_>, tree: &dyn Tree) -> Result<SkillFiles> {
    let stop: &mut Report<'_> = &mut Err;
    let mut domains = read_domains(tree, stop)?;
    let wanted = match *target {
        Target::Skill(name) => Some(name),
        Target::Domain(domain) => {
            if !domains.contains(domain) {
                return Err(format!("Domain {domain} is not listed in the marketplace."));
            }
            domains.retain(|name| name == domain);
            None
        }
    };
    let mut matched = SkillFiles::new();
    let mut total = 0;
    for domain in domains {
        for (name, files) in read_domain(tree, &domain, wanted, &mut total, stop)? {
            if matched.insert(name.clone(), files).is_some() {
                return Err(format!("Duplicate skill in marketplace: {name}"));
            }
        }
    }
    if matched.is_empty() {
        return Err("No matching skill in the selected marketplace revision.".into());
    }
    Ok(matched)
}

/// The upstream license files that `install` and `sync` copy into each skill.
pub(crate) fn read_notices(tree: &dyn Tree) -> Result<Files> {
    let mut notices = Files::new();
    for name in NOTICES {
        let Some(entry) = tree.list(name)?.into_iter().next() else {
            continue;
        };
        if entry.path != name || entry.executable.is_none() {
            return Err(format!("Expected a regular upstream {name}."));
        }
        if entry.size > MAX_FILE {
            return Err(format!("Invalid upstream {name}."));
        }
        notices.insert(notice_path(name), (tree.read(&entry)?, false));
    }
    Ok(notices)
}

fn notice_path(name: &str) -> PathBuf {
    Path::new("licenses").join("addskill").join(name)
}

pub(crate) struct Check {
    pub(crate) skills: usize,
    pub(crate) problems: Vec<String>,
}

/// Lists everything that would stop a skill or a listed domain from being
/// installed or synced. Files already in a user's project are not considered.
pub(crate) fn check(tree: &dyn Tree) -> Check {
    let mut problems = Vec::new();
    let skills = collect(tree, &mut problems).unwrap_or_else(|error| {
        problems.push(error);
        0
    });
    Check { skills, problems }
}

fn collect(tree: &dyn Tree, problems: &mut Vec<String>) -> Result<usize> {
    let mut keep = |problem| {
        problems.push(problem);
        Ok(())
    };
    let domains = read_domains(tree, &mut keep)?;
    let notices = read_notices(tree).or_else(|error| keep(error).map(|()| Files::new()))?;
    let notice_size: usize = notices.values().map(|(bytes, _)| bytes.len()).sum();
    let mut names = BTreeSet::new();
    let mut count = 0;
    for domain in domains {
        let prefix = format!("plugins/{domain}/skills");
        let mut total = 0;
        let skills = read_domain(tree, &domain, None, &mut total, &mut keep)?;
        if skills.is_empty() {
            keep(format!("{prefix} has no skills."))?;
        }
        if total <= MAX_INSTALL && total + skills.len() * notice_size > MAX_INSTALL {
            keep(format!(
                "{prefix} exceeds the total size limit once license notices are added."
            ))?;
        }
        for (name, mut files) in skills {
            count += 1;
            if !names.insert(name.clone()) {
                keep(format!(
                    "Duplicate skill in marketplace: {name} ({prefix}/{name})"
                ))?;
            }
            if RESERVED_SKILLS.contains(&name.as_str()) {
                keep(format!(
                    "{prefix}/{name}: the name is reserved by addskill install."
                ))?;
            }
            for notice in notices.keys().filter(|path| files.contains_key(*path)) {
                keep(format!(
                    "{prefix}/{name}/{} is reserved for the license notice added at install.",
                    notice.display()
                ))?;
            }
            if files.contains_key(Path::new("SKILL.md")) {
                // An alias for Claude exercises every rewrite that sync applies.
                if let Err(error) = adjust(&mut files, &name, "alias-probe", Some(true)) {
                    keep(format!("{prefix}/{name}/SKILL.md: {error}"))?;
                }
            }
        }
    }
    Ok(count)
}

/// Runs Git without the user's configuration, for reading untrusted sources.
pub(crate) fn git(root: &Path, args: &[&str]) -> Result<Vec<u8>> {
    let path = std::env::var_os("PATH").unwrap_or_default();
    let mut git = Command::new("git");
    git.env_clear()
        .env("PATH", path)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", root.join("no-global-config"))
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_ALLOW_PROTOCOL", "https:file");
    #[cfg(windows)]
    if let Some(system_root) = std::env::var_os("SystemRoot") {
        git.env("SystemRoot", system_root);
    }
    let output = git.current_dir(root).args(args).output().map_err(|e| {
        if e.kind() == ErrorKind::NotFound {
            "Git is required to install skills. Install Git and retry.".into()
        } else {
            format!("Could not start Git: {e}")
        }
    })?;
    if output.status.success() {
        Ok(output.stdout)
    } else {
        Err(format!(
            "Git {} failed: {}",
            args[0],
            String::from_utf8_lossy(&output.stderr).trim()
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::safe_relative;

    #[test]
    fn rejects_paths_that_cannot_be_written_portably() {
        for path in ["references/CON.md", "assets/LPT1.svg", "notes. ", "bad?.md"] {
            assert!(!safe_relative(path), "{path}");
        }
        assert!(safe_relative("references/format.md"));
    }
}
