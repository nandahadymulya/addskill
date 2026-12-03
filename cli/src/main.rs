mod install;

use std::env;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

type Result<T> = std::result::Result<T, String>;

const USAGE: &str = "addskill: the Skillkit CLI

Usage:
  addskill init skill <name> [--domain <domain>]
  addskill check
  addskill install <skill> --client <claude|codex> --rev <commit> [--source <local-repo>]
  addskill install domain <domain> --client <claude|codex> --rev <commit> [--source <local-repo>]

Run install from the project root. Authoring commands need a trusted Skillkit checkout.";

enum Action<'a> {
    Help,
    Init { name: &'a str, domain: &'a str },
    Check,
    Install(install::Install<'a>),
}

fn parse<'a>(args: &[&'a str]) -> Result<Action<'a>> {
    match args {
        [] | ["--help" | "-h" | "help"] => Ok(Action::Help),
        ["init", "skill", name] => Ok(Action::Init {
            name,
            domain: "tooling",
        }),
        ["init", "skill", name, "--domain", domain] => Ok(Action::Init { name, domain }),
        ["check"] => Ok(Action::Check),
        ["install", rest @ ..] => Ok(Action::Install(install::Install::parse(rest)?)),
        _ => Err(format!("Invalid command or arguments.\n\n{USAGE}")),
    }
}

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
                && path.join("scripts/validate-skills.rb").is_file()
                && path.join("plugins").is_dir()
        })
        .map(Path::to_path_buf)
        .ok_or_else(|| "Could not find a Skillkit checkout from the current directory.".into())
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

fn run(root: &Path, program: &str, args: &[&str]) -> Result<()> {
    let status = Command::new(program)
        .args(args)
        .current_dir(root)
        .status()
        .map_err(|e| format!("Could not start {program}: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{program} {} failed ({status}).", args.join(" ")))
    }
}

fn execute() -> Result<()> {
    let args: Vec<String> = env::args_os()
        .skip(1)
        .map(|arg| {
            arg.into_string()
                .map_err(|_| "Expected UTF-8 arguments.".to_owned())
        })
        .collect::<Result<_>>()?;
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let action = parse(&args)?;
    if matches!(action, Action::Help) {
        println!("{USAGE}");
        return Ok(());
    }

    let start = env::current_dir().map_err(|e| e.to_string())?;
    if let Action::Install(install) = action {
        return install.run(&start);
    }
    let root = workspace(&start)?;
    match action {
        Action::Help | Action::Install(_) => unreachable!(),
        Action::Init { name, domain } => {
            let path = init_skill(&root, name, domain)?;
            println!(
                "Created {}",
                path.strip_prefix(&root).unwrap_or(&path).display()
            );
            println!("Replace the starter description and instructions before release.");
        }
        Action::Check => {
            run(&root, "node", &["scripts/marketplace.mjs", "--check"])?;
            run(&root, "ruby", &["scripts/validate-skills.rb"])?;
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    match execute() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("addskill: {error}");
            ExitCode::FAILURE
        }
    }
}
