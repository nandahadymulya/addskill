mod args;
mod catalog;
mod client;
mod install;
mod sync;
mod team_manifest;
mod update;
mod ux;

use args::{Action, Cli, InitTarget};
use catalog::{publishable_skill_name, valid_slug, WorkingTree};
use clap::{CommandFactory, Parser};

use std::env;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

type Result<T> = std::result::Result<T, String>;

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
    if !publishable_skill_name(name) {
        return Err("Skill names must be lowercase ASCII slugs, at most 64 characters, and not reserved (domain, help, or a Windows device name).".into());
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
        "\
---
name: {name}
description: >-
  Describe what the skill does and when it applies.
---

# {name}

## Overview

Describe the outcome the skill produces.

## When to Use

- Name a matching task and a nearby task outside the scope.

## Core Process

1. List the inputs, steps, and decisions in execution order.

## Common Rationalizations

| Rationalization | Reality |
| --- | --- |
| Name a tempting shortcut. | Explain what evidence or outcome it would invalidate. |

## Red Flags

- Name an observable sign of an incorrect result.

## Verification

- [ ] State the evidence needed to confirm completion.
"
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

fn validate(root: &Path) -> Result<()> {
    let catalog = catalog::check(&WorkingTree { root });
    let scripts = run_validation(
        root,
        "Marketplace",
        "bun",
        &["scripts/marketplace.mjs", "--check"],
    )
    .and_then(|()| run_validation(root, "Skill", "bun", &["scripts/validate-skills.mjs"]));
    if catalog.problems.is_empty() {
        scripts?;
        println!("Installable catalog: {} skills", catalog.skills);
        return Ok(());
    }
    for problem in &catalog.problems {
        eprintln!("{problem}");
    }
    if let Err(error) = scripts {
        eprintln!("{error}");
    }
    Err(format!(
        "Installability validation failed ({} problems).",
        catalog.problems.len()
    ))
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
        Action::Sync(args) => return sync::run(&start, &args),
        Action::To { client, link } => return ux::run(&start, &link, Some(client)),
        _ => {}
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
        Action::Validate => validate(&root)?,
        Action::Completion { .. }
        | Action::Install(_)
        | Action::Update(_)
        | Action::Sync(_)
        | Action::To { .. } => {
            unreachable!()
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let result = match (cli.command, cli.link) {
        (Some(action), _) => execute(action),
        (None, Some(link)) => env::current_dir()
            .map_err(|e| e.to_string())
            .and_then(|root| ux::run(&root, &link, None)),
        (None, None) => unreachable!("clap requires a command or a link"),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("addskill: {error}");
            ExitCode::FAILURE
        }
    }
}
