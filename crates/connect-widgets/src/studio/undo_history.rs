use dioxus::prelude::*;

use crate::inputs::{Button, ButtonVariant, ControlSize};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HistoryEntry {
    pub id: String,
    pub label: String,
    pub timestamp_label: String,
    pub delta_summary: String,
}

impl HistoryEntry {
    pub fn new(
        id: impl Into<String>,
        label: impl Into<String>,
        timestamp_label: impl Into<String>,
        delta_summary: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            timestamp_label: timestamp_label.into(),
            delta_summary: delta_summary.into(),
        }
    }
}

/// Steps an undo/redo cursor safely within `0..len`.
pub fn step_history_cursor(len: usize, cursor: usize, undo: bool) -> usize {
    if len == 0 {
        return 0;
    }
    let clamped = cursor.min(len - 1);
    if undo {
        clamped.saturating_sub(1)
    } else {
        (clamped + 1).min(len - 1)
    }
}

/// Truncates undone future snapshots beyond `cursor` and appends `new_entry`.
pub fn push_history_branch(
    entries: &[HistoryEntry],
    cursor: usize,
    new_entry: HistoryEntry,
) -> (Vec<HistoryEntry>, usize) {
    if entries.is_empty() {
        return (vec![new_entry], 0);
    }
    let keep = (cursor + 1).min(entries.len());
    let mut next: Vec<HistoryEntry> = entries[..keep].to_vec();
    next.push(new_entry);
    let next_cursor = next.len() - 1;
    (next, next_cursor)
}

#[component]
pub fn UndoHistoryPanel(
    #[props(default = "Undo / Time-Travel Stack".to_string())] title: String,
    entries: Vec<HistoryEntry>,
    #[props(default = 0)] cursor: usize,
    on_jump: EventHandler<usize>,
    #[props(default)] class: String,
) -> Element {
    let total = entries.len();
    let safe_cur = if total == 0 { 0 } else { cursor.min(total - 1) };
    let depth_lbl = if total == 0 {
        "0 / 0".to_string()
    } else {
        format!("State {} / {total}", safe_cur + 1)
    };

    rsx! {
        div {
            class: "cw-undo-card {class}",
            role: "region",
            "aria-label": "{title}",
            div {
                class: "cw-row-between cw-row-wrap",
                span { class: "cw-text-sm cw-text-fg", style: "font-weight:700;", "{title}" }
                div {
                    class: "cw-row",
                    style: "gap:6px;",
                    span { class: "cw-mono cw-text-xs cw-text-muted", "{depth_lbl}" }
                    Button {
                        size: ControlSize::Sm,
                        variant: ButtonVariant::Subtle,
                        disabled: safe_cur == 0,
                        onclick: move |_| on_jump.call(step_history_cursor(total, safe_cur, true)),
                        "↶ Undo"
                    }
                    Button {
                        size: ControlSize::Sm,
                        variant: ButtonVariant::Subtle,
                        disabled: total == 0 || safe_cur + 1 >= total,
                        onclick: move |_| on_jump.call(step_history_cursor(total, safe_cur, false)),
                        "↷ Redo"
                    }
                }
            }
            for (idx, entry) in entries.iter().enumerate() {
                {
                    let state_attr = if idx == safe_cur {
                        "current"
                    } else if idx > safe_cur {
                        "future"
                    } else {
                        "past"
                    };
                    let meta_txt = format!("{} · {}", entry.delta_summary, entry.timestamp_label);
                    rsx! {
                        button {
                            key: "{entry.id}",
                            r#type: "button",
                            class: "cw-undo-row",
                            "data-state": "{state_attr}",
                            onclick: move |_| on_jump.call(idx),
                            span { class: "cw-text-xs cw-text-fg", style: "font-weight:600;", "{entry.label}" }
                            span { class: "cw-mono cw-text-xs cw-text-muted", "{meta_txt}" }
                        }
                    }
                }
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MacroActionItem {
    pub id: String,
    pub label: String,
    pub steps_count: usize,
    pub shortcut: Option<String>,
}

impl MacroActionItem {
    pub fn new(id: impl Into<String>, label: impl Into<String>, steps_count: usize) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            steps_count: steps_count.max(1),
            shortcut: None,
        }
    }

    pub fn with_shortcut(mut self, sc: impl Into<String>) -> Self {
        self.shortcut = Some(sc.into());
        self
    }
}

#[component]
pub fn MacroActionStrip(
    #[props(default = "Studio Batch Macros".to_string())] title: String,
    macros: Vec<MacroActionItem>,
    on_trigger: EventHandler<String>,
    #[props(default)] class: String,
) -> Element {
    let count_lbl = format!("{} macros", macros.len());

    rsx! {
        div {
            class: "cw-macro-strip {class}",
            role: "region",
            "aria-label": "{title}",
            div {
                class: "cw-row-between",
                span { class: "cw-text-sm cw-text-fg", style: "font-weight:700;", "{title}" }
                span { class: "cw-mono cw-text-xs cw-text-muted", "{count_lbl}" }
            }
            div {
                class: "cw-row-wrap",
                style: "gap:8px;",
                for item in macros {
                    {
                        let mid = item.id.clone();
                        let step_tag = match &item.shortcut {
                            Some(sc) => format!("{} steps · {sc}", item.steps_count),
                            None => format!("{} steps", item.steps_count),
                        };
                        rsx! {
                            button {
                                key: "{item.id}",
                                r#type: "button",
                                class: "cw-macro-btn",
                                onclick: move |_| on_trigger.call(mid.clone()),
                                span { "⚡ {item.label}" }
                                span { class: "cw-mono cw-text-xs cw-text-muted", "({step_tag})" }
                            }
                        }
                    }
                }
            }
        }
    }
}
