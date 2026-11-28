use dioxus::prelude::*;

use crate::icons::{Icon, IconName};
use crate::inputs::{Button, ButtonVariant, ControlSize};

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum JsonValue {
    Null,
    Bool(bool),
    Number(String),
    Str(String),
    Array(Vec<JsonValue>),
    Object(Vec<(String, JsonValue)>),
}

struct JsonParser<'a> {
    src: &'a [u8],
    pos: usize,
}

impl<'a> JsonParser<'a> {
    fn skip_ws(&mut self) {
        while self.pos < self.src.len() && self.src[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }

    fn parse_val(&mut self) -> Option<JsonValue> {
        self.skip_ws();
        let ch = *self.src.get(self.pos)?;
        match ch {
            b'"' => self.parse_str().map(JsonValue::Str),
            b'{' => self.parse_obj(),
            b'[' => self.parse_arr(),
            b't' if self.src[self.pos..].starts_with(b"true") => {
                self.pos += 4;
                Some(JsonValue::Bool(true))
            }
            b'f' if self.src[self.pos..].starts_with(b"false") => {
                self.pos += 5;
                Some(JsonValue::Bool(false))
            }
            b'n' if self.src[self.pos..].starts_with(b"null") => {
                self.pos += 4;
                Some(JsonValue::Null)
            }
            b'-' | b'0'..=b'9' => self.parse_num(),
            _ => None,
        }
    }

    fn parse_str(&mut self) -> Option<String> {
        if *self.src.get(self.pos)? != b'"' {
            return None;
        }
        self.pos += 1;
        let mut out = Vec::new();
        while self.pos < self.src.len() {
            let b = self.src[self.pos];
            self.pos += 1;
            if b == b'"' {
                return String::from_utf8(out).ok();
            }
            if b == b'\\' && self.pos < self.src.len() {
                let esc = self.src[self.pos];
                self.pos += 1;
                out.push(match esc {
                    b'n' => b'\n',
                    b't' => b'\t',
                    other => other,
                });
            } else {
                out.push(b);
            }
        }
        None
    }

    fn parse_num(&mut self) -> Option<JsonValue> {
        let start = self.pos;
        while self.pos < self.src.len()
            && matches!(
                self.src[self.pos],
                b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E'
            )
        {
            self.pos += 1;
        }
        let s = std::str::from_utf8(&self.src[start..self.pos]).ok()?;
        Some(JsonValue::Number(s.to_string()))
    }

    fn parse_arr(&mut self) -> Option<JsonValue> {
        self.pos += 1;
        let mut items = Vec::new();
        loop {
            self.skip_ws();
            if self.src.get(self.pos) == Some(&b']') {
                self.pos += 1;
                return Some(JsonValue::Array(items));
            }
            items.push(self.parse_val()?);
            self.skip_ws();
            match self.src.get(self.pos) {
                Some(b',') => self.pos += 1,
                Some(b']') => {
                    self.pos += 1;
                    return Some(JsonValue::Array(items));
                }
                _ => return None,
            }
        }
    }

    fn parse_obj(&mut self) -> Option<JsonValue> {
        self.pos += 1;
        let mut entries = Vec::new();
        loop {
            self.skip_ws();
            if self.src.get(self.pos) == Some(&b'}') {
                self.pos += 1;
                return Some(JsonValue::Object(entries));
            }
            let key = self.parse_str()?;
            self.skip_ws();
            if self.src.get(self.pos) != Some(&b':') {
                return None;
            }
            self.pos += 1;
            let val = self.parse_val()?;
            entries.push((key, val));
            self.skip_ws();
            match self.src.get(self.pos) {
                Some(b',') => self.pos += 1,
                Some(b'}') => {
                    self.pos += 1;
                    return Some(JsonValue::Object(entries));
                }
                _ => return None,
            }
        }
    }
}

/// Zero-dependency recursive JSON parser returning a structured `JsonValue` tree.
pub fn parse_json_str(raw: &str) -> Result<JsonValue, &'static str> {
    let mut parser = JsonParser {
        src: raw.as_bytes(),
        pos: 0,
    };
    let val = parser.parse_val().ok_or("Invalid JSON syntax")?;
    parser.skip_ws();
    if parser.pos == parser.src.len() {
        Ok(val)
    } else {
        Err("Trailing characters after JSON root")
    }
}

fn collect_branch_paths(val: &JsonValue, path: &str, out: &mut Vec<String>) {
    match val {
        JsonValue::Array(items) => {
            out.push(path.to_string());
            for (i, child) in items.iter().enumerate() {
                collect_branch_paths(child, &format!("{path}[{i}]"), out);
            }
        }
        JsonValue::Object(entries) => {
            out.push(path.to_string());
            for (k, child) in entries {
                collect_branch_paths(child, &format!("{path}.{k}"), out);
            }
        }
        _ => {}
    }
}

#[component]
fn JsonNodeRow(
    key_label: Option<String>,
    val: JsonValue,
    path: String,
    depth: usize,
    expanded: Signal<Vec<String>>,
) -> Element {
    let pad_left = depth * 16;
    let is_open = expanded.read().iter().any(|p| p == &path);
    let mut exp_sig = expanded;

    match val {
        JsonValue::Object(entries) => {
            let count = entries.len();
            let toggle_p = path.clone();
            rsx! {
                div {
                    class: "cw-json-branch",
                    button {
                        r#type: "button",
                        class: "cw-json-toggle",
                        style: "padding-left:{pad_left}px;",
                        onclick: move |_| {
                            let mut list = exp_sig.write();
                            if let Some(pos) = list.iter().position(|x| x == &toggle_p) {
                                list.remove(pos);
                            } else {
                                list.push(toggle_p.clone());
                            }
                        },
                        Icon {
                            name: if is_open { IconName::ChevronDown } else { IconName::ChevronRight },
                            size: 12,
                        }
                        if let Some(k) = key_label {
                            span { class: "cw-json-key", "\"{k}\": " }
                        }
                        span { class: "cw-text-muted", "{{ {count} keys }}" }
                    }
                    if is_open {
                        for (k, child) in entries {
                            JsonNodeRow {
                                key: "{path}.{k}",
                                key_label: Some(k.clone()),
                                val: child,
                                path: format!("{path}.{k}"),
                                depth: depth + 1,
                                expanded,
                            }
                        }
                    }
                }
            }
        }
        JsonValue::Array(items) => {
            let count = items.len();
            let toggle_p = path.clone();
            rsx! {
                div {
                    class: "cw-json-branch",
                    button {
                        r#type: "button",
                        class: "cw-json-toggle",
                        style: "padding-left:{pad_left}px;",
                        onclick: move |_| {
                            let mut list = exp_sig.write();
                            if let Some(pos) = list.iter().position(|x| x == &toggle_p) {
                                list.remove(pos);
                            } else {
                                list.push(toggle_p.clone());
                            }
                        },
                        Icon {
                            name: if is_open { IconName::ChevronDown } else { IconName::ChevronRight },
                            size: 12,
                        }
                        if let Some(k) = key_label {
                            span { class: "cw-json-key", "\"{k}\": " }
                        }
                        span { class: "cw-text-muted", "[ {count} items ]" }
                    }
                    if is_open {
                        for (i, child) in items.into_iter().enumerate() {
                            JsonNodeRow {
                                key: "{path}[{i}]",
                                key_label: Some(format!("{i}")),
                                val: child,
                                path: format!("{path}[{i}]"),
                                depth: depth + 1,
                                expanded,
                            }
                        }
                    }
                }
            }
        }
        scalar => {
            let (cls, txt) = match scalar {
                JsonValue::Null => ("cw-text-muted", "null".to_string()),
                JsonValue::Bool(b) => ("cw-json-bool", b.to_string()),
                JsonValue::Number(n) => ("cw-json-num", n),
                JsonValue::Str(s) => ("cw-json-str", format!("\"{s}\"")),
                _ => ("", String::new()),
            };
            rsx! {
                div {
                    class: "cw-json-leaf",
                    style: "padding-left:{pad_left + 16}px;",
                    if let Some(k) = key_label {
                        span { class: "cw-json-key", "\"{k}\": " }
                    }
                    span { class: "{cls}", "{txt}" }
                }
            }
        }
    }
}

#[component]
pub fn JsonTreeInspector(
    #[props(default = "JSON State Tree".to_string())] title: String,
    json_source: String,
) -> Element {
    let parsed = parse_json_str(&json_source);
    let mut expanded = use_signal(|| {
        let mut init = vec!["$".to_string()];
        if let Ok(ref v) = parse_json_str(&json_source) {
            collect_branch_paths(v, "$", &mut init);
        }
        init
    });

    rsx! {
        div {
            role: "tree",
            aria_label: "{title}",
            class: "cw-json-card",
            div {
                class: "cw-row-between",
                span { class: "cw-text-sm cw-text-fg", style: "font-weight:700;", "{title}" }
                if let Ok(ref root_v) = parsed {
                    {
                        let all_clone = root_v.clone();
                        rsx! {
                            div {
                                class: "cw-row",
                                style: "gap:6px;",
                                Button {
                                    size: ControlSize::Sm,
                                    variant: ButtonVariant::Standard,
                                    onclick: move |_| {
                                        let mut all = Vec::new();
                                        collect_branch_paths(&all_clone, "$", &mut all);
                                        expanded.set(all);
                                    },
                                    "Expand All"
                                }
                                Button {
                                    size: ControlSize::Sm,
                                    variant: ButtonVariant::Subtle,
                                    onclick: move |_| expanded.set(vec!["$".to_string()]),
                                    "Collapse"
                                }
                            }
                        }
                    }
                }
            }

            div {
                class: "cw-json-body cw-mono",
                match parsed {
                    Ok(root_val) => rsx! {
                        JsonNodeRow {
                            key_label: None,
                            val: root_val,
                            path: "$".to_string(),
                            depth: 0,
                            expanded,
                        }
                    },
                    Err(err_msg) => rsx! {
                        div {
                            class: "cw-text-xs",
                            style: "color:var(--cw-status-error);padding:8px;",
                            "{err_msg}"
                        }
                    },
                }
            }
        }
    }
}
