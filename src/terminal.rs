use crossterm::{
    cursor,
    event::KeyEventKind,
    terminal::{self, Clear, ClearType},
    style::{Color, SetBackgroundColor, SetForegroundColor, ResetColor},
    ExecutableCommand, QueueableCommand,
};
use std::io::{self, Stdout, Write};

pub struct Terminal {
    stdout: Stdout,
    pub size: (u16, u16),
}

impl Terminal {
    pub fn default() -> anyhow::Result<Self> {
        let size = terminal::size()?;
        terminal::enable_raw_mode()?;
        Ok(Self {
            stdout: io::stdout(),
            size,
        })
    }

    pub fn clear_screen(&mut self) -> anyhow::Result<()> {
        self.stdout.execute(Clear(ClearType::All))?;
        Ok(())
    }

    pub fn clear_current_line(&mut self) -> anyhow::Result<()> {
        self.stdout.queue(Clear(ClearType::CurrentLine))?;
        Ok(())
    }

    pub fn hide_cursor(&mut self) -> anyhow::Result<()> {
        self.stdout.queue(cursor::Hide)?;
        Ok(())
    }

    pub fn show_cursor(&mut self) -> anyhow::Result<()> {
        self.stdout.queue(cursor::Show)?;
        Ok(())
    }

    pub fn set_bg_color(&mut self, color: Color) -> anyhow::Result<()> {
        self.stdout.queue(SetBackgroundColor(color))?;
        Ok(())
    }

    pub fn set_fg_color(&mut self, color: Color) -> anyhow::Result<()> {
        self.stdout.queue(SetForegroundColor(color))?;
        Ok(())
    }

    pub fn reset_color(&mut self) -> anyhow::Result<()> {
        self.stdout.queue(ResetColor)?;
        Ok(())
    }

    pub fn move_cursor(&mut self, x: u16, y: u16) -> anyhow::Result<()> {
        self.stdout.queue(cursor::MoveTo(x, y))?;
        Ok(())
    }

    pub fn flush(&mut self) -> anyhow::Result<()> {
        self.stdout.flush()?;
        Ok(())
    }

    pub fn read_key() -> anyhow::Result<crossterm::event::KeyEvent> {
        loop {
            if crossterm::event::poll(std::time::Duration::from_millis(500))? {
                if let crossterm::event::Event::Key(key) = crossterm::event::read()? {
                    if key.kind == KeyEventKind::Press || key.kind == KeyEventKind::Repeat {
                        return Ok(key);
                    }
                }
            }
        }
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        let _ = terminal::disable_raw_mode();
    }
}
