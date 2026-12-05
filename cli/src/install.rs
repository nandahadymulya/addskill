use crate::args::{Client, InstallArgs, InstallTarget};
use crate::catalog::{self, git, valid_slug, CommitTree, Files, SkillFiles};
use crate::Result;
use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::Path;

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
    pub(crate) notices: Files,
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
        let Snapshot { commit, skills, .. } =
            snapshot(project, self.source, &self.reference, &self.target)?;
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
                write_skill(&dest, &files, &commit, self.source.is_some())?;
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
        println!("  Commit: {commit}");
        Ok(())
    }
}

pub(crate) fn snapshot(
    project: &Path,
    source: Option<&Path>,
    reference: &Reference<'_>,
    target: &Target<'_>,
) -> Result<Snapshot> {
    fetch_snapshot(project, source, reference, target, false)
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
    Ok(Snapshot {
        commit: commit.into(),
        skills: catalog::read_skills(target, &tree)?,
        notices: if include_notices {
            catalog::read_notices(&tree)?
        } else {
            Files::new()
        },
    })
}

pub(crate) fn write_files(dest: &Path, files: &Files) -> Result<()> {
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

pub(crate) fn write_skill(dest: &Path, files: &Files, commit: &str, local: bool) -> Result<()> {
    write_files(dest, files)?;
    let pin = serde_json::json!({"version": 1, "commit": commit, "local": local});
    let mut file = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(dest.join(PIN_FILE))
        .map_err(|e| format!("Cannot record installed pin: {e}"))?;
    writeln!(file, "{pin}").map_err(|e| format!("Cannot record installed pin: {e}"))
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
