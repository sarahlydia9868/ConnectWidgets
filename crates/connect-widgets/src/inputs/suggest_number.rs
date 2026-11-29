use std::rc::Rc;

use dioxus::prelude::*;

use crate::icons::{Icon, IconName};
use crate::overlays::AnchoredFlyout;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct SuggestionItem {
    pub id: String,
    pub label: String,
    pub subtitle: Option<String>,
}

impl SuggestionItem {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            subtitle: None,
        }
    }

    pub fn with_subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }
}

#[component]
pub fn AutoSuggestBox(
    #[props(default)] label: Option<String>,
    #[props(default = "Type to search...".to_string())] placeholder: String,
    value: String,
    on_change: EventHandler<String>,
    suggestions: Vec<SuggestionItem>,
    #[props(default)] on_select_suggestion: Option<EventHandler<SuggestionItem>>,
    #[props(default = false)] disabled: bool,
) -> Element {
    let mut open = use_signal(|| false);
    let mut highlight_idx: Signal<Option<usize>> = use_signal(|| None);
    let mut anchor_data: Signal<Option<Rc<MountedData>>> = use_signal(|| None);

    let q = value.trim().to_ascii_lowercase();
    let filtered: Vec<SuggestionItem> = if q.is_empty() {
        suggestions.iter().take(6).cloned().collect()
    } else {
        suggestions
            .iter()
            .filter(|s| {
                s.label.to_ascii_lowercase().contains(&q)
                    || s.subtitle
                        .as_ref()
                        .is_some_and(|sub| sub.to_ascii_lowercase().contains(&q))
            })
            .take(8)
            .cloned()
            .collect()
    };

    let is_open = open() && !filtered.is_empty();
    let active_hi = if filtered.is_empty() {
        None
    } else {
        highlight_idx().map(|idx| idx.min(filtered.len() - 1))
    };
    let aria = label.clone().unwrap_or_else(|| placeholder.clone());
    let key_items = filtered.clone();

    rsx! {
        div {
            class: if is_open { "cw-stack-xs cw-anchor-block cw-flyout-open" } else { "cw-stack-xs cw-anchor-block" },
            if let Some(lbl) = &label {
                label { class: "cw-field-label", "{lbl}" }
            }
            div {
                class: "cw-input-surface cw-input-wrap",
                "data-open": "{is_open}",
                onmounted: move |evt| anchor_data.set(Some(evt.data())),
                Icon { name: IconName::Search, size: 14, class: "cw-text-subtle".to_string() }
                input {
                    r#type: "text",
                    role: "combobox",
                    aria_expanded: "{is_open}",
                    aria_autocomplete: "list",
                    disabled: disabled,
                    placeholder: "{placeholder}",
                    value: "{value}",
                    aria_label: "{aria}",
                    class: "cw-input-bare",
                    onfocus: move |_| {
                        highlight_idx.set(None);
                        open.set(true);
                    },
                    oninput: move |evt| {
                        on_change.call(evt.value());
                        highlight_idx.set(Some(0));
                        open.set(true);
                    },
                    onkeydown: move |evt| {
                        match evt.key() {
                            Key::Escape => {
                                if open() {
                                    evt.prevent_default();
                                    highlight_idx.set(None);
                                    open.set(false);
                                }
                            }
                            Key::ArrowDown => {
                                evt.prevent_default();
                                if !open() {
                                    open.set(true);
                                    highlight_idx.set(Some(0));
                                } else if !key_items.is_empty() {
                                    let next = match active_hi {
                                        Some(cur) => (cur + 1) % key_items.len(),
                                        None => 0,
                                    };
                                    highlight_idx.set(Some(next));
                                }
                            }
                            Key::ArrowUp => {
                                evt.prevent_default();
                                if !open() {
                                    open.set(true);
                                    if !key_items.is_empty() {
                                        highlight_idx.set(Some(key_items.len() - 1));
                                    }
                                } else if !key_items.is_empty() {
                                    let prev = match active_hi {
                                        Some(0) | None => key_items.len() - 1,
                                        Some(cur) => cur - 1,
                                    };
                                    highlight_idx.set(Some(prev));
                                }
                            }
                            Key::Enter => {
                                if is_open {
                                    if let Some(chosen) = active_hi.or(Some(0)).and_then(|i| key_items.get(i)).cloned() {
                                        evt.prevent_default();
                                        on_change.call(chosen.label.clone());
                                        if let Some(handler) = &on_select_suggestion {
                                            handler.call(chosen);
                                        }
                                        highlight_idx.set(None);
                                        open.set(false);
                                    }
                                }
                            }
                            _ => {}
                        }
                    },
                }
                if !value.is_empty() && !disabled {
                    button {
                        r#type: "button",
                        aria_label: "Clear search",
                        class: "cw-text-subtle",
                        style: "cursor:pointer;display:flex;padding:2px;",
                        onclick: move |_| {
                            on_change.call(String::new());
                            highlight_idx.set(None);
                        },
                        Icon { name: IconName::X, size: 14 }
                    }
                }
            }

            AnchoredFlyout {
                open: is_open,
                anchor: anchor_data,
                match_width: true,
                min_width: 180.0,
                role: "listbox".to_string(),
                on_close: move |_| {
                    highlight_idx.set(None);
                    open.set(false);
                },
                for (idx, item) in filtered.iter().enumerate() {
                    {
                        let entry = item.clone();
                        let entry_id = entry.id.clone();
                        let entry_lbl = entry.label.clone();
                        let entry_sub = entry.subtitle.clone();
                        let highlighted = active_hi == Some(idx);
                        rsx! {
                            button {
                                key: "{entry_id}",
                                r#type: "button",
                                role: "option",
                                aria_selected: "{highlighted}",
                                "data-highlighted": "{highlighted}",
                                class: "cw-menu-item",
                                onmouseenter: move |_| highlight_idx.set(Some(idx)),
                                onmouseleave: move |_| {
                                    if highlight_idx() == Some(idx) {
                                        highlight_idx.set(None);
                                    }
                                },
                                onclick: move |_| {
                                    on_change.call(entry.label.clone());
                                    if let Some(handler) = &on_select_suggestion {
                                        handler.call(entry.clone());
                                    }
                                    highlight_idx.set(None);
                                    open.set(false);
                                },
                                div {
                                    class: "cw-stack-xs cw-flex-1",
                                    div {
                                        class: "cw-text-sm cw-text-fg cw-truncate",
                                        style: "font-weight: 600;",
                                        "{entry_lbl}"
                                    }
                                    if let Some(sub) = entry_sub {
                                        div { class: "cw-text-xs cw-text-muted cw-truncate", "{sub}" }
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

#[component]
pub fn NumberBox(
    #[props(default)] label: Option<String>,
    value: f64,
    on_change: EventHandler<f64>,
    #[props(default = f64::NEG_INFINITY)] min: f64,
    #[props(default = f64::INFINITY)] max: f64,
    #[props(default = 1.0)] step: f64,
    #[props(default = false)] disabled: bool,
) -> Element {
    let clamp = move |n: f64| n.clamp(min, max);
    let formatted = if (value.fract()).abs() < 1e-6 {
        format!("{}", value as i64)
    } else {
        format!("{value:.2}")
    };
    let aria = label.clone().unwrap_or_else(|| "Number input".to_string());

    rsx! {
        div {
            class: "cw-stack-xs cw-w-full",
            if let Some(lbl) = &label {
                label { class: "cw-field-label", "{lbl}" }
            }
            div {
                class: "cw-input-surface",
                style: "height:38px;border-radius:12px;display:inline-flex;align-items:center;overflow:hidden;width:100%;",
                input {
                    r#type: "text",
                    inputmode: "decimal",
                    disabled: disabled,
                    value: "{formatted}",
                    aria_label: "{aria}",
                    class: "cw-input-bare cw-mono",
                    style: "padding: 0 14px;",
                    oninput: move |evt| {
                        let raw = evt.value();
                        if let Ok(parsed) = raw.trim().parse::<f64>() {
                            on_change.call(clamp(parsed));
                        }
                    },
                }
                div {
                    style: "display:flex;align-items:center;height:100%;border-left:1px solid var(--cw-border);",
                    button {
                        r#type: "button",
                        aria_label: "Decrement",
                        disabled: disabled || value <= min,
                        class: "cw-btn-subtle",
                        style: "width:34px;height:100%;display:flex;align-items:center;justify-content:center;cursor:pointer;",
                        onclick: move |_| on_change.call(clamp(value - step)),
                        Icon { name: IconName::Minus, size: 14 }
                    }
                    button {
                        r#type: "button",
                        aria_label: "Increment",
                        disabled: disabled || value >= max,
                        class: "cw-btn-subtle",
                        style: "width:34px;height:100%;border-left:1px solid var(--cw-border);display:flex;align-items:center;justify-content:center;cursor:pointer;",
                        onclick: move |_| on_change.call(clamp(value + step)),
                        Icon { name: IconName::Plus, size: 14 }
                    }
                }
            }
        }
    }
}
