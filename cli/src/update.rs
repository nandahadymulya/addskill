use crate::args::UpdateArgs;
use crate::catalog::Files;
use crate::install::{
    fetch_snapshot, is_real_dir, write_skill, Record, Reference, Target, PIN_FILE,
};
use crate::sync::adjust;
use crate::{valid_slug, Result};
use std::collections::BTreeSet;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

fn checked_directory(path: &Path) -> Result<()> {
    if fs::symlink_metadata(path).is_ok_and(|m| is_real_dir(&m)) {
        Ok(())
    } else {
        Err(format!(
            "Expected an installed directory at {}.",
            path.display()
        ))
    }
}

fn is_regular(meta: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if meta.file_attributes() & 0x400 != 0 {
            return false;
        }
    }
    meta.is_file()
}

fn read_pin(root: &Path, skill: &str, local: bool) -> Result<Option<Record>> {
    let path = root.join(PIN_FILE);
    let meta = match fs::symlink_metadata(&path) {
        Ok(meta) => meta,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("Cannot read installed pin: {e}")),
    };
    if !is_regular(&meta) || meta.len() > 4096 {
        return Err("Expected a regular AddSkill pin file.".into());
    }
    let bytes = fs::read(path).map_err(|e| e.to_string())?;
    Record::parse(&bytes, skill, local).map(Some)
}

/// Rebuilds the files that `record` describes, as installed under `skill`.
fn rebuild(
    project: &Path,
    source: Option<&Path>,
    reference: &Reference<'_>,
    skill: &str,
    record: &Record,
) -> Result<(String, Files)> {
    let target = Target::Skill(&record.upstream);
    let mut snapshot = fetch_snapshot(project, source, reference, &target, record.notices)?;
    let mut files = snapshot
        .skills
        .remove(&record.upstream)
        .ok_or_else(|| format!("Missing skill snapshot for {}.", record.upstream))?;
    adjust(&mut files, &record.upstream, skill, record.user_invocable)?;
    Ok((snapshot.commit, files))
}

#[cfg(unix)]
fn same_mode(meta: &fs::Metadata, executable: bool) -> bool {
    use std::os::unix::fs::PermissionsExt;
    (meta.permissions().mode() & 0o111 != 0) == executable
}

#[cfg(not(unix))]
fn same_mode(_: &fs::Metadata, _: bool) -> bool {
    true
}

fn verify_installed(
    root: &Path,
    files: &Files,
    pin: Option<&Record>,
    skill: &str,
    local: bool,
) -> Result<()> {
    checked_directory(root)?;
    if read_pin(root, skill, local)?.as_ref() != pin {
        return Err("The installed pin changed during the update. Retry without --apply.".into());
    }
    let directories: BTreeSet<_> = files
        .keys()
        .flat_map(|path| {
            path.ancestors()
                .skip(1)
                .filter(|p| !p.as_os_str().is_empty())
        })
        .collect();
    let mut pending = vec![root.to_path_buf()];
    let mut seen = 0;
    while let Some(dir) = pending.pop() {
        for entry in
            fs::read_dir(dir).map_err(|e| format!("Cannot inspect installed skill: {e}"))?
        {
            let path = entry.map_err(|e| e.to_string())?.path();
            let relative = path.strip_prefix(root).expect("path is under root");
            if relative == Path::new(PIN_FILE) && pin.is_some() {
                continue;
            }
            let meta = fs::symlink_metadata(&path).map_err(|e| e.to_string())?;
            if is_real_dir(&meta) && directories.contains(relative) {
                pending.push(path);
                continue;
            }
            if let Some((bytes, executable)) = files.get(relative) {
                if is_regular(&meta)
                    && meta.len() == bytes.len() as u64
                    && same_mode(&meta, *executable)
                    && fs::read(&path).map_err(|e| e.to_string())? == *bytes
                {
                    seen += 1;
                    continue;
                }
            }
            return Err(format!(
                "Local changes at {}; refusing to overwrite.",
                relative.display()
            ));
        }
    }
    if seen != files.len() {
        return Err(
            "Installed skill files are missing; refusing to overwrite local changes.".into(),
        );
    }
    Ok(())
}

struct UpdateLock(PathBuf);
impl UpdateLock {
    fn acquire(client: &Path, skill: &str) -> Result<Self> {
        let path = client.join(format!(".addskill-update-{skill}.lock"));
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .map_err(|e| format!("Cannot lock {}: {e}", path.display()))?;
        Ok(Self(path))
    }
}
impl Drop for UpdateLock {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

/// Moves `stage/replacement` to `dest`. `check` inspects the previous skill once it
/// is moved aside. On failure the previous skill returns to `dest`, or is kept in
/// the stage when something else now occupies `dest`.
fn swap(dest: &Path, stage: TempDir, check: impl FnOnce(&Path) -> Result<()>) -> Result<()> {
    let prepared = stage.path().join("replacement");
    let backup = stage.path().join("original");
    fs::rename(dest, &backup).map_err(|e| format!("Cannot move the installed skill: {e}"))?;
    let replace = check(&backup).and_then(|()| {
        if fs::symlink_metadata(dest).is_ok() {
            return Err("Another process recreated the destination during update.".into());
        }
        fs::rename(&prepared, dest).map_err(|e| format!("Cannot install the staged update: {e}"))
    });
    if let Err(error) = replace {
        if matches!(fs::symlink_metadata(dest), Err(e) if e.kind() == ErrorKind::NotFound)
            && fs::rename(&backup, dest).is_ok()
        {
            return Err(error);
        }
        return Err(format!(
            "{error} Previous skill saved at {}/original.",
            stage.keep().display()
        ));
    }
    Ok(())
}

pub fn run(project: &Path, args: &UpdateArgs) -> Result<()> {
    if !valid_slug(&args.skill, 64) {
        return Err("Choose a lowercase skill name.".into());
    }
    let requested = Reference::tag(&args.tag)?;
    let client = project.join(args.client.directory());
    let skills = client.join("skills");
    let dest = skills.join(&args.skill);
    for path in [&client, &skills, &dest] {
        checked_directory(path)?;
    }
    let _lock = if args.apply {
        Some(UpdateLock::acquire(&client, &args.skill)?)
    } else {
        None
    };
    let source = args.source.as_deref();
    let local = source.is_some();
    let skill = args.skill.as_str();
    let pin = read_pin(&dest, skill, local)?;
    let (previous, baseline) = match (&pin, &args.from_tag) {
        (Some(record), None) => (Reference::Commit(&record.commit), record.clone()),
        (Some(_), Some(_)) => return Err("This skill already has a pin; omit --from-tag.".into()),
        (None, _) if fs::symlink_metadata(dest.join("licenses").join("addskill")).is_ok() => {
            return Err(format!(
                "No install record, but {skill} contains licenses/addskill, so --from-tag cannot adopt it. If addskill sync created it, move it out of the skills directory and run addskill sync again; otherwise reinstall it the same way."
            ))
        }
        (None, Some(tag)) => (
            Reference::tag(tag)?,
            // Installs without a record predate aliases and notices.
            Record {
                commit: String::new(),
                local,
                notices: false,
                upstream: skill.into(),
                user_invocable: None,
            },
        ),
        (None, None) => {
            return Err(
                "No pin found. For a legacy install, pass --from-tag <installed version>.".into(),
            )
        }
    };
    let (old_commit, original) = rebuild(project, source, &previous, skill, &baseline)?;
    verify_installed(&dest, &original, pin.as_ref(), skill, local)?;
    let mut record = Record {
        notices: true,
        ..baseline
    };
    let (new_commit, replacement) = rebuild(project, source, &requested, skill, &record)?;
    record.commit = new_commit;
    if pin.is_some() && record.commit == old_commit {
        println!("{skill} already points to {} ({})", args.tag, record.commit);
        return Ok(());
    }
    let paths: BTreeSet<_> = original.keys().chain(replacement.keys()).collect();
    let mut changed = false;
    println!("{} for {}", args.skill, args.client.label());
    println!("  Commit: {old_commit} -> {} ({})", record.commit, args.tag);
    for path in paths {
        let status = match (original.get(path), replacement.get(path)) {
            (None, Some(_)) => "Add",
            (Some(_), None) => "Remove",
            (Some(before), Some(after)) if before != after => "Change",
            _ => continue,
        };
        changed = true;
        println!("  {status}: {}", path.display());
    }
    if !changed {
        println!("  No skill file changes.");
    }
    if !args.apply {
        println!("Preview only. Add --apply to save this update.");
        return Ok(());
    }

    let stage = tempfile::Builder::new()
        .prefix(".addskill-stage-")
        .tempdir_in(&client)
        .map_err(|e| format!("Cannot stage update: {e}"))?;
    let prepared = stage.path().join("replacement");
    fs::create_dir(&prepared).map_err(|e| e.to_string())?;
    write_skill(&prepared, &replacement, &record)?;
    verify_installed(&dest, &original, pin.as_ref(), skill, local)?;
    swap(&dest, stage, |previous| {
        verify_installed(previous, &original, pin.as_ref(), skill, local)
    })?;
    println!("Updated {}", args.skill);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::swap;
    use std::fs;
    use std::path::{Path, PathBuf};
    use tempfile::TempDir;

    /// A project holding an installed skill and a staged replacement for it.
    fn staged(replacement: bool) -> (TempDir, PathBuf, TempDir) {
        let root = tempfile::tempdir().unwrap();
        let dest = root.path().join("one");
        let stage = tempfile::tempdir_in(root.path()).unwrap();
        write(&dest, "previous");
        if replacement {
            write(&stage.path().join("replacement"), "new");
        }
        (root, dest, stage)
    }

    fn write(skill: &Path, text: &str) {
        fs::create_dir(skill).unwrap();
        fs::write(skill.join("SKILL.md"), text).unwrap();
    }

    fn read(skill: &Path) -> String {
        fs::read_to_string(skill.join("SKILL.md")).unwrap()
    }

    #[test]
    fn a_failed_check_restores_the_previous_skill() {
        let (root, dest, stage) = staged(true);
        let result = swap(&dest, stage, |previous| {
            assert_eq!(read(previous), "previous");
            Err("Local changes.".into())
        });
        assert_eq!(result.unwrap_err(), "Local changes.");
        assert_eq!(read(&dest), "previous");
        assert_eq!(fs::read_dir(root.path()).unwrap().count(), 1);
    }

    #[test]
    fn a_replacement_that_cannot_move_restores_the_previous_skill() {
        let (root, dest, stage) = staged(false);
        let error = swap(&dest, stage, |_| Ok(())).unwrap_err();
        assert!(
            error.starts_with("Cannot install the staged update"),
            "{error}"
        );
        assert_eq!(read(&dest), "previous");
        assert_eq!(fs::read_dir(root.path()).unwrap().count(), 1);
    }

    #[test]
    fn a_reoccupied_destination_is_left_alone_and_the_previous_skill_is_kept() {
        let (_root, dest, stage) = staged(true);
        let kept = stage.path().join("original");
        let error = swap(&dest, stage, |_| {
            write(&dest, "someone else's");
            Ok(())
        })
        .unwrap_err();
        assert!(error.contains("Another process recreated"), "{error}");
        assert!(error.contains("Previous skill saved at"), "{error}");
        assert_eq!(read(&dest), "someone else's");
        assert_eq!(read(&kept), "previous");
    }
}
