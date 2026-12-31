//! GTK4 native frontend for DeepSeek Harness.
//!
//! The window shows one session transcript. Prompts go to the same SDK runtime
//! JSON-RPC endpoint the terminal frontend uses, and permission requests appear
//! as an inline decision bar.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::mpsc::Receiver;
use std::time::Duration;

use dsh_ui_client::{
    HarnessClient, InitializeParams, ParseOutcome, QueryAccepted, UiEvent, RUNTIME_USAGE,
};
use gtk::glib;
use gtk::prelude::*;
use gtk::{
    Application, ApplicationWindow, Box as GtkBox, Button, Entry, HeaderBar, Label, Orientation,
    Revealer, ScrolledWindow, TextView, WrapMode,
};
use serde_json::Value;

/// Widgets and runtime state the window closures share.
struct Ui {
    client: HarnessClient,
    session: String,
    transcript: TextView,
    input: Entry,
    status: Label,
    approval: Revealer,
    approval_label: Label,
    pending_approval: Option<Value>,
}

fn main() -> glib::ExitCode {
    let options = match dsh_ui_client::parse(std::env::args().skip(1)) {
        Ok(ParseOutcome::Run(options)) => options,
        Ok(ParseOutcome::Help) => {
            println!("usage: dsh-gtk4 [options]\n{RUNTIME_USAGE}");
            return glib::ExitCode::SUCCESS;
        }
        Err(message) => {
            eprintln!("dsh-gtk4: {message}");
            eprintln!("usage: dsh-gtk4 [options]\n{RUNTIME_USAGE}");
            return glib::ExitCode::FAILURE;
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
            eprintln!("dsh-gtk4: cannot connect to the runtime: {error}");
            return glib::ExitCode::FAILURE;
        }
    };

    let application = Application::builder()
        .application_id("dev.deepseek.dsh.native")
        .build();
    let session = options.session;
    // `connect_activate` is a `Fn` closure, so the runtime is handed out once.
    let startup = RefCell::new(Some((client, events)));
    application.connect_activate(move |app| {
        let Some((client, events)) = startup.borrow_mut().take() else {
            return;
        };
        build_window(app, client, events, session.clone());
    });
    // GTK's own parser rejects the frontend flags parsed above.
    application.run_with_args::<&str>(&[])
}

fn build_window(
    app: &Application,
    client: HarnessClient,
    events: Receiver<UiEvent>,
    session: String,
) {
    let window = ApplicationWindow::builder()
        .application(app)
        .title("DeepSeek Harness")
        .default_width(960)
        .default_height(720)
        .build();

    let status = Label::new(Some("idle"));
    let header = HeaderBar::new();
    header.set_title_widget(Some(&Label::new(Some("DeepSeek Harness"))));
    header.pack_end(&status);
    window.set_titlebar(Some(&header));

    let transcript = TextView::builder()
        .editable(false)
        .cursor_visible(false)
        .monospace(true)
        .wrap_mode(WrapMode::WordChar)
        .build();
    let scroller = ScrolledWindow::builder()
        .child(&transcript)
        .vexpand(true)
        .build();

    let approval_label = Label::new(None);
    approval_label.set_xalign(0.0);
    let allow = Button::with_label("Allow once");
    let reject = Button::with_label("Reject");
    let approval_actions = GtkBox::new(Orientation::Horizontal, 6);
    approval_actions.append(&allow);
    approval_actions.append(&reject);
    let approval_box = GtkBox::new(Orientation::Vertical, 6);
    approval_box.append(&approval_label);
    approval_box.append(&approval_actions);
    let approval = Revealer::builder()
        .child(&approval_box)
        .reveal_child(false)
        .build();

    let input = Entry::builder()
        .placeholder_text("Message DeepSeek Harness")
        .hexpand(true)
        .build();
    let send = Button::with_label("Send");
    let composer = GtkBox::new(Orientation::Horizontal, 6);
    composer.append(&input);
    composer.append(&send);

    let root = GtkBox::new(Orientation::Vertical, 6);
    root.set_margin_top(6);
    root.set_margin_bottom(6);
    root.set_margin_start(6);
    root.set_margin_end(6);
    root.append(&scroller);
    root.append(&approval);
    root.append(&composer);
    window.set_child(Some(&root));

    let ui = Rc::new(RefCell::new(Ui {
        client,
        session,
        transcript,
        input,
        status,
        approval,
        approval_label,
        pending_approval: None,
    }));

    {
        let ui = Rc::clone(&ui);
        send.connect_clicked(move |_| submit(&ui));
    }
    {
        let ui = Rc::clone(&ui);
        let input = ui.borrow().input.clone();
        input.connect_activate(move |_| submit(&ui));
    }
    {
        let ui = Rc::clone(&ui);
        allow.connect_clicked(move |_| answer(&ui, "allowed-once"));
    }
    {
        let ui = Rc::clone(&ui);
        reject.connect_clicked(move |_| answer(&ui, "rejected"));
    }

    let events = RefCell::new(events);
    let ui_for_events = Rc::clone(&ui);
    glib::timeout_add_local(Duration::from_millis(100), move || {
        while let Ok(event) = events.borrow_mut().try_recv() {
            apply(&ui_for_events, event);
        }
        glib::ControlFlow::Continue
    });

    window.present();
    append(
        &transcript_of(&ui),
        "Connected. Type a message to begin.\n\n",
    );
}

fn transcript_of(ui: &Rc<RefCell<Ui>>) -> TextView {
    ui.borrow().transcript.clone()
}

fn submit(ui: &Rc<RefCell<Ui>>) {
    let (prompt, session) = {
        let state = ui.borrow();
        (state.input.text().to_string(), state.session.clone())
    };
    if prompt.trim().is_empty() {
        return;
    }
    {
        let state = ui.borrow();
        state.input.set_text("");
    }
    append(&transcript_of(ui), &format!("you: {prompt}\n\n"));
    let outcome = ui.borrow().client.query(&session, &prompt);
    let status = ui.borrow().status.clone();
    match outcome {
        Ok(QueryAccepted::Prompt { .. }) => status.set_text("working"),
        Ok(QueryAccepted::Command { .. }) => status.set_text("command completed"),
        Err(error) => append(&transcript_of(ui), &format!("request failed: {error}\n\n")),
    }
}

fn answer(ui: &Rc<RefCell<Ui>>, outcome: &str) {
    let pending = {
        let mut state = ui.borrow_mut();
        let pending = state.pending_approval.take();
        state.approval.set_reveal_child(false);
        pending
    };
    if let Some(id) = pending {
        let result = ui.borrow().client.answer_approval(&id, outcome);
        if let Err(error) = result {
            append(
                &transcript_of(ui),
                &format!("approval not sent: {error}\n\n"),
            );
        }
    }
}

fn apply(ui: &Rc<RefCell<Ui>>, event: UiEvent) {
    let transcript = transcript_of(ui);
    match event {
        UiEvent::User { text } => append(&transcript, &format!("you: {text}\n\n")),
        UiEvent::Assistant { text } => append(&transcript, &format!("dsh: {text}\n\n")),
        UiEvent::Chunk { text } => append(&transcript, &text),
        UiEvent::ToolCall { name, arguments } => {
            append(&transcript, &format!("tool {name}: {arguments}\n\n"))
        }
        UiEvent::ToolResult { text, error } => {
            let body = error.unwrap_or(text);
            append(&transcript, &format!("result: {body}\n\n"));
        }
        UiEvent::Status { running } => {
            ui.borrow()
                .status
                .set_text(if running { "running" } else { "idle" })
        }
        UiEvent::TurnEnd { reason } => {
            if !reason.is_empty() {
                ui.borrow()
                    .status
                    .set_text(&format!("turn ended: {reason}"));
            }
        }
        UiEvent::QueryCompleted { finish_reason, .. } => ui
            .borrow()
            .status
            .set_text(&format!("finished: {finish_reason}")),
        UiEvent::ApprovalRequest { id, tool, reason } => {
            let mut state = ui.borrow_mut();
            state
                .approval_label
                .set_text(&format!("Approve {tool}? {}", reason.unwrap_or_default()));
            state.approval.set_reveal_child(true);
            state.pending_approval = Some(id);
        }
        UiEvent::Question { id, text } => {
            let result = ui.borrow().client.decline_question(&id);
            if let Err(error) = result {
                append(&transcript, &format!("question not declined: {error}\n\n"));
            }
            append(&transcript, &format!("question declined: {text}\n\n"));
        }
        UiEvent::Notice { text } => append(&transcript, &format!("{text}\n\n")),
    }
}

fn append(view: &TextView, text: &str) {
    let buffer = view.buffer();
    let mut end = buffer.end_iter();
    buffer.insert(&mut end, text);
    let mut end = buffer.end_iter();
    view.scroll_to_iter(&mut end, 0.0, false, 0.0, 0.0);
}

fn current_dir() -> String {
    std::env::current_dir()
        .map(|path| path.display().to_string())
        .unwrap_or_else(|_| ".".into())
}
