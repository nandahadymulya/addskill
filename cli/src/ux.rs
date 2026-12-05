use crate::client::Client;
use crate::sync::Plan;
use crate::Result;
use clap::ValueEnum;
use crossterm::{
    cursor::{Hide, MoveTo, MoveToColumn, Show},
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    execute, queue,
    style::Print,
    terminal::{self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen},
};
use std::io::{self, IsTerminal, Write};
use std::path::Path;

struct Screen {
    alternate: bool,
}

impl Screen {
    fn open(alternate: bool) -> io::Result<Self> {
        terminal::enable_raw_mode()?;
        let screen = Self { alternate };
        if alternate {
            execute!(io::stderr(), EnterAlternateScreen, Hide)?;
        }
        Ok(screen)
    }
}

impl Drop for Screen {
    fn drop(&mut self) {
        if self.alternate {
            let _ = execute!(io::stderr(), Show, LeaveAlternateScreen);
        }
        let _ = terminal::disable_raw_mode();
    }
}

fn next_key() -> io::Result<KeyCode> {
    loop {
        let Event::Key(key) = event::read()? else {
            continue;
        };
        if key.kind == KeyEventKind::Release {
            continue;
        }
        if key.modifiers.contains(KeyModifiers::CONTROL)
            && matches!(key.code, KeyCode::Char('c' | 'C' | 'd' | 'D'))
        {
            return Ok(KeyCode::Esc);
        }
        if key.kind == KeyEventKind::Press
            || matches!(
                key.code,
                KeyCode::Up | KeyCode::Down | KeyCode::Left | KeyCode::Right
            )
        {
            return Ok(key.code);
        }
    }
}

fn choose_clients() -> io::Result<Option<Vec<Client>>> {
    let _screen = Screen::open(true)?;
    let mut out = io::stderr().lock();
    let mut cursor = 0;
    let clients = Client::value_variants();
    let mut checked = vec![false; clients.len()];
    loop {
        queue!(
            out,
            MoveTo(0, 0),
            Clear(ClearType::All),
            Print("Select clients\r\n\r\n")
        )?;
        for (index, client) in clients.iter().enumerate() {
            let pointer = if index == cursor { ">" } else { " " };
            let mark = if checked[index] { "x" } else { " " };
            queue!(
                out,
                Print(format!("{pointer} [{mark}] {}\r\n", client.label()))
            )?;
        }
        queue!(
            out,
            Print("\r\nUp/Down Move   Space Select   Enter Preview   Esc Cancel\r\n")
        )?;
        out.flush()?;
        match next_key()? {
            KeyCode::Up => cursor = (cursor + clients.len() - 1) % clients.len(),
            KeyCode::Down => cursor = (cursor + 1) % clients.len(),
            KeyCode::Char(' ') => checked[cursor] = !checked[cursor],
            KeyCode::Enter if checked.contains(&true) => {
                return Ok(Some(
                    clients
                        .iter()
                        .zip(checked)
                        .filter_map(|(client, selected)| selected.then_some(*client))
                        .collect(),
                ));
            }
            KeyCode::Esc => return Ok(None),
            _ => {}
        }
    }
}

#[derive(Default)]
struct Confirmation {
    yes: bool,
}

impl Confirmation {
    fn key(&mut self, key: KeyCode) -> Option<bool> {
        match key {
            KeyCode::Char('y' | 'Y') => Some(true),
            KeyCode::Char('n' | 'N') | KeyCode::Esc => Some(false),
            KeyCode::Left | KeyCode::Up => {
                self.yes = true;
                None
            }
            KeyCode::Right | KeyCode::Down => {
                self.yes = false;
                None
            }
            KeyCode::Enter => Some(self.yes),
            _ => None,
        }
    }

    fn label(&self) -> &'static str {
        if self.yes {
            "Install? [Yes] / No"
        } else {
            "Install? Yes / [No]"
        }
    }
}

fn confirm() -> io::Result<bool> {
    let _screen = Screen::open(false)?;
    let mut out = io::stderr().lock();
    let mut confirmation = Confirmation::default();
    loop {
        queue!(
            out,
            MoveToColumn(0),
            Clear(ClearType::CurrentLine),
            Print(confirmation.label())
        )?;
        out.flush()?;
        if let Some(apply) = confirmation.key(next_key()?) {
            queue!(out, Print("\r\n"))?;
            out.flush()?;
            return Ok(apply);
        }
    }
}

pub(crate) fn run(root: &Path, link: &str, client: Option<Client>) -> Result<()> {
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() || !io::stderr().is_terminal() {
        return Err("Interactive install requires a terminal. For automation, use addskill sync --client <client> --manifest <link> --apply.".into());
    }
    let clients = if let Some(client) = client {
        vec![client]
    } else {
        let Some(clients) = choose_clients().map_err(|e| format!("Client picker failed: {e}"))?
        else {
            println!("Cancelled. No skills installed.");
            return Ok(());
        };
        clients
    };
    let plan = Plan::prepare(root, link, None, &clients)?;
    plan.print("Would install");
    io::stdout().flush().map_err(|e| e.to_string())?;
    if !confirm().map_err(|e| format!("Confirmation failed: {e}"))? {
        println!("Cancelled. No skills installed.");
        return Ok(());
    }
    plan.apply()?;
    plan.print("Installed");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Confirmation, KeyCode};

    #[test]
    fn confirmation_defaults_to_no_and_accepts_y() {
        let mut state = Confirmation::default();
        assert_eq!(state.label(), "Install? Yes / [No]");
        assert_eq!(state.key(KeyCode::Enter), Some(false));
        assert_eq!(state.key(KeyCode::Char('y')), Some(true));
        assert_eq!(state.key(KeyCode::Char('Y')), Some(true));
        assert_eq!(state.key(KeyCode::Esc), Some(false));
        assert_eq!(state.key(KeyCode::Left), None);
        assert_eq!(state.label(), "Install? [Yes] / No");
        assert_eq!(state.key(KeyCode::Enter), Some(true));
        assert_eq!(state.key(KeyCode::Right), None);
        assert_eq!(state.key(KeyCode::Enter), Some(false));
    }
}
