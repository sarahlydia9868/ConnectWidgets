use std::rc::Rc;

use dioxus::prelude::*;

use crate::icons::{Icon, IconName};
use crate::overlays::AnchoredFlyout;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct SelectOption {
    pub value: String,
    pub label: String,
    pub description: Option<String>,
    pub icon: Option<IconName>,
    pub disabled: bool,
}

impl SelectOption {
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            description: None,
            icon: None,
            disabled: false,
        }
    }

    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn with_icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }
}

#[component]
pub fn ComboBox(
    #[props(default)] label: Option<String>,
    #[props(default = "Select an option...".to_string())] placeholder: String,
    options: Vec<SelectOption>,
    #[props(default)] value: String,
    on_change: EventHandler<String>,
    #[props(default = false)] searchable: bool,
    #[props(default = "Filter options...".to_string())] search_placeholder: String,
    #[props(default = false)] disabled: bool,
) -> Element {
    let mut open = use_signal(|| false);
    let mut query = use_signal(String::new);
    let mut highlight_idx: Signal<Option<usize>> = use_signal(|| None);
    let mut anchor_data: Signal<Option<Rc<MountedData>>> = use_signal(|| None);

    let selected = options.iter().find(|o| o.value == value).cloned();
    let q = query().trim().to_ascii_lowercase();
    let filtered: Vec<SelectOption> = options
        .iter()
        .filter(|opt| {
            if q.is_empty() {
                return true;
            }
            opt.label.to_ascii_lowercase().contains(&q)
                || opt
                    .description
                    .as_ref()
                    .is_some_and(|d| d.to_ascii_lowercase().contains(&q))
        })
        .cloned()
        .collect();

    let is_open = open();
    let active_hi = if filtered.is_empty() {
        None
    } else {
        highlight_idx().map(|idx| idx.min(filtered.len() - 1))
    };
    let selected_idx = filtered.iter().position(|o| o.value == value);
    let key_items = filtered.clone();
    let btn_style = if disabled {
        "justify-content:space-between;opacity:0.45;cursor:not-allowed;"
    } else {
        "justify-content:space-between;cursor:pointer;"
    };

    rsx! {
        div {
            class: if is_open { "cw-stack-xs cw-anchor-block cw-flyout-open" } else { "cw-stack-xs cw-anchor-block" },
            onkeydown: move |evt| {
                if !is_open {
                    if matches!(evt.key(), Key::ArrowDown | Key::ArrowUp) && !disabled {
                        evt.prevent_default();
                        query.set(String::new());
                        highlight_idx.set(selected_idx.or(Some(0)));
                        open.set(true);
                    }
                    return;
                }
                match evt.key() {
                    Key::Escape => {
                        evt.prevent_default();
                        highlight_idx.set(None);
                        open.set(false);
                    }
                    Key::ArrowDown => {
                        if !key_items.is_empty() {
                            evt.prevent_default();
                            let next = match active_hi.or(selected_idx) {
                                Some(cur) => (cur + 1) % key_items.len(),
                                None => 0,
                            };
                            highlight_idx.set(Some(next));
                        }
                    }
                    Key::ArrowUp => {
                        if !key_items.is_empty() {
                            evt.prevent_default();
                            let prev = match active_hi.or(selected_idx) {
                                Some(0) | None => key_items.len() - 1,
                                Some(cur) => cur - 1,
                            };
                            highlight_idx.set(Some(prev));
                        }
                    }
                    Key::Enter => {
                        if let Some(hi) = active_hi {
                            if let Some(opt) = key_items.get(hi) {
                                if !opt.disabled {
                                    evt.prevent_default();
                                    on_change.call(opt.value.clone());
                                    highlight_idx.set(None);
                                    open.set(false);
                                }
                            }
                        }
                    }
                    _ => {}
                }
            },
            if let Some(lbl) = &label {
                label { class: "cw-field-label", "{lbl}" }
            }

            button {
                r#type: "button",
                disabled: disabled,
                aria_haspopup: "listbox",
                aria_expanded: "{is_open}",
                "data-open": "{is_open}",
                class: "cw-input-surface cw-input-wrap",
                style: "{btn_style}",
                onmounted: move |evt| anchor_data.set(Some(evt.data())),
                onclick: move |_| {
                    if !disabled {
                        query.set(String::new());
                        highlight_idx.set(None);
                        open.set(!is_open);
                    }
                },
                span {
                    class: if selected.is_some() {
                        "cw-row cw-truncate cw-text-fg"
                    } else {
                        "cw-row cw-truncate cw-text-subtle"
                    },
                    style: "font-weight: 500;",
                    if let Some(sel) = &selected {
                        if let Some(ic) = sel.icon {
                            Icon { name: ic, size: 15 }
                        }
                        span { class: "cw-truncate", "{sel.label}" }
                    } else {
                        span { class: "cw-truncate", "{placeholder}" }
                    }
                }
                Icon {
                    name: if is_open { IconName::ChevronUp } else { IconName::ChevronDown },
                    size: 15,
                    class: "cw-text-muted".to_string(),
                }
            }

            AnchoredFlyout {
                open: is_open,
                anchor: anchor_data,
                match_width: true,
                min_width: 170.0,
                role: "listbox".to_string(),
                on_close: move |_| {
                    highlight_idx.set(None);
                    open.set(false);
                },
                if searchable {
                    div {
                        class: "cw-input-surface cw-row",
                        style: "padding: 6px 10px; border-radius: 10px; margin-bottom: 4px;",
                        Icon { name: IconName::Search, size: 14, class: "cw-text-subtle".to_string() }
                        input {
                            r#type: "text",
                            value: "{query}",
                            placeholder: "{search_placeholder}",
                            class: "cw-input-bare cw-text-xs",
                            oninput: move |e| {
                                query.set(e.value());
                                highlight_idx.set(Some(0));
                            },
                        }
                    }
                }

                if filtered.is_empty() {
                    div {
                        class: "cw-text-xs cw-text-subtle",
                        style: "padding: 10px 12px; text-align: center;",
                        "No matching options"
                    }
                } else {
                    for (idx, opt) in filtered.iter().enumerate() {
                        {
                            let active = opt.value == value;
                            let highlighted = active_hi == Some(idx);
                            let (opt_val, key_val) = (opt.value.clone(), opt.value.clone());
                            let opt_lbl = opt.label.clone();
                            let opt_desc = opt.description.clone();
                            let opt_icon = opt.icon;
                            let opt_disabled = opt.disabled;
                            rsx! {
                                button {
                                    key: "{key_val}",
                                    r#type: "button",
                                    role: "option",
                                    aria_selected: "{active}",
                                    disabled: opt_disabled,
                                    "data-active": "{active}",
                                    "data-highlighted": "{highlighted}",
                                    class: "cw-menu-item",
                                    onmouseenter: move |_| {
                                        if !opt_disabled {
                                            highlight_idx.set(Some(idx));
                                        }
                                    },
                                    onmouseleave: move |_| {
                                        if highlight_idx() == Some(idx) {
                                            highlight_idx.set(None);
                                        }
                                    },
                                    onclick: move |_| {
                                        if !opt_disabled {
                                            on_change.call(opt_val.clone());
                                            highlight_idx.set(None);
                                            open.set(false);
                                        }
                                    },
                                    span {
                                        class: "cw-row cw-flex-1",
                                        if let Some(ic) = opt_icon {
                                            Icon { name: ic, size: 15 }
                                        }
                                        span {
                                            class: "cw-stack-xs cw-flex-1",
                                            span { class: "cw-truncate", "{opt_lbl}" }
                                            if let Some(desc) = opt_desc {
                                                span { class: "cw-text-xs cw-text-muted cw-truncate", "{desc}" }
                                            }
                                        }
                                    }
                                    if active {
                                        Icon { name: IconName::Check, size: 15, class: "cw-text-accent".to_string() }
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
pub fn Select(
    #[props(default)] label: Option<String>,
    #[props(default = "Select an option...".to_string())] placeholder: String,
    options: Vec<SelectOption>,
    #[props(default)] value: String,
    on_change: EventHandler<String>,
    #[props(default = false)] disabled: bool,
) -> Element {
    rsx! {
        ComboBox {
            label: label,
            placeholder: placeholder,
            options: options,
            value: value,
            on_change: on_change,
            disabled: disabled,
        }
    }
}
