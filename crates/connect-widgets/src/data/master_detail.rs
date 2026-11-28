use dioxus::prelude::*;

use crate::feedback::{BadgeSeverity, InfoBadge};
use crate::icons::{Icon, IconName};

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct MasterItem {
    pub id: String,
    pub title: String,
    pub subtitle: Option<String>,
    pub badge: Option<String>,
    pub severity: BadgeSeverity,
    pub icon: Option<IconName>,
}

impl MasterItem {
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            subtitle: None,
            badge: None,
            severity: BadgeSeverity::Neutral,
            icon: None,
        }
    }

    pub fn with_subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn with_badge(mut self, badge: impl Into<String>, severity: BadgeSeverity) -> Self {
        self.badge = Some(badge.into());
        self.severity = severity;
        self
    }

    pub fn with_icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }
}

#[component]
pub fn MasterDetailView(
    items: Vec<MasterItem>,
    selected_id: Option<String>,
    on_select: EventHandler<String>,
    #[props(default = "Search items...".to_string())] search_placeholder: String,
    children: Element,
) -> Element {
    let mut query = use_signal(String::new);
    let q = query().trim().to_ascii_lowercase();

    let visible: Vec<MasterItem> = items
        .into_iter()
        .filter(|it| {
            q.is_empty()
                || it.title.to_ascii_lowercase().contains(&q)
                || it
                    .subtitle
                    .as_deref()
                    .is_some_and(|s| s.to_ascii_lowercase().contains(&q))
        })
        .collect();

    let vis_ids: Vec<String> = visible.iter().map(|i| i.id.clone()).collect();
    let cur_sel = selected_id.clone();

    rsx! {
        div {
            class: "cw-master-detail",
            tabindex: "0",
            onkeydown: move |evt| {
                if vis_ids.is_empty() {
                    return;
                }
                let cur_pos = cur_sel
                    .as_deref()
                    .and_then(|s| vis_ids.iter().position(|x| x == s))
                    .unwrap_or(0);
                match evt.key() {
                    Key::ArrowDown => {
                        evt.prevent_default();
                        let next_i = (cur_pos + 1).min(vis_ids.len() - 1);
                        on_select.call(vis_ids[next_i].clone());
                    }
                    Key::ArrowUp => {
                        evt.prevent_default();
                        let prev_i = cur_pos.saturating_sub(1);
                        on_select.call(vis_ids[prev_i].clone());
                    }
                    _ => {}
                }
            },

            div {
                class: "cw-master-rail",
                div {
                    style: "padding:10px;border-bottom:1px solid var(--cw-border);",
                    div {
                        class: "cw-input-wrap cw-input-surface",
                        style: "height:32px;padding:0 10px;",
                        Icon { name: IconName::Search, size: 14, class: "cw-text-muted".to_string() }
                        input {
                            r#type: "text",
                            placeholder: "{search_placeholder}",
                            aria_label: "{search_placeholder}",
                            value: "{query()}",
                            class: "cw-input-bare cw-text-xs",
                            oninput: move |evt| query.set(evt.value()),
                        }
                    }
                }

                div {
                    role: "listbox",
                    aria_label: "Master items",
                    class: "cw-master-list",
                    if visible.is_empty() {
                        div {
                            class: "cw-text-xs cw-text-muted",
                            style: "padding:18px;text-align:center;",
                            "No matching records."
                        }
                    } else {
                        for item in visible {
                            {
                                let active = selected_id.as_deref() == Some(item.id.as_str());
                                let (iid, key_id) = (item.id.clone(), item.id.clone());
                                rsx! {
                                    button {
                                        key: "{key_id}",
                                        r#type: "button",
                                        role: "option",
                                        aria_selected: "{active}",
                                        "data-active": "{active}",
                                        class: "cw-master-item",
                                        onclick: move |_| on_select.call(iid.clone()),
                                        div {
                                            class: "cw-row cw-truncate",
                                            style: "gap:8px;min-width:0;",
                                            if let Some(ic) = item.icon {
                                                Icon { name: ic, size: 15, class: "cw-text-accent".to_string() }
                                            }
                                            div {
                                                style: "display:flex;flex-direction:column;align-items:flex-start;min-width:0;",
                                                span { class: "cw-text-xs cw-text-fg cw-truncate", style: "font-weight:700;", "{item.title}" }
                                                if let Some(sub) = item.subtitle {
                                                    span { class: "cw-text-xs cw-text-muted cw-truncate", "{sub}" }
                                                }
                                            }
                                        }
                                        if let Some(b) = item.badge {
                                            InfoBadge { value: b, severity: item.severity }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            div {
                class: "cw-detail-pane",
                {children}
            }
        }
    }
}
