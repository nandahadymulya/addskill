use clap::{Args, Parser, Subcommand, ValueEnum};
use clap_complete::Shell;
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "addskill",
    about = "Install and validate portable agent skills",
    version,
    arg_required_else_help = true
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Action,
}

#[derive(Subcommand)]
pub enum Action {
    /// Install a skill or a domain into the current project
    Install(InstallArgs),
    /// Create a starter skill in a AddSkill checkout
    Init {
        #[command(subcommand)]
        target: InitTarget,
    },
    /// Validate manifests and SKILL.md files in a AddSkill checkout
    Validate,
    /// Install declared dependencies into the current project's skill folder
    Sync(SyncArgs),
    /// Print shell completion source to stdout
    Completion {
        /// Shell to generate completions for
        #[arg(value_enum)]
        shell: Shell,
    },
}

#[derive(Args)]
pub struct SyncArgs {
    /// AddSkill plugin manifest containing dependencies
    #[arg(long, value_hint = clap::ValueHint::FilePath)]
    pub manifest: PathBuf,
    /// Client whose project skill directory receives the dependencies
    #[arg(long, value_enum)]
    pub client: Client,
    /// Reviewed checkout of a dependency marketplace, repeatable
    #[arg(long = "catalog", required = true, value_hint = clap::ValueHint::DirPath)]
    pub catalogs: Vec<PathBuf>,
    /// AddSkill authoring checkout containing the adapter and its dependencies
    #[arg(long, value_hint = clap::ValueHint::DirPath)]
    pub toolchain: Option<PathBuf>,
    /// Write the selected skills; otherwise only preview
    #[arg(long)]
    pub apply: bool,
}

#[derive(Subcommand)]
pub enum InitTarget {
    /// Create a SKILL.md starter without replacing existing files
    Skill {
        /// Lowercase skill name
        name: String,
        /// Destination domain
        #[arg(long, default_value = "tooling")]
        domain: String,
    },
}

#[derive(Args)]
#[command(
    after_help = "Examples:\n  addskill install second-brain --client codex --rev COMMIT\n  addskill install domain knowledge --client claude --rev COMMIT"
)]
pub struct InstallArgs {
    /// Name of a single skill
    #[arg(value_name = "SKILL")]
    pub skill: Option<String>,
    #[command(subcommand)]
    pub target: Option<InstallTarget>,
    /// Client whose project skill folder receives the files
    #[arg(long, global = true, value_enum)]
    pub client: Option<Client>,
    /// Full Git commit SHA to install; no moving branches or tags
    #[arg(long, global = true, value_name = "COMMIT")]
    pub rev: Option<String>,
    /// Read from a local Git repository instead of the public AddSkill source
    #[arg(long, global = true, value_name = "PATH", value_hint = clap::ValueHint::DirPath)]
    pub source: Option<PathBuf>,
}

#[derive(Subcommand)]
pub enum InstallTarget {
    /// Install all skills in a listed domain
    Domain {
        /// Lowercase domain name from marketplace.json
        name: String,
    },
}

#[derive(Clone, Copy, ValueEnum)]
pub enum Client {
    Claude,
    Codex,
    Gemini,
    Cursor,
    Grok,
    Antigravity,
}

impl Client {
    pub fn label(self) -> &'static str {
        match self {
            Self::Claude => "Claude Code",
            Self::Codex => "Codex",
            Self::Gemini => "Gemini CLI",
            Self::Cursor => "Cursor / Grok Build Agents Window",
            Self::Grok => "Grok Build Terminal UI",
            Self::Antigravity => "Antigravity",
        }
    }

    pub fn directory(self) -> &'static str {
        match self {
            Self::Claude => ".claude",
            Self::Codex | Self::Gemini | Self::Cursor | Self::Antigravity => ".agents",
            Self::Grok => ".grok",
        }
    }
}
