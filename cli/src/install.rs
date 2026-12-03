use crate::args::{Client, InstallArgs, InstallTarget};
use crate::{valid_slug, Result};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

const UPSTREAM: &str = "https://github.com/nandahadymulya/addskill.git";
const MAX_FILE: usize = 8 * 1024 * 1024;
const MAX_INSTALL: usize = 32 * 1024 * 1024;

enum Target<'a> {
    Skill(&'a str),
    Domain(&'a str),
}

pub struct Install<'a> {
    target: Target<'a>,
    client: Client,
    rev: &'a str,
    source: Option<&'a Path>,
}

impl<'a> Install<'a> {
    pub fn new(args: &'a InstallArgs) -> Result<Self> {
        let target = match (&args.skill, &args.target) {
            (Some(name), None) if valid_slug(name, 64) => Target::Skill(name),
            (None, Some(InstallTarget::Domain { name })) if valid_slug(name, 55) => {
                Target::Domain(name)
            }
            _ => return Err("Choose one lowercase skill name or use install domain <name>. Run addskill install --help for examples.".into()),
        };
        let (Some(client), Some(rev)) = (args.client, args.rev.as_deref()) else {
            return Err(
                "Install needs --client and --rev <full Git commit SHA>. Run addskill install --help for the client list.".into(),
            );
        };
        if rev.len() != 40
            || !rev
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
        {
            return Err("--rev must be a full lowercase Git commit SHA.".into());
        }
        Ok(Self {
            target,
            client,
            rev,
            source: args.source.as_deref(),
        })
    }

    pub fn run(&self, project: &Path) -> Result<()> {
        let client_dir = self.client.directory();
        let source = match self.source {
            Some(path) => {
                let path = std::path::absolute(project.join(path))
                    .map_err(|e| format!("--source must be a local Git repository: {e}"))?;
                if !path.is_dir() {
                    return Err("--source must be a local Git repository directory.".into());
                }
                path.into_os_string()
            }
            None => UPSTREAM.into(),
        };
        let temp = tempfile::tempdir().map_err(|e| e.to_string())?;
        git(temp.path(), &["init", "--bare", "--quiet", "--template="])?;
        let source = source.to_str().ok_or("Expected a UTF-8 Git source path.")?;
        git(
            temp.path(),
            &[
                "fetch",
                "--quiet",
                "--depth=1",
                "--no-tags",
                "--no-recurse-submodules",
                "--",
                source,
                self.rev,
            ],
        )?;
        let resolved = git(
            temp.path(),
            &["rev-parse", "--verify", "FETCH_HEAD^{commit}"],
        )?;
        if std::str::from_utf8(&resolved).map(str::trim_end) != Ok(self.rev) {
            return Err("The fetched commit did not match --rev.".into());
        }
        let skills = self.read_skills(temp.path())?;
        let client_path = project.join(client_dir);
        let skills_path = client_path.join("skills");
        ensure_dir(&client_path)?;
        ensure_dir(&skills_path)?;
        for name in skills.keys() {
            require_absent(&skills_path.join(name))?;
        }

        let mut created = Vec::new();
        let result = (|| {
            for (name, files) in skills {
                let dest = skills_path.join(name);
                fs::create_dir(&dest)
                    .map_err(|e| format!("Cannot create {}: {e}", dest.display()))?;
                created.push(dest.clone());
                for (path, (bytes, executable)) in files {
                    let path = dest.join(path);
                    fs::create_dir_all(path.parent().expect("skill file always has a parent"))
                        .map_err(|e| e.to_string())?;
                    let mut file = OpenOptions::new()
                        .create_new(true)
                        .write(true)
                        .open(&path)
                        .map_err(|e| format!("Cannot create {}: {e}", path.display()))?;
                    file.write_all(&bytes)
                        .map_err(|e| format!("Cannot write {}: {e}", path.display()))?;
                    set_executable(&file, executable)
                        .map_err(|e| format!("Cannot set mode on {}: {e}", path.display()))?;
                }
            }
            Ok(())
        })();
        if let Err(error) = result {
            let mut cleanup_failed = Vec::new();
            for path in &created {
                if let Err(e) = fs::remove_dir_all(path) {
                    cleanup_failed.push(format!("{}: {e}", path.display()));
                }
            }
            if cleanup_failed.is_empty() {
                return Err(error);
            }
            return Err(format!(
                "{error} Cleanup failed: {}",
                cleanup_failed.join("; ")
            ));
        }
        let client = self.client.label();
        match self.target {
            Target::Skill(name) => println!("Installed {name} for {client}"),
            Target::Domain(name) => println!(
                "Installed {} skills from {name} for {client}",
                created.len()
            ),
        }
        for path in created {
            println!(
                "  Path: {}",
                path.strip_prefix(project).unwrap_or(&path).display()
            );
        }
        println!("  Commit: {}", self.rev);
        Ok(())
    }

    fn read_skills(&self, repo: &Path) -> Result<SkillFiles> {
        let source = format!("{}:marketplace.json", self.rev);
        let size = git(repo, &["cat-file", "-s", &source])?;
        if std::str::from_utf8(&size)
            .ok()
            .and_then(|size| size.trim().parse::<usize>().ok())
            .is_none_or(|size| size > MAX_FILE)
        {
            return Err("Invalid marketplace.json size.".into());
        }
        let marketplace: Value =
            serde_json::from_slice(&git(repo, &["cat-file", "blob", &source])?)
                .map_err(|e| format!("Invalid marketplace.json: {e}"))?;
        let values = marketplace["plugins"]
            .as_array()
            .ok_or("Expected a marketplace plugins list.")?;
        let mut domains = BTreeSet::new();
        for value in values {
            let domain = value
                .as_str()
                .filter(|domain| valid_slug(domain, 55))
                .ok_or("Invalid marketplace domain.")?;
            if !domains.insert(domain) {
                return Err(format!("Duplicate marketplace domain: {domain}"));
            }
        }
        if let Target::Domain(domain) = self.target {
            if !domains.contains(domain) {
                return Err(format!("Domain {domain} is not listed in the marketplace."));
            }
            domains.retain(|name| *name == domain);
        }
        let mut matched = BTreeMap::new();
        let mut total = 0usize;
        for domain in domains {
            let prefix = format!("plugins/{domain}/skills/");
            let files = git(
                repo,
                &["ls-tree", "-r", "-l", "-z", self.rev, "--", &prefix],
            )?;
            let mut domain_skills: SkillFiles = BTreeMap::new();
            for record in files.split(|b| *b == 0).filter(|r| !r.is_empty()) {
                let record =
                    std::str::from_utf8(record).map_err(|_| "Invalid UTF-8 skill path.")?;
                let (meta, path) = record.split_once('\t').ok_or("Invalid Git tree entry.")?;
                let (name, relative) = path
                    .strip_prefix(&prefix)
                    .and_then(|path| path.split_once('/'))
                    .ok_or("Invalid skill path.")?;
                if matches!(self.target, Target::Skill(desired) if name != desired) {
                    continue;
                }
                if !valid_slug(name, 64) || !portable_component(name) || !safe_relative(relative) {
                    return Err(format!("Invalid bundled path: {path}"));
                }
                let fields: Vec<_> = meta.split_ascii_whitespace().collect();
                let [mode @ ("100644" | "100755"), "blob", object, size] = fields.as_slice() else {
                    return Err(format!("Only regular files may be installed: {path}"));
                };
                let size = size
                    .parse::<usize>()
                    .ok()
                    .filter(|size| *size <= MAX_FILE)
                    .ok_or_else(|| format!("Bundled file exceeds size limit: {path}"))?;
                total += size;
                if total > MAX_INSTALL {
                    return Err("Selected skills exceed the total size limit.".into());
                }
                let bytes = git(repo, &["cat-file", "blob", object])?;
                domain_skills
                    .entry(name.into())
                    .or_default()
                    .insert(relative.into(), (bytes, *mode == "100755"));
            }
            for (name, files) in domain_skills {
                if !files.contains_key(Path::new("SKILL.md")) {
                    return Err(format!("{name} is missing SKILL.md."));
                }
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
}

type Files = BTreeMap<PathBuf, (Vec<u8>, bool)>;
type SkillFiles = BTreeMap<String, Files>;

#[cfg(unix)]
fn set_executable(file: &fs::File, executable: bool) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    if executable {
        let current = file.metadata()?.permissions().mode();
        file.set_permissions(fs::Permissions::from_mode(
            current | ((current & 0o444) >> 2),
        ))?;
    }
    Ok(())
}

#[cfg(not(unix))]
fn set_executable(_file: &fs::File, _executable: bool) -> std::io::Result<()> {
    Ok(())
}

fn git(root: &Path, args: &[&str]) -> Result<Vec<u8>> {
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

fn safe_relative(path: &str) -> bool {
    path.split('/').all(portable_component)
}

fn portable_component(name: &str) -> bool {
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

#[cfg(windows)]
fn is_real_dir(meta: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    const REPARSE_POINT: u32 = 0x400;
    meta.is_dir() && meta.file_attributes() & REPARSE_POINT == 0
}

#[cfg(not(windows))]
fn is_real_dir(meta: &fs::Metadata) -> bool {
    meta.is_dir()
}

fn ensure_dir(path: &Path) -> Result<()> {
    match fs::symlink_metadata(path) {
        Ok(meta) if is_real_dir(&meta) => Ok(()),
        Ok(_) => Err(format!("Expected a real directory at {}.", path.display())),
        Err(e) if e.kind() == ErrorKind::NotFound => {
            fs::create_dir(path).map_err(|e| format!("Cannot create {}: {e}", path.display()))
        }
        Err(e) => Err(format!("Cannot check {}: {e}", path.display())),
    }
}

fn require_absent(path: &Path) -> Result<()> {
    match fs::symlink_metadata(path) {
        Ok(_) => Err(format!(
            "{} already exists; refusing to overwrite it.",
            path.display()
        )),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
        Err(e) => Err(format!("Cannot check {}: {e}", path.display())),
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
