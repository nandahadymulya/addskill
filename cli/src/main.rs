mod args;
mod install;
mod update;

use args::{Action, Cli, InitTarget};
use clap::{CommandFactory, Parser};

use std::env;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

type Result<T> = std::result::Result<T, String>;

fn valid_slug(value: &str, limit: usize) -> bool {
    value.len() <= limit
        && value.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
        && value.split('-').all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        })
}

fn workspace(start: &Path) -> Result<PathBuf> {
    start
        .ancestors()
        .find(|path| {
            path.join("package.json").is_file()
                && path.join("scripts/marketplace.mjs").is_file()
                && path.join("scripts/validate-skills.mjs").is_file()
                && path.join("plugins").is_dir()
        })
        .map(Path::to_path_buf)
        .ok_or_else(|| "Could not find a AddSkill checkout from the current directory.".into())
}

fn real_directory(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|meta| meta.is_dir())
}

fn init_skill(root: &Path, name: &str, domain: &str) -> Result<PathBuf> {
    if !valid_slug(name, 64) {
        return Err("Skill names must be lowercase ASCII slugs, at most 64 characters.".into());
    }
    if !valid_slug(domain, 55) {
        return Err("Domain names must be lowercase ASCII slugs, at most 55 characters.".into());
    }

    let plugins = root.join("plugins");
    let plugin = plugins.join(domain);
    let skills = plugin.join("skills");
    if !real_directory(&plugins)
        || !real_directory(&plugin)
        || !real_directory(&skills)
        || !fs::symlink_metadata(plugin.join("plugin.json")).is_ok_and(|m| m.is_file())
    {
        return Err(format!(
            "Domain {domain} must be an existing local plugin with a skills directory."
        ));
    }

    for entry in fs::read_dir(&plugins).map_err(|e| format!("Cannot list plugins: {e}"))? {
        let entry = entry.map_err(|e| format!("Cannot read plugin directory entry: {e}"))?;
        let existing = entry.path().join("skills").join(name);
        match fs::symlink_metadata(&existing) {
            Ok(_) => {
                return Err(format!(
                    "Skill {name} already exists at {}.",
                    existing.display()
                ))
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(format!("Cannot check {}: {error}", existing.display())),
        }
    }
    let path = skills.join(name);
    fs::create_dir(&path).map_err(|e| format!("Cannot create {}: {e}", path.display()))?;
    let file = path.join("SKILL.md");
    let template = format!(
        "---\nname: {name}\ndescription: >-\n  Describe the workflow and when it applies.\n---\n\n# {name}\n\nDescribe the required inputs, steps, and checks.\n"
    );
    let written = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&file)
        .map_err(|e| format!("Cannot create {}: {e}", file.display()))
        .and_then(|mut output| {
            output
                .write_all(template.as_bytes())
                .map_err(|e| format!("Cannot write {}: {e}", file.display()))
        });
    if let Err(error) = written {
        let _ = fs::remove_dir(&path);
        return Err(error);
    }
    Ok(file)
}

fn run_validation(root: &Path, label: &str, program: &str, args: &[&str]) -> Result<()> {
    let output = Command::new(program)
        .args(args)
        .current_dir(root)
        .output()
        .map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                format!("{program} is required for {label} validation. Install it and retry.")
            } else {
                format!("Could not start {program}: {e}")
            }
        })?;
    let prefix = format!("{}/", root.display());
    for line in String::from_utf8_lossy(&output.stdout).lines() {
        let relative = line.strip_prefix(&prefix).unwrap_or(line);
        if !output.status.success() || relative.contains(": WARNING:") {
            eprintln!("{relative}");
        } else {
            println!("{relative}");
        }
    }
    if !output.stderr.is_empty() {
        eprint!("{}", String::from_utf8_lossy(&output.stderr));
    }
    if output.status.success() {
        Ok(())
    } else {
        Err(format!("{label} validation failed ({}).", output.status))
    }
}

fn sync_skills(root: &Path, options: &args::SyncArgs) -> Result<()> {
    let status = Command::new("bun")
        .arg(root.join("scripts/sync-skills.mjs"))
        .arg(&options.manifest)
        .arg(options.client.directory())
        .arg(if options.apply { "apply" } else { "preview" })
        .args(&options.catalogs)
        .status()
        .map_err(|e| format!("Could not run the Bun manifest installer: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err("Skill manifest sync failed.".into())
    }
}

fn execute(action: Action) -> Result<()> {
    if let Action::Completion { shell } = action {
        clap_complete::generate(
            shell,
            &mut Cli::command(),
            "addskill",
            &mut std::io::stdout(),
        );
        return Ok(());
    }
    let start = env::current_dir().map_err(|e| e.to_string())?;
    match action {
        Action::Install(args) => return install::Install::new(&args)?.run(&start),
        Action::Update(args) => return update::run(&start, &args),
        _ => {}
    }

    if let Action::Sync(options) = &action {
        let root = match &options.toolchain {
            Some(path) => workspace(path)?,
            None => workspace(&start)?,
        };
        return sync_skills(&root, options);
    }
    let root = workspace(&start)?;
    match action {
        Action::Init {
            target: InitTarget::Skill { name, domain },
        } => {
            let path = init_skill(&root, &name, &domain)?;
            println!(
                "Created {}",
                path.strip_prefix(&root).unwrap_or(&path).display()
            );
            println!("  Next: edit the starter description and instructions, then run addskill validate.");
        }
        Action::Validate => {
            run_validation(
                &root,
                "Marketplace",
                "bun",
                &["scripts/marketplace.mjs", "--check"],
            )?;
            run_validation(&root, "Skill", "bun", &["scripts/validate-skills.mjs"])?;
        }
        Action::Completion { .. } | Action::Install(_) | Action::Update(_) | Action::Sync(_) => {
            unreachable!()
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    match execute(Cli::parse().command) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("addskill: {error}");
            ExitCode::FAILURE
        }
    }
}
