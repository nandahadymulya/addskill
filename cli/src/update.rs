use crate::args::UpdateArgs;
use crate::catalog::Files;
use crate::install::{
    is_real_dir, snapshot, valid_commit, write_skill, Reference, Target, PIN_FILE,
};
use crate::{valid_slug, Result};
use serde_json::Value;
use std::collections::BTreeSet;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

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

fn read_pin(root: &Path, local: bool) -> Result<Option<String>> {
    let path = root.join(PIN_FILE);
    let meta = match fs::symlink_metadata(&path) {
        Ok(meta) => meta,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("Cannot read installed pin: {e}")),
    };
    if !is_regular(&meta) || meta.len() > 4096 {
        return Err("Expected a regular AddSkill pin file.".into());
    }
    let pin: Value = serde_json::from_slice(&fs::read(path).map_err(|e| e.to_string())?)
        .map_err(|e| format!("Invalid installed pin: {e}"))?;
    let commit = pin["commit"]
        .as_str()
        .filter(|c| valid_commit(c))
        .ok_or("Invalid commit in the installed pin.")?;
    if pin["version"].as_u64() != Some(1) {
        return Err("Unsupported AddSkill pin version.".into());
    }
    if pin["local"].as_bool() != Some(local) {
        return Err("Source type differs from the installed pin. Use the original --source for a local install only.".into());
    }
    Ok(Some(commit.into()))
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

fn verify_installed(root: &Path, files: &Files, pin: Option<&str>, local: bool) -> Result<()> {
    checked_directory(root)?;
    if read_pin(root, local)?.as_deref() != pin {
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
    let pin = read_pin(&dest, local)?;
    let previous = match (&pin, &args.from_tag) {
        (Some(commit), None) => Reference::Commit(commit),
        (None, Some(tag)) => Reference::tag(tag)?,
        (Some(_), Some(_)) => return Err("This skill already has a pin; omit --from-tag.".into()),
        (None, None) => {
            return Err(
                "No pin found. For a legacy install, pass --from-tag <installed version>.".into(),
            )
        }
    };
    let target = Target::Skill(&args.skill);
    let mut old = snapshot(project, source, &previous, &target)?;
    let original = old
        .skills
        .remove(&args.skill)
        .ok_or("Missing prior skill snapshot.")?;
    verify_installed(&dest, &original, pin.as_deref(), local)?;
    let mut new = snapshot(project, source, &requested, &target)?;
    let replacement = new
        .skills
        .remove(&args.skill)
        .ok_or("Missing new skill snapshot.")?;
    if pin.is_some() && new.commit == old.commit {
        println!(
            "{} already points to {} ({})",
            args.skill, args.tag, new.commit
        );
        return Ok(());
    }
    let paths: BTreeSet<_> = original.keys().chain(replacement.keys()).collect();
    let mut changed = false;
    println!("{} for {}", args.skill, args.client.label());
    println!("  Commit: {} -> {} ({})", old.commit, new.commit, args.tag);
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
    let backup = stage.path().join("original");
    fs::create_dir(&prepared).map_err(|e| e.to_string())?;
    write_skill(&prepared, &replacement, &new.commit, local)?;
    verify_installed(&dest, &original, pin.as_deref(), local)?;
    fs::rename(&dest, &backup).map_err(|e| format!("Cannot move the installed skill: {e}"))?;
    let replace = verify_installed(&backup, &original, pin.as_deref(), local).and_then(|()| {
        if fs::symlink_metadata(&dest).is_ok() {
            return Err("Another process recreated the destination during update.".into());
        }
        fs::rename(&prepared, &dest).map_err(|e| format!("Cannot install the staged update: {e}"))
    });
    if let Err(error) = replace {
        if matches!(fs::symlink_metadata(&dest), Err(e) if e.kind() == ErrorKind::NotFound)
            && fs::rename(&backup, &dest).is_ok()
        {
            return Err(error);
        }
        return Err(format!(
            "{error} Previous skill saved at {}/original.",
            stage.keep().display()
        ));
    }
    println!("Updated {}", args.skill);
    Ok(())
}
