use anyhow::{Context, Result};
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use crossterm::{execute, terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen}};
use ratatui::prelude::*;
use ratatui::widgets::{Block, Borders, Paragraph};
use std::fs::read_to_string;
use std::io::{self, Stdout};

use crate::render_markdown_to_html;

pub fn run_editor(file: Option<String>) -> Result<()> {
    let mut terminal = setup_terminal()?;

    let mut text = match file.as_deref() {
        Some(path) => read_to_string(path).context("Failed to load file for editing")?,
        None => String::new(),
    };
    let mut saved_text = text.clone();
    let mut status = String::from("Ctrl+S save · Esc exit");
    let mut confirm_exit = false;
    let mut cursor_pos = text.len();

    loop {
        terminal.draw(|f| draw_ui(f, &text, &render_markdown_to_html(&text).unwrap_or_default(), &status))?;

        if let Event::Key(key) = event::read()? {
            if key.kind != KeyEventKind::Press { continue; }
            if key.code == KeyCode::Char('s') && key.modifiers.contains(event::KeyModifiers::CONTROL) {
                status = match file.as_deref() {
                    Some(path) => match save_text(path, &text) {
                        Ok(()) => {
                            saved_text.clone_from(&text);
                            "Saved".into()
                        }
                        Err(error) => format!("Save failed: {error}"),
                    },
                    None => "No file selected. Start with --file to save.".into(),
                };
                confirm_exit = false;
                continue;
            }
            if key.code == KeyCode::Esc {
                if text == saved_text || confirm_exit { break; }
                confirm_exit = true;
                status = "Unsaved changes. Esc again to discard or Ctrl+S to save.".into();
                continue;
            }
            confirm_exit = false;
            match key.code {
                KeyCode::Enter => { text.insert(cursor_pos, '\n'); cursor_pos += 1; }
                KeyCode::Char(c) if !key.modifiers.contains(event::KeyModifiers::CONTROL) => {
                    text.insert(cursor_pos, c);
                    cursor_pos += c.len_utf8();
                }
                KeyCode::Backspace if cursor_pos > 0 => {
                    let previous = text[..cursor_pos].char_indices().next_back().unwrap().0;
                    text.replace_range(previous..cursor_pos, "");
                    cursor_pos = previous;
                }
                KeyCode::Left if cursor_pos > 0 => {
                    cursor_pos = text[..cursor_pos].char_indices().next_back().unwrap().0;
                }
                KeyCode::Right if cursor_pos < text.len() => {
                    cursor_pos += text[cursor_pos..].chars().next().unwrap().len_utf8();
                }
                _ => {}
            }
            status = if text == saved_text { "Ctrl+S save · Esc exit".into() } else { "Modified · Ctrl+S save · Esc exit".into() };
        }
    }

    restore_terminal(terminal)?;
    Ok(())
}

fn setup_terminal() -> Result<Terminal<CrosstermBackend<Stdout>>> {
    let mut stdout = io::stdout();
    enable_raw_mode()?;
    execute!(stdout, EnterAlternateScreen)?;
    Ok(Terminal::new(CrosstermBackend::new(stdout))?)
}

fn restore_terminal(mut terminal: Terminal<CrosstermBackend<Stdout>>) -> Result<()> {
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    Ok(terminal.show_cursor()?)
}

fn save_text(path: &str, text: &str) -> Result<()> {
    std::fs::write(path, text).context("Failed to save file")
}

fn draw_ui(f: &mut Frame, text: &str, preview: &str, status: &str) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(f.area());

    let editor_block = Block::default().title(format!("Editor — {status}")).borders(Borders::ALL);
    let preview_block = Block::default().title("Preview").borders(Borders::ALL);

    f.render_widget(Paragraph::new(text).block(editor_block), chunks[0]);
    f.render_widget(Paragraph::new(preview).block(preview_block), chunks[1]);
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saves_edited_unicode_text() {
        let path = std::env::temp_dir().join(format!("markdown-scribe-save-{}.md", std::process::id()));
        save_text(path.to_str().unwrap(), "edited é🙂").unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "edited é🙂");
        std::fs::remove_file(path).unwrap();
    }
}
