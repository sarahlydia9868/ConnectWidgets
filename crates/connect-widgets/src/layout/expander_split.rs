use dioxus::prelude::*;

use crate::icons::{Icon, IconName};

#[component]
pub fn Expander(
    title: String,
    #[props(default)] subtitle: Option<String>,
    #[props(default)] icon: Option<IconName>,
    #[props(default = false)] default_expanded: bool,
    #[props(default)] class: String,
    #[props(default)] style: String,
    children: Element,
) -> Element {
    let mut expanded = use_signal(|| default_expanded);
    let mut ever_opened = use_signal(|| default_expanded);
    let is_open = expanded();
    let render_body = is_open || ever_opened();

    rsx! {
        div {
            class: "cw-card cw-w-full {class}",
            style: "border-radius:16px;overflow:hidden;{style}",
            button {
                r#type: "button",
                "data-cw-expander-btn": "",
                aria_expanded: "{is_open}",
                class: "cw-row-between cw-w-full",
                style: "padding:12px 16px;cursor:pointer;text-align:left;",
                onclick: move |_| {
                    if !is_open {
                        ever_opened.set(true);
                    }
                    expanded.set(!is_open);
                },
                div {
                    class: "cw-row",
                    if let Some(ic) = icon {
                        span {
                            style: "width:30px;height:30px;border-radius:10px;background:var(--cw-bg-subtle);\
                                    display:flex;align-items:center;justify-content:center;",
                            Icon { name: ic, size: 15, class: "cw-text-accent".to_string() }
                        }
                    }
                    div {
                        div {
                            class: "cw-text-sm cw-text-fg",
                            style: "font-weight:700;",
                            "{title}"
                        }
                        if let Some(sub) = subtitle {
                            div { class: "cw-text-xs cw-text-muted", "{sub}" }
                        }
                    }
                }
                Icon {
                    name: if is_open { IconName::ChevronUp } else { IconName::ChevronDown },
                    size: 15,
                    class: "cw-text-muted".to_string(),
                }
            }
            div {
                "data-expanded": "{is_open}",
                class: "cw-expander-grid",
                div {
                    class: "cw-expander-inner",
                    if render_body {
                        div {
                            class: "cw-text-sm cw-text-muted",
                            style: "padding:14px 16px;border-top:1px solid var(--cw-border);background:var(--cw-bg-subtle);",
                            {children}
                        }
                    }
                }
            }
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct AccordionItem {
    pub id: String,
    pub title: String,
    pub subtitle: Option<String>,
    pub icon: Option<IconName>,
    pub content: String,
}

impl AccordionItem {
    pub fn new(
        id: impl Into<String>,
        title: impl Into<String>,
        content: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            subtitle: None,
            icon: None,
            content: content.into(),
        }
    }

    pub fn with_subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn with_icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }
}

#[component]
pub fn Accordion(
    items: Vec<AccordionItem>,
    #[props(default)] default_open_id: Option<String>,
) -> Element {
    let mut open_id = use_signal(|| default_open_id);

    rsx! {
        div {
            class: "cw-stack-sm cw-w-full",
            for item in items.iter() {
                {
                    let (id, key_id) = (item.id.clone(), item.id.clone());
                    let is_open = open_id().as_deref() == Some(id.as_str());
                    let title = item.title.clone();
                    let subtitle = item.subtitle.clone();
                    let icon = item.icon;
                    let content = item.content.clone();
                    rsx! {
                        div {
                            key: "{key_id}",
                            class: "cw-card cw-w-full",
                            style: "border-radius:16px;overflow:hidden;",
                            button {
                                r#type: "button",
                                "data-cw-expander-btn": "",
                                aria_expanded: "{is_open}",
                                class: "cw-row-between cw-w-full",
                                style: "padding:12px 16px;cursor:pointer;text-align:left;",
                                onclick: move |_| {
                                    if is_open {
                                        open_id.set(None);
                                    } else {
                                        open_id.set(Some(id.clone()));
                                    }
                                },
                                div {
                                    class: "cw-row",
                                    if let Some(ic) = icon {
                                        Icon { name: ic, size: 15, class: "cw-text-accent".to_string() }
                                    }
                                    div {
                                        div { class: "cw-text-sm cw-text-fg", style: "font-weight:700;", "{title}" }
                                        if let Some(sub) = subtitle {
                                            div { class: "cw-text-xs cw-text-muted", "{sub}" }
                                        }
                                    }
                                }
                                Icon {
                                    name: if is_open { IconName::ChevronUp } else { IconName::ChevronDown },
                                    size: 15,
                                    class: "cw-text-muted".to_string(),
                                }
                            }
                            div {
                                "data-expanded": "{is_open}",
                                class: "cw-expander-grid",
                                div {
                                    class: "cw-expander-inner",
                                    div {
                                        class: "cw-text-sm cw-text-muted",
                                        style: "padding:14px 16px;border-top:1px solid var(--cw-border);background:var(--cw-bg-subtle);",
                                        "{content}"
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
pub fn SplitView(
    pane_open: bool,
    #[props(default = 220)] pane_width_px: u32,
    pane: Element,
    children: Element,
) -> Element {
    let pane_style = if pane_open {
        format!(
            "width:{pane_width_px}px;padding:14px;border-right:1px solid var(--cw-border);\
             background:var(--cw-bg-subtle);transition:all 0.22s cubic-bezier(0.22,1,0.36,1);overflow:hidden;flex-shrink:0;"
        )
    } else {
        "width:0px;padding:0px;border-right:0;opacity:0;transition:all 0.22s cubic-bezier(0.22,1,0.36,1);overflow:hidden;flex-shrink:0;".to_string()
    };

    rsx! {
        div {
            class: "cw-card cw-w-full",
            style: "border-radius:18px;display:flex;min-height:180px;overflow:hidden;",
            div {
                style: "{pane_style}",
                {pane}
            }
            div {
                class: "cw-flex-1",
                style: "padding:16px 18px;",
                {children}
            }
        }
    }
}
