use crate::args::{InstallArgs, InstallTarget};
use crate::catalog::{self, git, valid_slug, CommitTree, Files, SkillFiles};
use crate::client::Client;
use crate::Result;
use serde_json::Value;
use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

const UPSTREAM: &str = "https://github.com/nandahadymulya/addskills.git";
pub(crate) const PIN_FILE: &str = ".addskill.json";

pub(crate) enum Target<'a> {
    Skill(&'a str),
    Domain(&'a str),
}

pub struct Install<'a> {
    target: Target<'a>,
    client: Client,
    reference: Reference<'a>,
    source: Option<&'a Path>,
}

pub(crate) enum Reference<'a> {
    Commit(&'a str),
    Tag(&'a str),
}

pub(crate) fn valid_commit(rev: &str) -> bool {
    rev.len() == 40
        && rev
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}

impl<'a> Reference<'a> {
    pub(crate) fn tag(tag: &'a str) -> Result<Self> {
        let valid = tag.strip_prefix('v').is_some_and(|tag| {
            let parts: Vec<_> = tag.split('.').collect();
            parts.len() == 3
                && parts.iter().all(|p| {
                    (!p.starts_with('0') || *p == "0")
                        && p.parse::<u64>().is_ok()
                        && p.bytes().all(|b| b.is_ascii_digit())
                })
        });
        if !valid {
            return Err("Expected a stable release tag such as v0.1.0.".into());
        }
        Ok(Self::Tag(tag))
    }
}

pub(crate) struct Snapshot {
    pub(crate) commit: String,
    pub(crate) skills: SkillFiles,
}

/// What `update` needs to rebuild an installed skill from its upstream commit.
#[derive(Clone, PartialEq)]
pub(crate) struct Record {
    pub(crate) commit: String,
    pub(crate) local: bool,
    /// False for version 1 records, which were written without upstream notices.
    pub(crate) notices: bool,
    /// Catalog name; differs from the directory name for a `sync` alias.
    pub(crate) upstream: String,
    /// Set when `SKILL.md` carries the Claude Code `user-invocable` flag.
    pub(crate) user_invocable: Option<bool>,
}

impl Record {
    fn json(&self) -> Value {
        let mut record = serde_json::json!({
            "version": 2,
            "commit": self.commit,
            "local": self.local,
            "upstream": self.upstream,
        });
        if let Some(flag) = self.user_invocable {
            record["userInvocable"] = flag.into();
        }
        record
    }

    pub(crate) fn parse(bytes: &[u8], name: &str, local: bool) -> Result<Self> {
        let pin: Value =
            serde_json::from_slice(bytes).map_err(|e| format!("Invalid installed pin: {e}"))?;
        let commit = pin["commit"]
            .as_str()
            .filter(|c| valid_commit(c))
            .ok_or("Invalid commit in the installed pin.")?;
        let (notices, upstream, user_invocable) = match pin["version"].as_u64() {
            Some(1) => (false, name, None),
            Some(2) => (
                true,
                pin["upstream"]
                    .as_str()
                    .filter(|name| valid_slug(name, 64))
                    .ok_or("Invalid upstream name in the installed pin.")?,
                pin.get("userInvocable")
                    .map(|flag| {
                        flag.as_bool()
                            .ok_or("Invalid userInvocable in the installed pin.")
                    })
                    .transpose()?,
            ),
            _ => return Err("Unsupported AddSkill pin version.".into()),
        };
        if pin["local"].as_bool() != Some(local) {
            return Err("Source type differs from the installed pin. Use the original --source for a local install only.".into());
        }
        Ok(Self {
            commit: commit.into(),
            local,
            notices,
            upstream: upstream.into(),
            user_invocable,
        })
    }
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
        let client = args.client.ok_or(
            "Install needs --client and either --tag or --rev. Run addskill install --help for examples.",
        )?;
        let reference = match (args.rev.as_deref(), args.tag.as_deref()) {
            (Some(rev), None) if valid_commit(rev) => Reference::Commit(rev),
            (Some(_), None) => return Err("--rev must be a full lowercase Git commit SHA.".into()),
            (None, Some(tag)) => Reference::tag(tag)?,
            _ => {
                return Err("Choose either --tag <version> or --rev <full Git commit SHA>.".into())
            }
        };
        Ok(Self {
            target,
            client,
            reference,
            source: args.source.as_deref(),
        })
    }

    pub fn run(&self, project: &Path) -> Result<()> {
        let client_dir = self.client.directory();
        let Snapshot { commit, skills } =
            fetch_snapshot(project, self.source, &self.reference, &self.target, true)?;
        let client_path = project.join(client_dir);
        let skills_path = client_path.join("skills");
        ensure_dir(&client_path)?;
        ensure_dir(&skills_path)?;
        for name in skills.keys() {
            require_absent(&skills_path.join(name))?;
        }

        let planned: Vec<_> = skills
            .iter()
            .map(|(name, files)| NewSkill {
                dest: skills_path.join(name),
                files,
                record: Record {
                    commit: commit.clone(),
                    local: self.source.is_some(),
                    notices: true,
                    upstream: name.clone(),
                    user_invocable: None,
                },
            })
            .collect();
        create_skills(&planned)?;
        let client = self.client.label();
        match self.target {
            Target::Skill(name) => println!("Installed {name} for {client}"),
            Target::Domain(name) => println!(
                "Installed {} skills from {name} for {client}",
                planned.len()
            ),
        }
        for NewSkill { dest: path, .. } in &planned {
            println!(
                "  Path: {}",
                path.strip_prefix(project).unwrap_or(path).display()
            );
        }
        println!("  Commit: {commit}");
        Ok(())
    }
}

pub(crate) fn fetch_snapshot(
    project: &Path,
    source: Option<&Path>,
    reference: &Reference<'_>,
    target: &Target<'_>,
    include_notices: bool,
) -> Result<Snapshot> {
    let source = match source {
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
    let rev = match reference {
        Reference::Commit(rev) => (*rev).to_owned(),
        Reference::Tag(tag) => format!("refs/tags/{tag}"),
    };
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
            &rev,
        ],
    )?;
    let resolved = git(
        temp.path(),
        &["rev-parse", "--verify", "FETCH_HEAD^{commit}"],
    )?;
    let commit = std::str::from_utf8(&resolved)
        .map_err(|_| "Invalid Git commit.")?
        .trim();
    if !valid_commit(commit) {
        return Err("Invalid Git commit.".into());
    }
    if matches!(reference, Reference::Commit(expected) if *expected != commit) {
        return Err("The fetched commit did not match --rev.".into());
    }
    let tree = CommitTree {
        repo: temp.path(),
        commit,
    };
    let mut skills = catalog::read_skills(target, &tree)?;
    if include_notices {
        let notices = catalog::read_notices(&tree)?;
        for files in skills.values_mut() {
            for (path, notice) in &notices {
                if files.insert(path.clone(), notice.clone()).is_some() {
                    return Err(format!(
                        "Skill contains a reserved notice path: {}.",
                        path.display()
                    ));
                }
            }
        }
    }
    Ok(Snapshot {
        commit: commit.into(),
        skills,
    })
}

fn write_files(dest: &Path, files: &Files) -> Result<()> {
    for (relative, (bytes, executable)) in files {
        let path = dest.join(relative);
        fs::create_dir_all(path.parent().expect("skill file always has a parent"))
            .map_err(|e| e.to_string())?;
        let mut file = OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&path)
            .map_err(|e| format!("Cannot create {}: {e}", path.display()))?;
        file.write_all(bytes)
            .map_err(|e| format!("Cannot write {}: {e}", path.display()))?;
        set_executable(&file, *executable)
            .map_err(|e| format!("Cannot set mode on {}: {e}", path.display()))?;
    }
    Ok(())
}

pub(crate) fn write_skill(dest: &Path, files: &Files, record: &Record) -> Result<()> {
    write_files(dest, files)?;
    let mut file = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(dest.join(PIN_FILE))
        .map_err(|e| format!("Cannot record installed pin: {e}"))?;
    writeln!(file, "{}", record.json()).map_err(|e| format!("Cannot record installed pin: {e}"))
}

pub(crate) struct NewSkill<'a> {
    pub(crate) dest: PathBuf,
    pub(crate) files: &'a Files,
    pub(crate) record: Record,
}

/// Creates every skill directory or, on failure, removes the ones it created.
pub(crate) fn create_skills(skills: &[NewSkill<'_>]) -> Result<()> {
    let mut created = Vec::new();
    let result = skills.iter().try_for_each(|skill| {
        fs::create_dir(&skill.dest)
            .map_err(|e| format!("Cannot create {}: {e}", skill.dest.display()))?;
        created.push(&skill.dest);
        write_skill(&skill.dest, skill.files, &skill.record)
    });
    let Err(error) = result else {
        return Ok(());
    };
    let failed: Vec<_> = created
        .into_iter()
        .filter_map(|path| {
            fs::remove_dir_all(path)
                .err()
                .map(|e| format!("{}: {e}", path.display()))
        })
        .collect();
    if failed.is_empty() {
        Err(error)
    } else {
        Err(format!("{error} Cleanup failed: {}", failed.join("; ")))
    }
}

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

#[cfg(windows)]
pub(crate) fn is_real_dir(meta: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    const REPARSE_POINT: u32 = 0x400;
    meta.is_dir() && meta.file_attributes() & REPARSE_POINT == 0
}

#[cfg(not(windows))]
pub(crate) fn is_real_dir(meta: &fs::Metadata) -> bool {
    meta.is_dir()
}

pub(crate) fn ensure_dir(path: &Path) -> Result<()> {
    match fs::symlink_metadata(path) {
        Ok(meta) if is_real_dir(&meta) => Ok(()),
        Ok(_) => Err(format!("Expected a real directory at {}.", path.display())),
        Err(e) if e.kind() == ErrorKind::NotFound => {
            fs::create_dir(path).map_err(|e| format!("Cannot create {}: {e}", path.display()))
        }
        Err(e) => Err(format!("Cannot check {}: {e}", path.display())),
    }
}

pub(crate) fn require_absent(path: &Path) -> Result<()> {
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
    use super::{create_skills, NewSkill, Record};
    use crate::catalog::Files;
    use std::fs;
    use std::path::{Path, PathBuf};

    fn files(paths: &[&str]) -> Files {
        paths
            .iter()
            .map(|path| (PathBuf::from(path), (b"fixture\n".to_vec(), false)))
            .collect()
    }

    fn new_skill<'a>(root: &Path, name: &str, files: &'a Files) -> NewSkill<'a> {
        NewSkill {
            dest: root.join(name),
            files,
            record: Record {
                commit: "a".repeat(40),
                local: true,
                notices: true,
                upstream: name.into(),
                user_invocable: None,
            },
        }
    }

    #[test]
    fn a_write_that_fails_partway_removes_every_directory_it_created() {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir(root.path().join("existing")).unwrap();
        let good = files(&["SKILL.md"]);
        // `a` is written as a file, so `a/b` cannot be created after it.
        let broken = files(&["SKILL.md", "a", "a/b"]);
        let planned = [
            new_skill(root.path(), "one", &good),
            new_skill(root.path(), "two", &broken),
        ];
        assert!(create_skills(&planned).is_err());
        assert!(!root.path().join("one").exists());
        assert!(!root.path().join("two").exists());
        assert!(root.path().join("existing").is_dir());
    }

    #[test]
    fn a_destination_that_appears_before_writing_is_left_alone() {
        let root = tempfile::tempdir().unwrap();
        let taken = root.path().join("two");
        fs::create_dir(&taken).unwrap();
        fs::write(taken.join("SKILL.md"), "Keep me").unwrap();
        let good = files(&["SKILL.md"]);
        let planned = [
            new_skill(root.path(), "one", &good),
            new_skill(root.path(), "two", &good),
        ];
        let error = create_skills(&planned).unwrap_err();
        assert!(error.starts_with("Cannot create"), "{error}");
        assert!(!root.path().join("one").exists());
        assert_eq!(
            fs::read_to_string(taken.join("SKILL.md")).unwrap(),
            "Keep me"
        );
    }
}
