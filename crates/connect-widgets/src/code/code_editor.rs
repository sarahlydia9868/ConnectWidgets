use dioxus::prelude::*;

use crate::inputs::{Button, ButtonVariant, ControlSize};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CodeTokenKind {
    Keyword,
    TypeIdent,
    StringLit,
    Comment,
    NumberLit,
    MacroCall,
    Plain,
}

impl CodeTokenKind {
    pub fn css_class(self) -> &'static str {
        match self {
            Self::Keyword => "cw-tok-kw",
            Self::TypeIdent => "cw-tok-ty",
            Self::StringLit => "cw-tok-str",
            Self::Comment => "cw-tok-cmt",
            Self::NumberLit => "cw-tok-num",
            Self::MacroCall => "cw-tok-mac",
            Self::Plain => "cw-tok-plain",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CodeToken {
    pub kind: CodeTokenKind,
    pub text: String,
}

const RUST_WGSL_KEYWORDS: &[&str] = &[
    "fn", "pub", "let", "mut", "struct", "enum", "impl", "match", "return", "use", "const",
    "async", "await", "if", "else", "for", "in", "while", "true", "false", "mod", "crate", "self",
    "Self", "uniform", "var",
];

/// Lightweight zero-dependency Rust/WGSL single-line tokenizer.
pub fn tokenize_code_line(line: &str) -> Vec<CodeToken> {
    let mut out = Vec::new();
    let chars: Vec<char> = line.chars().collect();
    let n = chars.len();
    let mut i = 0;

    while i < n {
        if i + 1 < n && chars[i] == '/' && chars[i + 1] == '/' {
            let rest: String = chars[i..].iter().collect();
            out.push(CodeToken {
                kind: CodeTokenKind::Comment,
                text: rest,
            });
            break;
        }
        if chars[i] == '"' {
            let start = i;
            i += 1;
            while i < n {
                if chars[i] == '\\' && i + 1 < n {
                    i += 2;
                    continue;
                }
                if chars[i] == '"' {
                    i += 1;
                    break;
                }
                i += 1;
            }
            let lit: String = chars[start..i].iter().collect();
            out.push(CodeToken {
                kind: CodeTokenKind::StringLit,
                text: lit,
            });
            continue;
        }
        if chars[i].is_ascii_alphabetic() || chars[i] == '_' {
            let start = i;
            while i < n && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            if i < n && chars[i] == '!' {
                i += 1;
                let mac: String = chars[start..i].iter().collect();
                out.push(CodeToken {
                    kind: CodeTokenKind::MacroCall,
                    text: mac,
                });
                continue;
            }
            let word: String = chars[start..i].iter().collect();
            let kind = if RUST_WGSL_KEYWORDS.contains(&word.as_str()) {
                CodeTokenKind::Keyword
            } else if word
                .chars()
                .next()
                .map(|c| c.is_ascii_uppercase())
                .unwrap_or(false)
            {
                CodeTokenKind::TypeIdent
            } else {
                CodeTokenKind::Plain
            };
            out.push(CodeToken { kind, text: word });
            continue;
        }
        if chars[i].is_ascii_digit() {
            let start = i;
            while i < n && (chars[i].is_ascii_alphanumeric() || chars[i] == '.' || chars[i] == '_')
            {
                i += 1;
            }
            let num: String = chars[start..i].iter().collect();
            out.push(CodeToken {
                kind: CodeTokenKind::NumberLit,
                text: num,
            });
            continue;
        }
        let start = i;
        i += 1;
        while i < n
            && !chars[i].is_ascii_alphanumeric()
            && chars[i] != '_'
            && chars[i] != '"'
            && !(i + 1 < n && chars[i] == '/' && chars[i + 1] == '/')
        {
            i += 1;
        }
        let plain: String = chars[start..i].iter().collect();
        out.push(CodeToken {
            kind: CodeTokenKind::Plain,
            text: plain,
        });
    }
    out
}

#[component]
pub fn SyntaxCodeEditor(
    #[props(default = "shader_pass.rs".to_string())] filename: String,
    #[props(default = "Rust".to_string())] language: String,
    code: String,
    #[props(default)] on_change: Option<EventHandler<String>>,
    #[props(default)] class: String,
) -> Element {
    let mut edit_mode = use_signal(|| false);
    let mut active_line = use_signal(|| 0_usize);

    let raw_lines: Vec<&str> = code.lines().collect();
    let line_count = raw_lines.len().max(1);
    let stats_badge = format!("{language} · {line_count} lines · {} B", code.len());
    let mode_btn = if edit_mode() { "Highlight View" } else { "Edit Source" };

    rsx! {
        div {
            class: "cw-code-ide {class}",
            role: "region",
            "aria-label": "{filename}",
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
                    span { class: "cw-mono cw-text-xs cw-text-fg", style: "font-weight:700;", "{filename}" }
                }
                div {
                    class: "cw-row",
                    style: "gap:8px;",
                    span { class: "cw-mono cw-text-xs cw-text-muted", "{stats_badge}" }
                    if on_change.is_some() {
                        Button {
                            size: ControlSize::Sm,
                            variant: ButtonVariant::Subtle,
                            onclick: move |_| edit_mode.set(!edit_mode()),
                            "{mode_btn}"
                        }
                    }
                }
            }
            if edit_mode() {
                textarea {
                    class: "cw-mono",
                    style: "width:100%;min-height:176px;padding:12px 14px;background:transparent;color:var(--cw-fg-primary);border:none;outline:none;font-size:12px;line-height:1.55;resize:vertical;",
                    value: "{code}",
                    oninput: move |e| {
                        if let Some(cb) = &on_change {
                            cb.call(e.value());
                        }
                    },
                }
            } else {
                div {
                    class: "cw-code-body",
                    div {
                        class: "cw-code-lines cw-mono",
                        for (idx, ln) in raw_lines.iter().enumerate() {
                            {
                                let is_act = active_line() == idx;
                                let act_attr = if is_act { "true" } else { "false" };
                                let num_lbl = format!("{}", idx + 1);
                                let tokens = tokenize_code_line(ln);
                                rsx! {
                                    div {
                                        key: "ln-{idx}",
                                        class: "cw-code-line-row",
                                        "data-active": "{act_attr}",
                                        onclick: move |_| active_line.set(idx),
                                        span { class: "cw-code-gutter", "{num_lbl}" }
                                        span {
                                            for (t_idx, tok) in tokens.into_iter().enumerate() {
                                                span {
                                                    key: "tk-{t_idx}",
                                                    class: "{tok.kind.css_class()}",
                                                    "{tok.text}"
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    div {
                        class: "cw-code-minimap",
                        "aria-label": "Code minimap overview",
                        for (idx, ln) in raw_lines.iter().enumerate() {
                            {
                                let indent = ln.chars().take_while(|c| c.is_whitespace()).count().min(12);
                                let width_pct = ((ln.trim().len() as f64 / 52.0) * 100.0).clamp(14.0, 96.0);
                                let left_px = (indent as f64 * 1.5).min(18.0);
                                let bg = if active_line() == idx {
                                    "var(--cw-accent-primary)"
                                } else {
                                    "rgba(148, 163, 184, 0.42)"
                                };
                                let bar_style = format!("margin-left:{left_px:.0}px;width:{width_pct:.0}%;background:{bg};");
                                rsx! {
                                    button {
                                        key: "mm-{idx}",
                                        r#type: "button",
                                        class: "cw-code-mini-bar",
                                        style: "{bar_style}",
                                        onclick: move |_| active_line.set(idx),
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
