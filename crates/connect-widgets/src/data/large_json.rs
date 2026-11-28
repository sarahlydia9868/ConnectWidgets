use dioxus::prelude::*;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum JsonPreviewKind {
    Object,
    Array,
    String,
    Number,
    Bool,
    Null,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct JsonOutlineEntry {
    pub line_no: usize,
    pub depth: u8,
    pub key: Option<String>,
    pub preview: String,
    pub kind: JsonPreviewKind,
}

/// Single-pass O(N) structural scanner that works on arbitrary mid-file 64 KB
/// slices of 100 MB+ JSON files without requiring the outer root brace in memory.
pub fn scan_json_window_outline(chunk: &str, max_entries: usize) -> Vec<JsonOutlineEntry> {
    let mut out = Vec::new();
    let cap = max_entries.clamp(16, 600);
    let mut depth: i32 = 0;

    for (idx, raw_line) in chunk.lines().enumerate() {
        let trimmed = raw_line.trim();
        if trimmed.is_empty() {
            continue;
        }

        let leading_closes = trimmed
            .chars()
            .take_while(|c| *c == '}' || *c == ']')
            .count() as i32;
        depth = (depth - leading_closes).max(0);

        if out.len() < cap {
            if let Some(rest) = trimmed.strip_prefix('"') {
                if let Some((k, after_key)) = parse_key_and_colon(rest) {
                    let (kind, preview) = classify_value_preview(after_key);
                    out.push(JsonOutlineEntry {
                        line_no: idx + 1,
                        depth: depth.min(10) as u8,
                        key: Some(k),
                        preview,
                        kind,
                    });
                }
            } else if trimmed.starts_with('{') && trimmed.len() > 1 {
                out.push(JsonOutlineEntry {
                    line_no: idx + 1,
                    depth: depth.min(10) as u8,
                    key: None,
                    preview: truncate_preview(trimmed, 72),
                    kind: JsonPreviewKind::Object,
                });
            }
        }

        let mut in_str = false;
        let mut prev_bs = false;
        let mut delta: i32 = 0;
        for ch in trimmed.chars().skip(leading_closes as usize) {
            if in_str {
                if ch == '"' && !prev_bs {
                    in_str = false;
                }
                prev_bs = ch == '\\' && !prev_bs;
            } else {
                match ch {
                    '"' => in_str = true,
                    '{' | '[' => delta += 1,
                    '}' | ']' => delta -= 1,
                    _ => {}
                }
            }
        }
        depth = (depth + delta).max(0);
    }

    out
}

fn parse_key_and_colon(after_quote: &str) -> Option<(String, &str)> {
    let mut prev_bs = false;
    for (byte_i, ch) in after_quote.char_indices() {
        if ch == '"' && !prev_bs {
            let key = after_quote[..byte_i].to_string();
            let tail = after_quote[byte_i + 1..].trim_start();
            let val = tail.strip_prefix(':')?.trim_start();
            return Some((key, val));
        }
        prev_bs = ch == '\\' && !prev_bs;
    }
    None
}

fn truncate_preview(s: &str, max_chars: usize) -> String {
    let clean = s.trim_end_matches(',');
    let mut chars = clean.chars();
    let head: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        format!("{head}…")
    } else {
        head
    }
}

fn classify_value_preview(val: &str) -> (JsonPreviewKind, String) {
    let v = val.trim_end_matches(',').trim();
    if v.starts_with('{') {
        let p = if v == "{" {
            "{ … }".to_string()
        } else {
            truncate_preview(v, 64)
        };
        (JsonPreviewKind::Object, p)
    } else if v.starts_with('[') {
        let p = if v == "[" {
            "[ … ]".to_string()
        } else {
            truncate_preview(v, 64)
        };
        (JsonPreviewKind::Array, p)
    } else if v.starts_with('"') {
        (JsonPreviewKind::String, truncate_preview(v, 68))
    } else if v.starts_with("true") || v.starts_with("false") {
        (JsonPreviewKind::Bool, v.to_string())
    } else if v.starts_with("null") {
        (JsonPreviewKind::Null, "null".to_string())
    } else {
        (JsonPreviewKind::Number, truncate_preview(v, 36))
    }
}

#[component]
pub fn LargeJsonOutlineView(
    chunk: String,
    #[props(default)] filter_query: String,
) -> Element {
    let entries = scan_json_window_outline(&chunk, 360);
    let q = filter_query.trim().to_ascii_lowercase();
    let visible: Vec<&JsonOutlineEntry> = entries
        .iter()
        .filter(|e| {
            q.is_empty()
                || e.key
                    .as_ref()
                    .map(|k| k.to_ascii_lowercase().contains(&q))
                    .unwrap_or(false)
                || e.preview.to_ascii_lowercase().contains(&q)
        })
        .collect();

    if visible.is_empty() {
        return rsx! {
            div {
                class: "cw-text-xs cw-text-muted",
                style: "padding:16px;text-align:center;",
                "No JSON fields matched in current window — scrub offset or switch to Raw"
            }
        };
    }

    rsx! {
        div {
            class: "cw-stack-xs cw-mono cw-text-xs",
            style: "padding:8px 12px;gap:2px;",
            for (idx, ent) in visible.iter().enumerate() {
                {
                    let pad = (ent.depth as u32) * 14;
                    let val_cls = match ent.kind {
                        JsonPreviewKind::String => "cw-json-str",
                        JsonPreviewKind::Number => "cw-json-num",
                        JsonPreviewKind::Bool => "cw-json-bool",
                        JsonPreviewKind::Null => "cw-text-muted",
                        JsonPreviewKind::Object | JsonPreviewKind::Array => "cw-text-subtle",
                    };
                    rsx! {
                        div {
                            key: "jo-{idx}-{ent.line_no}",
                            class: "cw-data-line",
                            style: "padding-left:{pad + 8}px;",
                            span { class: "cw-data-lineno cw-tabular", "{ent.line_no}" }
                            if let Some(ref k) = ent.key {
                                span { class: "cw-json-key", "\"{k}\":" }
                            }
                            span { class: "{val_cls} cw-truncate", "{ent.preview}" }
                        }
                    }
                }
            }
        }
    }
}
