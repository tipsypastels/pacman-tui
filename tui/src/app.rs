use crate::event::{Event, Events};
use anyhow::{Context, Result};
use crossterm::event::{KeyCode, KeyEvent};
use pacman_tui_core::Core;
use ratatui::DefaultTerminal;

pub struct App {
    core: Core,
    events: Events,
    quit: bool,
}

impl App {
    pub fn new() -> Self {
        Self {
            core: Core::new(),
            events: Events::new(),
            quit: false,
        }
    }

    pub async fn run(mut self, term: &mut DefaultTerminal) -> Result<()> {
        while !self.quit {
            self.draw(term)?;

            match self.events.next().await? {
                Event::Tick => {
                    self.tick().await?;
                }
                Event::Term(crossterm::event::Event::Key(event)) if event.is_press() => {
                    self.handle_key_event(event).await?;
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn draw(&mut self, term: &mut DefaultTerminal) -> Result<()> {
        term.draw(|frame| {
            let mut app = crate::ui::UiApp { core: &self.core };
            crate::ui::ui(&mut app, frame);
        })
        .context("failed to draw app")?;
        Ok(())
    }

    async fn tick(&mut self) -> Result<()> {
        Ok(())
    }

    async fn handle_key_event(&mut self, event: KeyEvent) -> Result<()> {
        match event.code {
            KeyCode::Char('q') => {
                self.quit = true;
            }
            _ => {}
        }
        Ok(())
    }
}
