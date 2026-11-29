use dioxus::prelude::*;

use crate::icons::{Icon, IconName};
use crate::inputs::{Button, ButtonVariant, ControlSize};
use crate::CONNECT_WIDGETS_VERSION;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TerminalLineKind {
    Command,
    Output,
    Success,
    Error,
    Info,
}

impl TerminalLineKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Command => "command",
            Self::Output => "output",
            Self::Success => "success",
            Self::Error => "error",
            Self::Info => "info",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TerminalLine {
    pub id: u64,
    pub kind: TerminalLineKind,
    pub text: String,
}

impl TerminalLine {
    pub fn new(id: u64, kind: TerminalLineKind, text: impl Into<String>) -> Self {
        Self {
            id,
            kind,
            text: text.into(),
        }
    }
}

/// Splits a shell-style command line into tokens, respecting double-quoted segments.
pub fn parse_repl_tokens(raw: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;
    for ch in raw.trim().chars() {
        match ch {
            '"' => in_quotes = !in_quotes,
            c if c.is_whitespace() && !in_quotes => {
                if !current.is_empty() {
                    tokens.push(std::mem::take(&mut current));
                }
            }
            c => current.push(c),
        }
    }
    if !current.is_empty() {
        tokens.push(current);
    }
    tokens
}

/// Evaluates built-in studio REPL commands (`help`, `version`, `stats`, `echo`).
pub fn execute_builtin_repl_command(raw: &str) -> Option<(TerminalLineKind, String)> {
    let tokens = parse_repl_tokens(raw);
    let head = tokens.first()?.to_ascii_lowercase();
    match head.as_str() {
        "help" => Some((
            TerminalLineKind::Info,
            "Built-ins: help | version | stats | echo <msg> | clear".to_string(),
        )),
        "version" => Some((
            TerminalLineKind::Success,
            format!("connect-widgets v{CONNECT_WIDGETS_VERSION} (Rust 2021 · Dioxus 0.6)"),
        )),
        "stats" => Some((
            TerminalLineKind::Output,
            "140+ controls · 15 embedded CSS sheets · unsafe_code = forbid".to_string(),
        )),
        "echo" => {
            let rest = if tokens.len() > 1 {
                tokens[1..].join(" ")
            } else {
                String::new()
            };
            Some((TerminalLineKind::Output, rest))
        }
        _ => None,
    }
}

fn dispatch_repl_command(
    raw_cmd: String,
    prompt_sig: Signal<String>,
    mut lines: Signal<Vec<TerminalLine>>,
    mut next_id: Signal<u64>,
    mut input_val: Signal<String>,
    mut history: Signal<Vec<String>>,
    mut hist_cursor: Signal<Option<usize>>,
    on_command: Option<EventHandler<String>>,
) {
    let trimmed = raw_cmd.trim().to_string();
    if trimmed.is_empty() {
        return;
    }
    history.write().push(trimmed.clone());
    hist_cursor.set(None);

    if trimmed.eq_ignore_ascii_case("clear") {
        lines.write().clear();
        input_val.set(String::new());
        return;
    }

    let cmd_id = *next_id.peek();
    let out_id = cmd_id + 1;
    next_id.set(cmd_id + 2);

    let cmd_display = format!("{} {}", prompt_sig.read(), trimmed);
    lines
        .write()
        .push(TerminalLine::new(cmd_id, TerminalLineKind::Command, cmd_display));

    if let Some((kind, reply)) = execute_builtin_repl_command(&trimmed) {
        lines.write().push(TerminalLine::new(out_id, kind, reply));
    } else {
        let fallback = format!("Unknown command '{trimmed}'. Try 'help'.");
        lines
            .write()
            .push(TerminalLine::new(out_id, TerminalLineKind::Error, fallback));
    }

    if let Some(cb) = &on_command {
        cb.call(trimmed);
    }
    input_val.set(String::new());
}

#[component]
pub fn CommandTerminal(
    #[props(default = "Studio REPL".to_string())] title: String,
    #[props(default = "cw>".to_string())] prompt: String,
    #[props(default)] initial_lines: Vec<TerminalLine>,
    #[props(default)] on_command: Option<EventHandler<String>>,
    #[props(default)] class: String,
) -> Element {
    let prompt_sig = use_signal(|| prompt.clone());
    let lines = use_signal(|| {
        if initial_lines.is_empty() {
            vec![
                TerminalLine::new(
                    1,
                    TerminalLineKind::Info,
                    "ConnectWidgets Interactive REPL — type 'help' or press ↑/↓ for history.",
                ),
                TerminalLine::new(
                    2,
                    TerminalLineKind::Success,
                    format!("Ready · v{CONNECT_WIDGETS_VERSION}"),
                ),
            ]
        } else {
            initial_lines
        }
    });
    let next_id = use_signal(|| 100_u64);
    let mut input_val = use_signal(String::new);
    let history: Signal<Vec<String>> = use_signal(|| {
        vec![
            "help".to_string(),
            "stats".to_string(),
            "version".to_string(),
        ]
    });
    let mut hist_cursor: Signal<Option<usize>> = use_signal(|| None);

    let quick_cmds = ["help", "stats", "version", "clear"];

    rsx! {
        div {
            class: "cw-repl-shell {class}",
            role: "region",
            "aria-label": "{title}",
            div {
                class: "cw-repl-header",
                div {
                    class: "cw-row",
                    style: "gap:10px;",
                    span {
                        class: "cw-repl-dots",
                        span { class: "cw-repl-dot", style: "background:#fb7185;" }
                        span { class: "cw-repl-dot", style: "background:#fbbf24;" }
                        span { class: "cw-repl-dot", style: "background:#34d399;" }
                    }
                    span { class: "cw-mono cw-text-xs cw-text-fg", style: "font-weight:700;", "{title}" }
                }
                div {
                    class: "cw-row",
                    style: "gap:5px;",
                    for qc in quick_cmds {
                        {
                            let cmd_str = qc.to_string();
                            rsx! {
                                Button {
                                    key: "{qc}",
                                    size: ControlSize::Sm,
                                    variant: ButtonVariant::Subtle,
                                    onclick: move |_| {
                                        dispatch_repl_command(
                                            cmd_str.clone(),
                                            prompt_sig,
                                            lines,
                                            next_id,
                                            input_val,
                                            history,
                                            hist_cursor,
                                            on_command,
                                        );
                                    },
                                    "{qc}"
                                }
                            }
                        }
                    }
                }
            }
            div {
                class: "cw-repl-log cw-mono",
                for line in lines() {
                    {
                        let kind_attr = line.kind.as_str();
                        rsx! {
                            div {
                                key: "{line.id}",
                                class: "cw-repl-line",
                                "data-kind": "{kind_attr}",
                                "{line.text}"
                            }
                        }
                    }
                }
            }
            div {
                class: "cw-repl-input-bar",
                span { class: "cw-mono cw-text-xs", style: "color:var(--cw-accent-primary);font-weight:700;", "{prompt}" }
                input {
                    class: "cw-repl-input cw-mono",
                    r#type: "text",
                    placeholder: "Enter studio command (help, stats, echo \"hello\")...",
                    value: "{input_val}",
                    oninput: move |e| input_val.set(e.value()),
                    onkeydown: move |e| match e.key() {
                        Key::Enter => {
                            e.prevent_default();
                            let pending = input_val();
                            dispatch_repl_command(
                                pending,
                                prompt_sig,
                                lines,
                                next_id,
                                input_val,
                                history,
                                hist_cursor,
                                on_command,
                            );
                        }
                        Key::ArrowUp => {
                            e.prevent_default();
                            let h = history.read();
                            if !h.is_empty() {
                                let next_idx = match hist_cursor() {
                                    Some(0) => 0,
                                    Some(i) => i - 1,
                                    None => h.len() - 1,
                                };
                                let chosen = h[next_idx].clone();
                                drop(h);
                                hist_cursor.set(Some(next_idx));
                                input_val.set(chosen);
                            }
                        }
                        Key::ArrowDown => {
                            e.prevent_default();
                            let h = history.read();
                            if let Some(i) = hist_cursor() {
                                if i + 1 < h.len() {
                                    let chosen = h[i + 1].clone();
                                    drop(h);
                                    hist_cursor.set(Some(i + 1));
                                    input_val.set(chosen);
                                } else {
                                    drop(h);
                                    hist_cursor.set(None);
                                    input_val.set(String::new());
                                }
                            }
                        }
                        _ => {}
                    },
                }
                Button {
                    size: ControlSize::Sm,
                    variant: ButtonVariant::Accent,
                    onclick: move |_| {
                        let pending = input_val();
                        dispatch_repl_command(
                            pending,
                            prompt_sig,
                            lines,
                            next_id,
                            input_val,
                            history,
                            hist_cursor,
                            on_command,
                        );
                    },
                    "Run"
                }
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnvVarRow {
    pub key: String,
    pub value: String,
    pub secret: bool,
}

impl EnvVarRow {
    pub fn new(key: impl Into<String>, value: impl Into<String>, secret: bool) -> Self {
        Self {
            key: key.into(),
            value: value.into(),
            secret,
        }
    }
}

/// Masks a secret token for safe preview display, preserving length up to 12 bullets.
pub fn mask_secret_value(val: &str) -> String {
    let count = val.chars().count().clamp(6, 12);
    "•".repeat(count)
}

#[component]
pub fn EnvVarEditor(
    #[props(default = "Environment Variables".to_string())] title: String,
    rows: Vec<EnvVarRow>,
    on_change: EventHandler<Vec<EnvVarRow>>,
    #[props(default)] class: String,
) -> Element {
    let mut revealed_keys: Signal<Vec<String>> = use_signal(Vec::new);
    let mut draft_key = use_signal(String::new);
    let mut draft_val = use_signal(String::new);
    let mut draft_secret = use_signal(|| false);

    let count_str = format!("{} vars", rows.len());

    rsx! {
        div {
            class: "cw-env-editor {class}",
            div {
                class: "cw-row-between",
                span { class: "cw-text-sm cw-text-fg", style: "font-weight:700;", "{title}" }
                span { class: "cw-mono cw-text-xs cw-text-muted", "{count_str}" }
            }
            for (idx, row) in rows.iter().enumerate() {
                {
                    let is_revealed = !row.secret || revealed_keys.read().contains(&row.key);
                    let input_type = if is_revealed { "text" } else { "password" };
                    let eye_icon = if is_revealed { IconName::EyeOff } else { IconName::Eye };
                    let rows_for_key = rows.clone();
                    let rows_for_val = rows.clone();
                    let rows_for_del = rows.clone();
                    let row_key_id = row.key.clone();
                    rsx! {
                        div {
                            key: "env-{idx}",
                            class: "cw-env-row",
                            input {
                                class: "cw-env-cell-input cw-mono",
                                r#type: "text",
                                value: "{row.key}",
                                "aria-label": "Environment variable key",
                                oninput: move |e| {
                                    let mut next = rows_for_key.clone();
                                    if let Some(slot) = next.get_mut(idx) {
                                        slot.key = e.value();
                                    }
                                    on_change.call(next);
                                },
                            }
                            input {
                                class: "cw-env-cell-input cw-mono",
                                r#type: "{input_type}",
                                value: "{row.value}",
                                "aria-label": "Environment variable value",
                                oninput: move |e| {
                                    let mut next = rows_for_val.clone();
                                    if let Some(slot) = next.get_mut(idx) {
                                        slot.value = e.value();
                                    }
                                    on_change.call(next);
                                },
                            }
                            div {
                                class: "cw-row cw-shrink-0",
                                style: "gap:3px;",
                                if row.secret {
                                    button {
                                        r#type: "button",
                                        aria_label: if is_revealed { "Hide value" } else { "Reveal value" },
                                        class: "cw-icon-btn cw-icon-btn-sm cw-btn-subtle",
                                        style: "width:28px;height:28px;",
                                        onclick: move |_| {
                                            let mut rk = revealed_keys.write();
                                            if let Some(pos) = rk.iter().position(|k| k == &row_key_id) {
                                                rk.remove(pos);
                                            } else {
                                                rk.push(row_key_id.clone());
                                            }
                                        },
                                        Icon { name: eye_icon, size: 13 }
                                    }
                                }
                                button {
                                    r#type: "button",
                                    aria_label: "Delete variable",
                                    class: "cw-icon-btn cw-icon-btn-sm cw-btn-subtle",
                                    style: "width:28px;height:28px;",
                                    onclick: move |_| {
                                        let mut next = rows_for_del.clone();
                                        if idx < next.len() {
                                            next.remove(idx);
                                        }
                                        on_change.call(next);
                                    },
                                    Icon { name: IconName::Trash, size: 13 }
                                }
                            }
                        }
                    }
                }
            }
            div {
                class: "cw-env-row",
                input {
                    class: "cw-env-cell-input cw-mono",
                    r#type: "text",
                    placeholder: "NEW_KEY",
                    value: "{draft_key}",
                    oninput: move |e| draft_key.set(e.value()),
                }
                input {
                    class: "cw-env-cell-input cw-mono",
                    r#type: if draft_secret() { "password" } else { "text" },
                    placeholder: "Value...",
                    value: "{draft_val}",
                    oninput: move |e| draft_val.set(e.value()),
                }
                div {
                    class: "cw-row cw-shrink-0",
                    style: "gap:4px;",
                    button {
                        r#type: "button",
                        aria_label: "Toggle secret value",
                        class: if draft_secret() {
                            "cw-icon-btn cw-icon-btn-sm cw-btn-accent"
                        } else {
                            "cw-icon-btn cw-icon-btn-sm cw-btn-subtle"
                        },
                        style: "width:28px;height:28px;",
                        onclick: move |_| draft_secret.set(!draft_secret()),
                        Icon { name: IconName::Lock, size: 13 }
                    }
                    button {
                        r#type: "button",
                        class: "cw-btn cw-btn-sm cw-btn-standard",
                        style: "height:28px;padding:0 9px;",
                        onclick: move |_| {
                            let k = draft_key().trim().to_string();
                            if !k.is_empty() {
                                let mut next = rows.clone();
                                next.push(EnvVarRow::new(k, draft_val(), draft_secret()));
                                on_change.call(next);
                                draft_key.set(String::new());
                                draft_val.set(String::new());
                            }
                        },
                        "+ Add"
                    }
                }
            }
        }
    }
}
