use dioxus::prelude::*;

use crate::feedback::{Avatar, PresenceStatus};
use crate::icons::{Icon, IconName};

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct TreeNode {
    pub id: String,
    pub label: String,
    pub icon: Option<IconName>,
    pub children: Vec<TreeNode>,
}

impl TreeNode {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            children: Vec::new(),
        }
    }

    pub fn with_icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn with_children(mut self, children: Vec<TreeNode>) -> Self {
        self.children = children;
        self
    }
}

fn render_tree_branch(
    node: &TreeNode,
    depth: u32,
    mut expanded_ids: Signal<Vec<String>>,
    selected_id: &Option<String>,
    on_select: EventHandler<String>,
) -> Element {
    let id = node.id.clone();
    let toggle_id = node.id.clone();
    let label = node.label.clone();
    let icon = node.icon;
    let has_children = !node.children.is_empty();
    let is_expanded = expanded_ids.read().contains(&id);
    let is_selected = selected_id.as_deref() == Some(id.as_str());
    let indent_px = 10 + depth * 16;
    let row_style = if is_selected {
        format!(
            "padding:7px 10px 7px {indent_px}px;border-radius:10px;cursor:pointer;width:100%;text-align:left;\
             background:rgba(var(--cw-accent-rgb),0.18);border:1px solid rgba(var(--cw-accent-border-rgb),0.42);font-weight:600;"
        )
    } else {
        format!(
            "padding:7px 10px 7px {indent_px}px;border-radius:10px;cursor:pointer;width:100%;text-align:left;border:1px solid transparent;"
        )
    };

    rsx! {
        div {
            key: "{id}",
            button {
                r#type: "button",
                class: "cw-row cw-text-sm cw-btn-subtle",
                style: "{row_style}",
                onclick: move |_| {
                    if has_children {
                        let mut list = expanded_ids.write();
                        if list.contains(&toggle_id) {
                            list.retain(|x| x != &toggle_id);
                        } else {
                            list.push(toggle_id.clone());
                        }
                    }
                    on_select.call(id.clone());
                },
                if has_children {
                    Icon {
                        name: if is_expanded { IconName::ChevronDown } else { IconName::ChevronRight },
                        size: 14,
                        class: "cw-text-muted".to_string(),
                    }
                } else {
                    span { style: "width:14px;display:inline-block;" }
                }
                if let Some(ic) = icon {
                    Icon { name: ic, size: 14, class: "cw-text-accent".to_string() }
                }
                span { class: "cw-truncate", "{label}" }
            }
            if has_children && is_expanded {
                for child in node.children.iter() {
                    {render_tree_branch(child, depth + 1, expanded_ids, selected_id, on_select)}
                }
            }
        }
    }
}

#[component]
pub fn TreeView(
    nodes: Vec<TreeNode>,
    #[props(default)] default_expanded_ids: Vec<String>,
    #[props(default)] selected_id: Option<String>,
    on_select_node: EventHandler<String>,
) -> Element {
    let expanded_ids = use_signal(|| default_expanded_ids);

    rsx! {
        div {
            role: "tree",
            class: "cw-card cw-stack-xs cw-w-full",
            style: "border-radius:18px;padding:10px;",
            for node in nodes.iter() {
                {render_tree_branch(node, 0, expanded_ids, &selected_id, on_select_node)}
            }
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ListItem {
    pub id: String,
    pub title: String,
    pub subtitle: Option<String>,
    pub avatar_name: Option<String>,
    pub status: Option<PresenceStatus>,
}

impl ListItem {
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            subtitle: None,
            avatar_name: None,
            status: None,
        }
    }

    pub fn with_subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn with_avatar(mut self, name: impl Into<String>, status: PresenceStatus) -> Self {
        self.avatar_name = Some(name.into());
        self.status = Some(status);
        self
    }
}

#[component]
pub fn ListView(
    items: Vec<ListItem>,
    #[props(default)] selected_id: Option<String>,
    on_select: EventHandler<String>,
) -> Element {
    rsx! {
        div {
            role: "listbox",
            class: "cw-card cw-stack-xs cw-w-full",
            style: "border-radius:18px;padding:8px;",
            for item in items.iter() {
                {
                    let id = item.id.clone();
                    let active = selected_id.as_deref() == Some(id.as_str());
                    let title = item.title.clone();
                    let subtitle = item.subtitle.clone();
                    let av_name = item.avatar_name.clone();
                    let av_status = item.status;
                    let item_style = if active {
                        "padding:9px 12px;border-radius:12px;width:100%;text-align:left;cursor:pointer;\
                         background:rgba(var(--cw-accent-rgb),0.18);border:1px solid rgba(var(--cw-accent-border-rgb),0.45);"
                    } else {
                        "padding:9px 12px;border-radius:12px;width:100%;text-align:left;cursor:pointer;border:1px solid transparent;"
                    };
                    rsx! {
                        button {
                            key: "{id}",
                            r#type: "button",
                            role: "option",
                            aria_selected: "{active}",
                            class: "cw-row cw-btn-subtle",
                            style: "{item_style}",
                            onclick: move |_| on_select.call(id.clone()),
                            if let Some(nm) = av_name {
                                Avatar { name: nm, size_px: 34, status: av_status }
                            }
                            div {
                                class: "cw-stack-xs cw-flex-1",
                                div { class: "cw-text-sm cw-text-fg", style: "font-weight:700;", "{title}" }
                                if let Some(sub) = subtitle {
                                    div { class: "cw-text-xs cw-text-muted", "{sub}" }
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
pub fn TagChip(
    label: String,
    #[props(default = false)] selected: bool,
    #[props(default)] on_remove: Option<EventHandler<MouseEvent>>,
) -> Element {
    let chip_cls = if selected {
        "cw-btn-accent cw-row cw-text-xs"
    } else {
        "cw-card cw-row cw-text-xs cw-text-fg"
    };

    rsx! {
        span {
            class: "{chip_cls}",
            style: "display:inline-flex;padding:4px 11px;border-radius:999px;font-weight:600;gap:6px;",
            span { "{label}" }
            if let Some(rm) = &on_remove {
                {
                    let rm_handler = *rm;
                    rsx! {
                        button {
                            r#type: "button",
                            aria_label: "Remove {label}",
                            class: "cw-text-muted",
                            style: "display:flex;cursor:pointer;padding:1px;",
                            onclick: move |evt| rm_handler.call(evt),
                            Icon { name: IconName::X, size: 12 }
                        }
                    }
                }
            }
        }
    }
}
