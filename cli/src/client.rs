use clap::ValueEnum;

/// A coding tool that reads skills from a project directory.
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

    /// Whether `sync` writes `user-invocable` into this client's `SKILL.md`.
    pub fn writes_user_invocable(self) -> bool {
        match self {
            Self::Claude => true,
            Self::Codex | Self::Gemini | Self::Cursor | Self::Grok | Self::Antigravity => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Client;
    use clap::ValueEnum;

    // `sync` writes each directory once, so its clients must want the same files.
    #[test]
    fn clients_sharing_a_directory_agree_on_user_invocable() {
        for first in Client::value_variants() {
            for second in Client::value_variants() {
                if first.directory() == second.directory() {
                    assert_eq!(
                        first.writes_user_invocable(),
                        second.writes_user_invocable(),
                        "{} and {} share {}",
                        first.label(),
                        second.label(),
                        first.directory()
                    );
                }
            }
        }
    }

    #[test]
    fn client_targets_table_matches_the_cli() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../docs/clients.md");
        let text = std::fs::read_to_string(path).unwrap();
        let mut documented: Vec<(String, String)> = text
            .lines()
            .filter(|line| line.starts_with("| `"))
            .map(|line| {
                let cells: Vec<_> = line
                    .split('|')
                    .map(|cell| cell.trim().trim_matches('`'))
                    .collect();
                (cells[1].to_string(), cells[3].to_string())
            })
            .collect();
        let mut expected: Vec<(String, String)> = Client::value_variants()
            .iter()
            .map(|client| {
                let flag = client.to_possible_value().unwrap().get_name().to_string();
                (flag, format!("{}/skills/", client.directory()))
            })
            .collect();
        documented.sort();
        expected.sort();
        assert_eq!(documented, expected, "update the table in docs/clients.md");
    }
}
