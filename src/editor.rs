use crate::terminal::Terminal;
use crate::document::Document;
use crossterm::event::{KeyCode, KeyModifiers};
use crossterm::style::Color;
use std::env;
use std::time::{Duration, Instant};

const VERSION: &str = "0.1.0";
const STATUS_FG_COLOR: Color = Color::Rgb { r: 63, g: 63, b: 63 };
const STATUS_BG_COLOR: Color = Color::Rgb { r: 239, g: 239, b: 239 };

#[derive(Default, Clone)]
struct Position {
    x: usize,
    y: usize,
}

struct StatusMessage {
    text: String,
    time: Instant,
}

impl StatusMessage {
    fn from(message: String) -> Self {
        Self {
            time: Instant::now(),
            text: message,
        }
    }
}

pub struct Editor {
    should_quit: bool,
    terminal: Terminal,
    cursor_position: Position,
    offset: Position,
    document: Document,
    status_message: StatusMessage,
}

impl Editor {
    pub fn default() -> Self {
        let args: Vec<String> = env::args().collect();
        let initial_status = String::from("HELP: Ctrl-S = save | Ctrl-Q = quit");
        let document = if args.len() > 1 {
            Document::open(&args[1]).unwrap_or_default()
        } else {
            Document::default()
        };

        Self {
            should_quit: false,
            terminal: Terminal::default().expect("Failed to initialize terminal"),
            cursor_position: Position::default(),
            offset: Position::default(),
            document,
            status_message: StatusMessage::from(initial_status),
        }
    }

    pub fn run(&mut self) {
        loop {
            if let Err(e) = self.refresh_screen() {
                die(e);
            }
            if self.should_quit {
                break;
            }
            if let Err(e) = self.process_keypress() {
                die(e);
            }
        }
    }

    fn refresh_screen(&mut self) -> anyhow::Result<()> {
        self.scroll();
        self.terminal.hide_cursor()?;
        self.terminal.move_cursor(0, 0)?;
        if self.should_quit {
            self.terminal.clear_screen()?;
            println!("Goodbye.\r");
        } else {
            self.draw_rows();
            self.draw_status_bar();
            self.draw_message_bar();
            let cursor_x = self.cursor_position.x.saturating_sub(self.offset.x) as u16;
            let cursor_y = self.cursor_position.y.saturating_sub(self.offset.y) as u16;
            self.terminal.move_cursor(cursor_x, cursor_y)?;
        }
        self.terminal.show_cursor()?;
        self.terminal.flush()?;
        Ok(())
    }

    fn scroll(&mut self) {
        let height = self.terminal.size.1.saturating_sub(2) as usize;
        let width = self.terminal.size.0 as usize;

        if self.cursor_position.y < self.offset.y {
            self.offset.y = self.cursor_position.y;
        } else if self.cursor_position.y >= self.offset.y + height {
            self.offset.y = self.cursor_position.y.saturating_sub(height) + 1;
        }

        if self.cursor_position.x < self.offset.x {
            self.offset.x = self.cursor_position.x;
        } else if self.cursor_position.x >= self.offset.x + width {
            self.offset.x = self.cursor_position.x.saturating_sub(width) + 1;
        }
    }

    fn draw_rows(&mut self) {
        let height = self.terminal.size.1.saturating_sub(2) as usize;
        let width = self.terminal.size.0 as usize;
        for terminal_row in 0..height {
            self.terminal.clear_current_line().unwrap();
            let file_row = terminal_row + self.offset.y;
            if let Some(row) = self.document.rows.get(file_row) {
                let start = self.offset.x.min(row.len());
                let end = (self.offset.x + width).min(row.len());
                if start < end {
                    print!("{}\r\n", &row[start..end]);
                } else {
                    print!("\r\n");
                }
            } else {
                if self.document.rows.is_empty() && terminal_row == height / 3 {
                    let welcome = format!("Text Editor -- version {}", VERSION);
                    let len = welcome.len().min(width);
                    let padding = (width.saturating_sub(len)) / 2;
                    let mut welcome_msg = String::new();
                    if padding > 0 {
                        welcome_msg.push('~');
                        welcome_msg.push_str(&" ".repeat(padding.saturating_sub(1)));
                    }
                    welcome_msg.push_str(&welcome[..len]);
                    print!("{}\r\n", welcome_msg);
                } else {
                    print!("~\r\n");
                }
            }
        }
    }

    fn draw_status_bar(&mut self) {
        self.terminal.set_bg_color(STATUS_BG_COLOR).unwrap();
        self.terminal.set_fg_color(STATUS_FG_COLOR).unwrap();

        let width = self.terminal.size.0 as usize;
        let modified = if self.document.dirty { " (modified)" } else { "" };
        let filename = if let Some(name) = &self.document.filename {
            name.file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("[No Name]")
        } else {
            "[No Name]"
        };
        let mut status = format!("{}{}", filename, modified);
        let line_indicator = format!(
            "{}/{}",
            self.cursor_position.y.saturating_add(1),
            self.document.row_count()
        );
        let len = status.len() + line_indicator.len();
        if width > len {
            status.push_str(&" ".repeat(width - len));
        }
        status.truncate(width.saturating_sub(line_indicator.len()));
        status.push_str(&line_indicator);
        status.truncate(width);

        print!("{}\r\n", status);
        self.terminal.reset_color().unwrap();
    }

    fn draw_message_bar(&mut self) {
        self.terminal.clear_current_line().unwrap();
        if Instant::now() - self.status_message.time < Duration::new(5, 0) {
            let width = self.terminal.size.0 as usize;
            let mut msg = self.status_message.text.clone();
            msg.truncate(width);
            print!("{}", msg);
        }
    }

    fn process_keypress(&mut self) -> anyhow::Result<()> {
        let key = Terminal::read_key()?;
        match key.code {
            KeyCode::Char('q') if key.modifiers == KeyModifiers::CONTROL => {
                if self.document.dirty {
                    self.status_message = StatusMessage::from(
                        "WARNING! File has unsaved changes. Press Ctrl-Q again to quit.".to_string()
                    );
                    self.document.dirty = false; // reset so next Ctrl-Q quits
                    return Ok(());
                }
                self.should_quit = true;
            }
            KeyCode::Char('s') if key.modifiers == KeyModifiers::CONTROL => {
                self.save();
            }
            KeyCode::Up => self.move_cursor(KeyCode::Up),
            KeyCode::Down => self.move_cursor(KeyCode::Down),
            KeyCode::Left => self.move_cursor(KeyCode::Left),
            KeyCode::Right => self.move_cursor(KeyCode::Right),
            KeyCode::PageUp => {
                let height = self.terminal.size.1.saturating_sub(2) as usize;
                for _ in 0..height {
                    self.move_cursor(KeyCode::Up);
                }
            }
            KeyCode::PageDown => {
                let height = self.terminal.size.1.saturating_sub(2) as usize;
                for _ in 0..height {
                    self.move_cursor(KeyCode::Down);
                }
            }
            KeyCode::Home => self.cursor_position.x = 0,
            KeyCode::End => {
                if let Some(row) = self.document.rows.get(self.cursor_position.y) {
                    self.cursor_position.x = row.len();
                }
            }
            KeyCode::Char(c) => {
                if key.modifiers == KeyModifiers::NONE || key.modifiers == KeyModifiers::SHIFT {
                    self.document.insert(self.cursor_position.x, self.cursor_position.y, c);
                    self.move_cursor(KeyCode::Right);
                }
            }
            KeyCode::Backspace => {
                if self.cursor_position.x > 0 || self.cursor_position.y > 0 {
                    if self.cursor_position.x == 0 {
                        let prev_len = self.document.rows[self.cursor_position.y - 1].len();
                        self.document.delete(self.cursor_position.x, self.cursor_position.y);
                        self.cursor_position.y -= 1;
                        self.cursor_position.x = prev_len;
                    } else {
                        self.document.delete(self.cursor_position.x, self.cursor_position.y);
                        self.move_cursor(KeyCode::Left);
                    }
                }
            }
            KeyCode::Delete => {
                self.document.delete_forward(self.cursor_position.x, self.cursor_position.y);
            }
            KeyCode::Enter => {
                self.document.insert_newline(self.cursor_position.x, self.cursor_position.y);
                self.cursor_position.x = 0;
                self.cursor_position.y += 1;
            }
            _ => (),
        }
        Ok(())
    }

    fn save(&mut self) {
        if self.document.filename.is_none() {
            self.status_message = StatusMessage::from("Error: No filename".to_string());
            return;
        }
        match self.document.save() {
            Ok(len) => {
                self.status_message = StatusMessage::from(format!("{} bytes written to disk", len));
            }
            Err(e) => {
                self.status_message = StatusMessage::from(format!("Error saving: {}", e));
            }
        }
    }

    fn move_cursor(&mut self, key: KeyCode) {
        let Position { mut x, mut y } = self.cursor_position;
        let height = self.document.rows.len();
        let mut width = if let Some(row) = self.document.rows.get(y) {
            row.len()
        } else {
            0
        };

        match key {
            KeyCode::Up => y = y.saturating_sub(1),
            KeyCode::Down => {
                if y < height {
                    y = y.saturating_add(1);
                }
            }
            KeyCode::Left => {
                if x > 0 {
                    x -= 1;
                } else if y > 0 {
                    y -= 1;
                    if let Some(row) = self.document.rows.get(y) {
                        x = row.len();
                    } else {
                        x = 0;
                    }
                }
            }
            KeyCode::Right => {
                if x < width {
                    x += 1;
                } else if y < height {
                    y += 1;
                    x = 0;
                }
            }
            _ => (),
        }

        // Snap x to line length
        width = if let Some(row) = self.document.rows.get(y) {
            row.len()
        } else {
            0
        };
        if x > width {
            x = width;
        }

        self.cursor_position = Position { x, y };
    }
}

fn die(e: anyhow::Error) {
    let _ = crossterm::terminal::disable_raw_mode();
    eprintln!("{}", e);
    std::process::exit(1);
}
