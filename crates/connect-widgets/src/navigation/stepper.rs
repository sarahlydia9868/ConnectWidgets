use dioxus::prelude::*;

use crate::icons::{Icon, IconName};

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct StepItem {
    pub id: String,
    pub title: String,
    pub description: Option<String>,
    pub icon: Option<IconName>,
}

impl StepItem {
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            description: None,
            icon: None,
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
pub fn Stepper(
    steps: Vec<StepItem>,
    current_step: usize,
    #[props(default)] on_step_click: Option<EventHandler<usize>>,
    #[props(default = false)] vertical: bool,
) -> Element {
    let last_idx = steps.len().saturating_sub(1);
    let interactive = on_step_click.is_some();

    if vertical {
        return rsx! {
            ol {
                aria_label: "Progress steps",
                class: "cw-stack-xs cw-w-full",
                style: "list-style:none;margin:0;padding:0;",
                for (idx, step) in steps.iter().enumerate() {
                    {
                        let completed = idx < current_step;
                        let active = idx == current_step;
                        let is_last = idx == last_idx;
                        let step_id = step.id.clone();
                        let title = step.title.clone();
                        let desc = step.description.clone();
                        let icon = step.icon;
                        let circle_cls = if completed {
                            "cw-btn-accent cw-tabular cw-text-xs"
                        } else {
                            "cw-input-surface cw-tabular cw-text-xs"
                        };
                        let circle_style = if active {
                            "width:30px;height:30px;border-radius:999px;display:flex;align-items:center;justify-content:center;\
                             font-weight:800;flex-shrink:0;border:2px solid var(--cw-accent-primary);\
                             background:rgba(var(--cw-accent-rgb),0.18);box-shadow:0 0 0 4px rgba(var(--cw-accent-rgb),0.2);\
                             transition:all 0.24s cubic-bezier(0.22,1,0.36,1);"
                        } else {
                            "width:30px;height:30px;border-radius:999px;display:flex;align-items:center;justify-content:center;\
                             font-weight:800;flex-shrink:0;transition:all 0.24s cubic-bezier(0.22,1,0.36,1);"
                        };
                        let fill_h = if completed { "100%" } else { "0%" };
                        rsx! {
                            li {
                                key: "{step_id}",
                                aria_current: if active { "step" } else { "" },
                                style: "display:flex;align-items:stretch;gap:12px;",
                                div {
                                    style: "display:flex;flex-direction:column;align-items:center;",
                                    button {
                                        r#type: "button",
                                        disabled: !interactive,
                                        class: "{circle_cls}",
                                        style: if interactive {
                                            format!("{circle_style}cursor:pointer;")
                                        } else {
                                            format!("{circle_style}cursor:default;opacity:1;")
                                        },
                                        onclick: move |_| {
                                            if let Some(cb) = &on_step_click {
                                                cb.call(idx);
                                            }
                                        },
                                        if completed {
                                            span {
                                                class: "cw-anim-pop",
                                                style: "display:inline-flex;",
                                                Icon { name: IconName::Check, size: 14 }
                                            }
                                        } else if let Some(ic) = icon {
                                            Icon { name: ic, size: 14, class: if active { "cw-text-accent".to_string() } else { "cw-text-muted".to_string() } }
                                        } else {
                                            "{idx + 1}"
                                        }
                                    }
                                    if !is_last {
                                        span {
                                            style: "width:2px;flex:1 1 0%;min-height:20px;margin:4px 0;border-radius:999px;\
                                                    background:var(--cw-border);overflow:hidden;display:block;",
                                            span {
                                                style: "display:block;width:100%;height:{fill_h};border-radius:999px;\
                                                        background:var(--cw-accent-primary);\
                                                        transition:height 0.34s cubic-bezier(0.22,1,0.36,1);",
                                            }
                                        }
                                    }
                                }
                                div {
                                    style: if is_last { "padding:4px 0 2px;" } else { "padding:4px 0 18px;" },
                                    div {
                                        class: if active || completed { "cw-text-sm cw-text-fg" } else { "cw-text-sm cw-text-muted" },
                                        style: "font-weight:700;",
                                        "{title}"
                                    }
                                    if let Some(d) = desc {
                                        div { class: "cw-text-xs cw-text-subtle", style: "margin-top:2px;", "{d}" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        };
    }

    rsx! {
        ol {
            aria_label: "Progress steps",
            class: "cw-w-full",
            style: "list-style:none;margin:0;padding:0;display:flex;align-items:flex-start;gap:8px;width:100%;",
            for (idx, step) in steps.iter().enumerate() {
                {
                    let completed = idx < current_step;
                    let active = idx == current_step;
                    let is_last = idx == last_idx;
                    let step_id = step.id.clone();
                    let title = step.title.clone();
                    let desc = step.description.clone();
                    let icon = step.icon;
                    let circle_cls = if completed {
                        "cw-btn-accent cw-tabular cw-text-xs"
                    } else {
                        "cw-input-surface cw-tabular cw-text-xs"
                    };
                    let circle_style = if active {
                        "width:30px;height:30px;border-radius:999px;display:flex;align-items:center;justify-content:center;\
                         font-weight:800;flex-shrink:0;border:2px solid var(--cw-accent-primary);\
                         background:rgba(var(--cw-accent-rgb),0.18);box-shadow:0 0 0 4px rgba(var(--cw-accent-rgb),0.2);\
                         transition:all 0.24s cubic-bezier(0.22,1,0.36,1);"
                    } else {
                        "width:30px;height:30px;border-radius:999px;display:flex;align-items:center;justify-content:center;\
                         font-weight:800;flex-shrink:0;transition:all 0.24s cubic-bezier(0.22,1,0.36,1);"
                    };
                    let fill_w = if completed { "100%" } else { "0%" };
                    rsx! {
                        li {
                            key: "{step_id}",
                            aria_current: if active { "step" } else { "" },
                            style: if is_last {
                                "display:flex;flex-direction:column;gap:6px;flex:0 0 auto;"
                            } else {
                                "display:flex;flex-direction:column;gap:6px;flex:1 1 0%;min-width:0;"
                            },
                            div {
                                style: "display:flex;align-items:center;gap:8px;width:100%;",
                                button {
                                    r#type: "button",
                                    disabled: !interactive,
                                    class: "{circle_cls}",
                                    style: if interactive {
                                        format!("{circle_style}cursor:pointer;")
                                    } else {
                                        format!("{circle_style}cursor:default;opacity:1;")
                                    },
                                    onclick: move |_| {
                                        if let Some(cb) = &on_step_click {
                                            cb.call(idx);
                                        }
                                    },
                                    if completed {
                                        span {
                                            class: "cw-anim-pop",
                                            style: "display:inline-flex;",
                                            Icon { name: IconName::Check, size: 14 }
                                        }
                                    } else if let Some(ic) = icon {
                                        Icon { name: ic, size: 14, class: if active { "cw-text-accent".to_string() } else { "cw-text-muted".to_string() } }
                                    } else {
                                        "{idx + 1}"
                                    }
                                }
                                if !is_last {
                                    span {
                                        style: "height:2px;flex:1 1 0%;border-radius:999px;background:var(--cw-border);\
                                                overflow:hidden;display:block;",
                                        span {
                                            style: "display:block;height:100%;width:{fill_w};border-radius:999px;\
                                                    background:var(--cw-accent-primary);\
                                                    transition:width 0.34s cubic-bezier(0.22,1,0.36,1);",
                                        }
                                    }
                                }
                            }
                            div {
                                style: "padding-right:8px;",
                                div {
                                    class: if active || completed { "cw-text-xs cw-text-fg cw-truncate" } else { "cw-text-xs cw-text-muted cw-truncate" },
                                    style: "font-weight:700;",
                                    "{title}"
                                }
                                if let Some(d) = desc {
                                    div { class: "cw-text-xs cw-text-subtle cw-truncate", "{d}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
