use dioxus::prelude::*;

use super::suggest_number::CodeBlock;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum MdSpan {
    Plain(String),
    Bold(String),
    Italic(String),
    Code(String),
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum MdBlock {
    Heading { level: u8, spans: Vec<MdSpan> },
    Paragraph(Vec<MdSpan>),
    BulletList(Vec<Vec<MdSpan>>),
    OrderedList(Vec<Vec<MdSpan>>),
    Callout { label: Option<String>, spans: Vec<MdSpan> },
    CodeFence { lang: String, code: String },
    Rule,
}

pub fn parse_inline_spans(input: &str) -> Vec<MdSpan> {
    let mut out = Vec::new();
    let mut rest = input;
    while !rest.is_empty() {
        if let Some(body) = rest.strip_prefix('`') {
            if let Some(end) = body.find('`') {
                out.push(MdSpan::Code(body[..end].to_string()));
                rest = &body[end + 1..];
                continue;
            }
        }
        if let Some(body) = rest.strip_prefix("**") {
            if let Some(end) = body.find("**") {
                out.push(MdSpan::Bold(body[..end].to_string()));
                rest = &body[end + 2..];
                continue;
            }
        }
        if let Some(body) = rest.strip_prefix('*') {
            if let Some(end) = body.find('*') {
                out.push(MdSpan::Italic(body[..end].to_string()));
                rest = &body[end + 1..];
                continue;
            }
        }
        let next_special = [rest.find('`'), rest.find('*')]
            .into_iter()
            .flatten()
            .min();
        match next_special {
            Some(0) => {
                let mut chars = rest.chars();
                if let Some(ch) = chars.next() {
                    out.push(MdSpan::Plain(ch.to_string()));
                    rest = chars.as_str();
                }
            }
            Some(pos) => {
                out.push(MdSpan::Plain(rest[..pos].to_string()));
                rest = &rest[pos..];
            }
            None => {
                out.push(MdSpan::Plain(rest.to_string()));
                break;
            }
        }
    }
    out
}

/// Parses a clean subset of GitHub-Flavored Markdown into renderable `MdBlock` nodes.
pub fn parse_markdown_blocks(markdown: &str) -> Vec<MdBlock> {
    let mut blocks = Vec::new();
    let lines: Vec<&str> = markdown.lines().collect();
    let mut i = 0;

    while i < lines.len() {
        let trimmed = lines[i].trim();
        if trimmed.is_empty() {
            i += 1;
            continue;
        }
        if let Some(lang) = trimmed.strip_prefix("```") {
            let fence_lang = lang.trim().to_string();
            i += 1;
            let mut buf = Vec::new();
            while i < lines.len() && !lines[i].trim_start().starts_with("```") {
                buf.push(lines[i]);
                i += 1;
            }
            if i < lines.len() {
                i += 1;
            }
            blocks.push(MdBlock::CodeFence {
                lang: if fence_lang.is_empty() {
                    "text".to_string()
                } else {
                    fence_lang
                },
                code: buf.join("\n"),
            });
            continue;
        }
        if trimmed == "---" || trimmed == "***" {
            blocks.push(MdBlock::Rule);
            i += 1;
            continue;
        }
        if let Some(h3) = trimmed.strip_prefix("### ") {
            blocks.push(MdBlock::Heading {
                level: 3,
                spans: parse_inline_spans(h3),
            });
            i += 1;
            continue;
        }
        if let Some(h2) = trimmed.strip_prefix("## ") {
            blocks.push(MdBlock::Heading {
                level: 2,
                spans: parse_inline_spans(h2),
            });
            i += 1;
            continue;
        }
        if let Some(h1) = trimmed.strip_prefix("# ") {
            blocks.push(MdBlock::Heading {
                level: 1,
                spans: parse_inline_spans(h1),
            });
            i += 1;
            continue;
        }
        if let Some(q) = trimmed.strip_prefix('>') {
            let qt = q.trim();
            let (label, body) = if let Some(after) = qt.strip_prefix("[!") {
                if let Some(close) = after.find(']') {
                    (
                        Some(after[..close].to_ascii_uppercase()),
                        after[close + 1..].trim(),
                    )
                } else {
                    (None, qt)
                }
            } else {
                (None, qt)
            };
            blocks.push(MdBlock::Callout {
                label,
                spans: parse_inline_spans(body),
            });
            i += 1;
            continue;
        }
        if trimmed.starts_with("- ") || trimmed.starts_with("* ") {
            let mut items = Vec::new();
            while i < lines.len() {
                let lt = lines[i].trim();
                if let Some(item) = lt.strip_prefix("- ").or_else(|| lt.strip_prefix("* ")) {
                    items.push(parse_inline_spans(item));
                    i += 1;
                } else {
                    break;
                }
            }
            blocks.push(MdBlock::BulletList(items));
            continue;
        }
        if trimmed
            .split_once(". ")
            .is_some_and(|(num, _)| !num.is_empty() && num.chars().all(|c| c.is_ascii_digit()))
        {
            let mut items = Vec::new();
            while i < lines.len() {
                let lt = lines[i].trim();
                if let Some((num, item)) = lt.split_once(". ") {
                    if !num.is_empty() && num.chars().all(|c| c.is_ascii_digit()) {
                        items.push(parse_inline_spans(item));
                        i += 1;
                        continue;
                    }
                }
                break;
            }
            blocks.push(MdBlock::OrderedList(items));
            continue;
        }

        blocks.push(MdBlock::Paragraph(parse_inline_spans(trimmed)));
        i += 1;
    }

    blocks
}

fn render_spans(spans: &[MdSpan]) -> Element {
    rsx! {
        for (idx, sp) in spans.iter().enumerate() {
            match sp {
                MdSpan::Plain(t) => rsx! { span { key: "{idx}", "{t}" } },
                MdSpan::Bold(t) => rsx! { strong { key: "{idx}", class: "cw-text-fg", "{t}" } },
                MdSpan::Italic(t) => rsx! { em { key: "{idx}", "{t}" } },
                MdSpan::Code(t) => rsx! { code { key: "{idx}", class: "cw-md-inline-code", "{t}" } },
            }
        }
    }
}

#[component]
pub fn MarkdownPreview(markdown: String) -> Element {
    let blocks = parse_markdown_blocks(&markdown);

    rsx! {
        article {
            aria_label: "Markdown preview",
            class: "cw-md-card",
            for (idx, blk) in blocks.iter().enumerate() {
                match blk {
                    MdBlock::Heading { level: 1, spans } => rsx! { h1 { key: "{idx}", class: "cw-md-h1", {render_spans(spans)} } },
                    MdBlock::Heading { level: 2, spans } => rsx! { h2 { key: "{idx}", class: "cw-md-h2", {render_spans(spans)} } },
                    MdBlock::Heading { spans, .. } => rsx! { h3 { key: "{idx}", class: "cw-md-h3", {render_spans(spans)} } },
                    MdBlock::Paragraph(spans) => rsx! { p { key: "{idx}", class: "cw-md-p", {render_spans(spans)} } },
                    MdBlock::BulletList(items) => rsx! {
                        ul {
                            key: "{idx}",
                            class: "cw-md-list",
                            for (li, sp) in items.iter().enumerate() {
                                li { key: "{li}", {render_spans(sp)} }
                            }
                        }
                    },
                    MdBlock::OrderedList(items) => rsx! {
                        ol {
                            key: "{idx}",
                            class: "cw-md-list",
                            for (li, sp) in items.iter().enumerate() {
                                li { key: "{li}", {render_spans(sp)} }
                            }
                        }
                    },
                    MdBlock::Callout { label, spans } => rsx! {
                        blockquote {
                            key: "{idx}",
                            class: "cw-md-callout",
                            style: "margin:0;",
                            if let Some(lbl) = label {
                                span { class: "cw-label-caps cw-text-accent", "{lbl}" }
                            }
                            div { class: "cw-text-xs cw-text-fg", {render_spans(spans)} }
                        }
                    },
                    MdBlock::CodeFence { lang, code } => rsx! {
                        div {
                            key: "{idx}",
                            CodeBlock { language: lang.clone(), code: code.clone() }
                        }
                    },
                    MdBlock::Rule => rsx! {
                        hr {
                            key: "{idx}",
                            style: "border:none;border-top:1px solid var(--cw-border);margin:4px 0;",
                        }
                    },
                }
            }
        }
    }
}
