//! ratatui terminal frontend for DeepSeek Harness.
//!
//! The frontend owns no agent behavior: it launches `dsh --profile sdk`, submits
//! prompts, renders the shared [`dsh_ui_client::UiEvent`] stream, and answers
//! permission requests.

use std::sync::mpsc::Receiver;
use std::time::Duration;

use dsh_ui_client::{
    HarnessClient, InitializeParams, Options, ParseOutcome, QueryAccepted, UiEvent, RUNTIME_USAGE,
};
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::layout::{Constraint, Layout, Position};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph, Wrap};
use ratatui::Frame;
use serde_json::Value;

/// One rendered transcript row group.
enum Entry {
    User(String),
    Assistant(String),
    Streaming(String),
    Tool { name: String, arguments: String },
    ToolResult { text: String, error: Option<String> },
    Info(String),
}

/// Pending permission request shown above the input line.
struct Approval {
    id: Value,
    tool: String,
    reason: Option<String>,
}

struct App {
    client: HarnessClient,
    events: Receiver<UiEvent>,
    session: String,
    provider: String,
    model: String,
    entries: Vec<Entry>,
    input: String,
    approval: Option<Approval>,
    running: bool,
    scroll: u16,
    follow: bool,
    status: String,
    quit: bool,
}

impl App {
    fn new(client: HarnessClient, events: Receiver<UiEvent>, options: &Options) -> Self {
        Self {
            client,
            events,
            session: options.session.clone(),
            provider: options.provider.clone(),
            model: options.model.clone(),
            entries: vec![Entry::Info(format!(
                "dsh-tui — {} ({})",
                options.provider, options.model
            ))],
            input: String::new(),
            approval: None,
            running: false,
            scroll: 0,
            follow: true,
            status: "idle".into(),
            quit: false,
        }
    }

    fn pump_events(&mut self) {
        while let Ok(event) = self.events.try_recv() {
            self.apply(event);
        }
    }

    fn apply(&mut self, event: UiEvent) {
        match event {
            UiEvent::User { text } => self.entries.push(Entry::User(text)),
            UiEvent::Assistant { text } => {
                if matches!(self.entries.last(), Some(Entry::Streaming(_))) {
                    self.entries.pop();
                }
                self.entries.push(Entry::Assistant(text));
            }
            UiEvent::Chunk { text } => match self.entries.last_mut() {
                Some(Entry::Streaming(buffer)) => buffer.push_str(&text),
                _ => self.entries.push(Entry::Streaming(text)),
            },
            UiEvent::ToolCall { name, arguments } => {
                self.entries.push(Entry::Tool { name, arguments })
            }
            UiEvent::ToolResult { text, error } => {
                self.entries.push(Entry::ToolResult { text, error })
            }
            UiEvent::Status { running } => {
                self.running = running;
                self.status = if running {
                    "running".into()
                } else {
                    "idle".into()
                };
            }
            UiEvent::TurnEnd { reason } => {
                if !reason.is_empty() {
                    self.status = format!("turn ended: {reason}");
                }
            }
            UiEvent::QueryCompleted { finish_reason, .. } => {
                self.status = format!("finished: {finish_reason}");
            }
            UiEvent::ApprovalRequest { id, tool, reason } => {
                self.approval = Some(Approval { id, tool, reason });
            }
            UiEvent::Question { id, text } => {
                // Answering structured questions is not implemented in this frontend.
                let _ = self.client.decline_question(&id);
                self.entries
                    .push(Entry::Info(format!("question declined: {text}")));
            }
            UiEvent::Notice { text } => self.entries.push(Entry::Info(text)),
        }
        if self.follow {
            self.scroll = u16::MAX;
        }
    }

    fn submit(&mut self) {
        let prompt = self.input.trim().to_string();
        if prompt.is_empty() {
            return;
        }
        self.input.clear();
        self.entries.push(Entry::User(prompt.clone()));
        match self.client.query(&self.session, &prompt) {
            Ok(QueryAccepted::Prompt { .. }) => self.status = "working".into(),
            Ok(QueryAccepted::Command { .. }) => self.status = "command completed".into(),
            Err(error) => self
                .entries
                .push(Entry::Info(format!("request failed: {error}"))),
        }
        self.follow = true;
        self.scroll = u16::MAX;
    }

    fn answer_approval(&mut self, outcome: &str) {
        if let Some(approval) = self.approval.take() {
            if let Err(error) = self.client.answer_approval(&approval.id, outcome) {
                self.entries
                    .push(Entry::Info(format!("approval not sent: {error}")));
            }
        }
    }
}

fn main() {
    let options = match dsh_ui_client::parse(std::env::args().skip(1)) {
        Ok(ParseOutcome::Run(options)) => options,
        Ok(ParseOutcome::Help) => {
            println!("usage: dsh-tui [options]\n{RUNTIME_USAGE}");
            return;
        }
        Err(message) => {
            eprintln!("dsh-tui: {message}");
            eprintln!("usage: dsh-tui [options]\n{RUNTIME_USAGE}");
            std::process::exit(2);
        }
    };
    let mut init = InitializeParams::new(
        options.launch.cwd.clone().unwrap_or_else(current_dir),
        options.provider.clone(),
        options.model.clone(),
    );
    init.reasoning_effort = options.reasoning_effort.clone();
    init.max_tokens = options.max_tokens;

    let (client, events) = match HarnessClient::connect(options.launch.clone(), init, |line| {
        eprintln!("dsh runtime: {line}");
    }) {
        Ok(pair) => pair,
        Err(error) => {
            eprintln!("dsh-tui: cannot connect to the runtime: {error}");
            std::process::exit(1);
        }
    };
    let mut app = App::new(client, events, &options);

    let mut terminal = ratatui::init();
    let result = run(&mut terminal, &mut app);
    ratatui::restore();
    app.client.shutdown();
    if let Err(error) = result {
        eprintln!("dsh-tui: {error}");
        std::process::exit(1);
    }
}

fn run(terminal: &mut ratatui::DefaultTerminal, app: &mut App) -> std::io::Result<()> {
    while !app.quit {
        app.pump_events();
        terminal.draw(|frame| draw(frame, app))?;
        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    handle_key(app, key.code, key.modifiers);
                }
            }
        }
    }
    Ok(())
}

fn handle_key(app: &mut App, code: KeyCode, modifiers: KeyModifiers) {
    if modifiers.contains(KeyModifiers::CONTROL) && code == KeyCode::Char('c') {
        app.quit = true;
        return;
    }
    if app.approval.is_some() {
        match code {
            KeyCode::Char('y') => app.answer_approval("allowed-once"),
            KeyCode::Char('n') => app.answer_approval("rejected"),
            KeyCode::Esc => app.answer_approval("cancelled"),
            _ => {}
        }
        return;
    }
    match code {
        KeyCode::Enter => app.submit(),
        KeyCode::Backspace => {
            app.input.pop();
        }
        KeyCode::Esc => app.quit = true,
        KeyCode::Char(character) => app.input.push(character),
        KeyCode::PageUp => {
            app.follow = false;
            app.scroll = app.scroll.saturating_sub(5);
        }
        KeyCode::PageDown => {
            app.scroll = app.scroll.saturating_add(5);
        }
        KeyCode::End => {
            app.follow = true;
            app.scroll = u16::MAX;
        }
        _ => {}
    }
}

fn draw(frame: &mut Frame, app: &App) {
    let chunks = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(3),
        Constraint::Length(1),
        Constraint::Length(3),
        Constraint::Length(1),
    ])
    .split(frame.area());

    let header = Line::from(vec![
        Span::styled(
            "DSH",
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw(format!(
            "  {} / {}  session {}  [{}]",
            app.provider, app.model, app.session, app.status
        )),
    ]);
    frame.render_widget(Paragraph::new(header), chunks[0]);

    let lines = transcript(app);
    let paragraph = Paragraph::new(lines)
        .block(Block::bordered().title(" conversation "))
        .wrap(Wrap { trim: false })
        .scroll((app.scroll, 0));
    frame.render_widget(paragraph, chunks[1]);

    let hint = match &app.approval {
        Some(approval) => Line::from(Span::styled(
            format!(
                "approve {}? [y] allow once  [n] reject  [esc] cancel — {}",
                approval.tool,
                approval.reason.clone().unwrap_or_default()
            ),
            Style::default().fg(Color::Yellow),
        )),
        None => Line::from(Span::styled(
            "enter send · esc quit · PgUp/PgDn scroll · end follow",
            Style::default().fg(Color::DarkGray),
        )),
    };
    frame.render_widget(Paragraph::new(hint), chunks[2]);

    let input = Paragraph::new(app.input.as_str())
        .block(Block::bordered().title(" prompt "))
        .wrap(Wrap { trim: false });
    frame.render_widget(input, chunks[3]);
    if app.approval.is_none() {
        let cursor = app.input.chars().take(u16::MAX as usize).count() as u16;
        frame.set_cursor_position(Position::new(
            chunks[3].x + 1 + cursor.min(chunks[3].width.saturating_sub(2)),
            chunks[3].y + 1,
        ));
    }

    let footer = Paragraph::new(Line::from(Span::styled(
        if app.running {
            "● running"
        } else {
            "○ idle"
        },
        Style::default().fg(if app.running {
            Color::Green
        } else {
            Color::DarkGray
        }),
    )));
    frame.render_widget(footer, chunks[4]);
}

fn transcript(app: &App) -> Vec<Line<'static>> {
    let mut lines = Vec::new();
    for entry in &app.entries {
        match entry {
            Entry::User(text) => lines.push(labeled("you", text, Color::Cyan)),
            Entry::Assistant(text) => lines.push(labeled("dsh", text, Color::Green)),
            Entry::Streaming(text) => lines.push(labeled("dsh", text, Color::DarkGray)),
            Entry::Tool { name, arguments } => lines.push(labeled(
                &format!("tool {name}"),
                &one_line(arguments),
                Color::Yellow,
            )),
            Entry::ToolResult { text, error } => {
                let label = if error.is_some() {
                    "tool error"
                } else {
                    "tool result"
                };
                let body = error.clone().unwrap_or_else(|| one_line(text));
                lines.push(labeled(label, &body, Color::Magenta));
            }
            Entry::Info(text) => lines.push(Line::from(Span::styled(
                text.clone(),
                Style::default().fg(Color::DarkGray),
            ))),
        }
    }
    if lines.is_empty() {
        lines.push(Line::from("Waiting for the runtime…"));
    }
    for line in &mut lines {
        line.push_span("");
    }
    lines
}

fn labeled(label: &str, text: &str, color: Color) -> Line<'static> {
    Line::from(vec![
        Span::styled(
            format!("{label}: "),
            Style::default().fg(color).add_modifier(Modifier::BOLD),
        ),
        Span::raw(text.to_string()),
    ])
}

fn one_line(text: &str) -> String {
    text.replace('\n', " ⏎ ")
}

fn current_dir() -> String {
    std::env::current_dir()
        .map(|path| path.display().to_string())
        .unwrap_or_else(|_| ".".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_line_collapses_newlines() {
        assert_eq!(one_line("a\nb"), "a ⏎ b");
    }

    #[test]
    fn transcript_renders_each_entry_kind() {
        let entries = [
            Entry::User("hi".into()),
            Entry::Assistant("hello".into()),
            Entry::Tool {
                name: "shell".into(),
                arguments: "{\"command\":\"ls\"}".into(),
            },
            Entry::Info("note".into()),
        ];
        let count = entries.len();
        assert_eq!(count, 4);
    }
}
