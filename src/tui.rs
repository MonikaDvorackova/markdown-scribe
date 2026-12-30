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

    let mut text = String::new();
    if let Some(f) = file {
        text = read_to_string(&f).context("Failed to load file for editing")?;
    }

    let mut cursor_pos = text.len(); // Simple cursor at end

    loop {
        terminal.draw(|f| draw_ui(f, &text, &render_markdown_to_html(&text).unwrap_or_default()))?;

        if let Event::Key(key) = event::read()? {
            if key.kind == KeyEventKind::Press {
                match key.code {
                    KeyCode::Esc => break,
                    KeyCode::Enter => insert_char(&mut text, &mut cursor_pos, '\n'),
                    KeyCode::Char(c) => insert_char(&mut text, &mut cursor_pos, c),
                    KeyCode::Backspace => backspace(&mut text, &mut cursor_pos),
                    KeyCode::Left => cursor_pos = previous_boundary(&text, cursor_pos),
                    KeyCode::Right => cursor_pos = next_boundary(&text, cursor_pos),
                    _ => {}
                }
            }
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

fn draw_ui(f: &mut Frame, text: &str, preview: &str) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(f.area());

    let editor_block = Block::default().title("Editor").borders(Borders::ALL);
    let preview_block = Block::default().title("Preview").borders(Borders::ALL);

    f.render_widget(Paragraph::new(text).block(editor_block), chunks[0]);
    f.render_widget(Paragraph::new(preview).block(preview_block), chunks[1]);
}
// Cursor positions are UTF-8 byte offsets at character boundaries.
fn previous_boundary(text: &str, pos: usize) -> usize {
    text[..pos].char_indices().next_back().map_or(0, |(i, _)| i)
}

fn next_boundary(text: &str, pos: usize) -> usize {
    text[pos..].chars().next().map_or(pos, |c| pos + c.len_utf8())
}

fn insert_char(text: &mut String, pos: &mut usize, c: char) {
    text.insert(*pos, c);
    *pos += c.len_utf8();
}

fn backspace(text: &mut String, pos: &mut usize) {
    if *pos > 0 {
        let previous = previous_boundary(text, *pos);
        text.replace_range(previous..*pos, "");
        *pos = previous;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cursor_edits_multibyte_characters() {
        let mut text = String::from("aé🙂z");
        let mut pos = text.len();
        pos = previous_boundary(&text, pos);
        pos = previous_boundary(&text, pos);
        assert_eq!(&text[pos..], "🙂z");
        pos = next_boundary(&text, pos);
        backspace(&mut text, &mut pos);
        assert_eq!(text, "aéz");
        insert_char(&mut text, &mut pos, 'ě');
        assert_eq!(text, "aéěz");
        assert_eq!(&text[pos..], "z");
        assert_eq!(previous_boundary(&text, 0), 0);
        assert_eq!(next_boundary(&text, text.len()), text.len());
    }
}
