use std::rc::Rc;

use dioxus::prelude::*;

use crate::icons::{Icon, IconName};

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
    let mut flip_up = use_signal(|| false);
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
    let flip_attr = if flip_up() { "top" } else { "bottom" };

    rsx! {
        div {
            class: if is_open { "cw-stack-xs cw-anchor-block cw-flyout-open" } else { "cw-stack-xs cw-anchor-block" },
            onmounted: move |evt| anchor_data.set(Some(evt.data())),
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
                style: if disabled {
                    "justify-content:space-between;opacity:0.45;cursor:not-allowed;"
                } else {
                    "justify-content:space-between;cursor:pointer;"
                },
                onclick: move |_| {
                    if !disabled {
                        let next = !open();
                        query.set(String::new());
                        open.set(next);
                        if next {
                            spawn(async move {
                                if let Some(el) = anchor_data() {
                                    if let Ok(rect) = el.get_client_rect().await {
                                        flip_up.set(rect.origin.y > 440.0);
                                    }
                                }
                            });
                        }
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

            if is_open {
                div {
                    class: "cw-backdrop-dismiss",
                    onclick: move |_| open.set(false),
                }
                div {
                    role: "listbox",
                    "data-flip": "{flip_attr}",
                    class: "cw-flyout cw-anim-flyout cw-dropdown-panel",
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
                                oninput: move |e| query.set(e.value()),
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
                        for opt in filtered.iter() {
                            {
                                let active = opt.value == value;
                                let opt_val = opt.value.clone();
                                let opt_lbl = opt.label.clone();
                                let opt_desc = opt.description.clone();
                                let opt_icon = opt.icon;
                                let opt_disabled = opt.disabled;
                                rsx! {
                                    button {
                                        key: "{opt_val}",
                                        r#type: "button",
                                        role: "option",
                                        aria_selected: "{active}",
                                        disabled: opt_disabled,
                                        "data-active": "{active}",
                                        class: "cw-menu-item",
                                        onclick: move |_| {
                                            if !opt_disabled {
                                                on_change.call(opt_val.clone());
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
