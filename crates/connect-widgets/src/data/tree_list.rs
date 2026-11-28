use dioxus::prelude::*;

use crate::feedback::{Avatar, BadgeSeverity, InfoBadge, PresenceStatus};
use crate::icons::{Icon, IconName};

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct TreeNode {
    pub id: String,
    pub label: String,
    pub icon: Option<IconName>,
    pub meta: Option<String>,
    pub badge: Option<String>,
    pub disabled: bool,
    pub children: Vec<TreeNode>,
}

impl TreeNode {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            meta: None,
            badge: None,
            disabled: false,
            children: Vec::new(),
        }
    }

    pub fn with_icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn with_meta(mut self, meta: impl Into<String>) -> Self {
        self.meta = Some(meta.into());
        self
    }

    pub fn with_badge(mut self, badge: impl Into<String>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn with_children(mut self, children: Vec<TreeNode>) -> Self {
        self.children = children;
        self
    }
}

pub fn collect_tree_folder_ids(nodes: &[TreeNode]) -> Vec<String> {
    let mut out = Vec::new();
    for node in nodes {
        if !node.children.is_empty() {
            out.push(node.id.clone());
            out.extend(collect_tree_folder_ids(&node.children));
        }
    }
    out
}

pub fn filter_tree_nodes(nodes: &[TreeNode], query: &str) -> Vec<TreeNode> {
    let q = query.trim().to_ascii_lowercase();
    if q.is_empty() {
        return nodes.to_vec();
    }
    let mut out = Vec::new();
    for node in nodes {
        let self_hit = node.label.to_ascii_lowercase().contains(&q)
            || node
                .meta
                .as_ref()
                .map(|m| m.to_ascii_lowercase().contains(&q))
                .unwrap_or(false);
        let filtered_children = filter_tree_nodes(&node.children, &q);
        if self_hit || !filtered_children.is_empty() {
            let mut copy = node.clone();
            if !filtered_children.is_empty() {
                copy.children = filtered_children;
            }
            out.push(copy);
        }
    }
    out
}

fn render_tree_branch(
    node: &TreeNode,
    mut expanded_ids: Signal<Vec<String>>,
    force_expand: bool,
    show_guides: bool,
    selected_id: &Option<String>,
    on_select: EventHandler<String>,
) -> Element {
    let id = node.id.clone();
    let toggle_id = node.id.clone();
    let label = node.label.clone();
    let icon = node.icon;
    let meta = node.meta.clone();
    let badge = node.badge.clone();
    let is_disabled = node.disabled;
    let has_children = !node.children.is_empty();
    let is_expanded = force_expand || expanded_ids.read().contains(&id);
    let is_selected = selected_id.as_deref() == Some(id.as_str());

    rsx! {
        div {
            key: "{id}",
            class: "cw-stack-xs",
            style: "gap:2px;",
            button {
                r#type: "button",
                role: "treeitem",
                disabled: is_disabled,
                aria_expanded: if has_children { "{is_expanded}" } else { "" },
                aria_selected: "{is_selected}",
                "data-selected": "{is_selected}",
                class: "cw-tree-row cw-text-sm",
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
                span {
                    class: "cw-row cw-truncate",
                    style: "gap:6px;min-width:0;",
                    if has_children {
                        span {
                            "data-open": "{is_expanded}",
                            class: "cw-tree-chevron",
                            Icon { name: IconName::ChevronRight, size: 13 }
                        }
                    } else {
                        span { style: "width:15px;display:inline-block;flex-shrink:0;" }
                    }
                    if let Some(ic) = icon {
                        Icon {
                            name: ic,
                            size: 15,
                            class: if has_children || is_selected {
                                "cw-text-accent cw-shrink-0".to_string()
                            } else {
                                "cw-text-muted cw-shrink-0".to_string()
                            },
                        }
                    }
                    span { class: "cw-truncate", "{label}" }
                }
                if meta.is_some() || badge.is_some() {
                    span {
                        class: "cw-row cw-shrink-0",
                        style: "gap:6px;",
                        if let Some(m) = meta {
                            span { class: "cw-mono cw-text-xs cw-text-subtle", "{m}" }
                        }
                        if let Some(b) = badge {
                            span { class: "cw-tree-badge cw-tabular", "{b}" }
                        }
                    }
                }
            }
            if has_children && is_expanded {
                div {
                    role: "group",
                    "data-guides": "{show_guides}",
                    class: "cw-tree-children",
                    for child in node.children.iter() {
                        {render_tree_branch(child, expanded_ids, force_expand, show_guides, selected_id, on_select)}
                    }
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
    #[props(default = false)] searchable: bool,
    #[props(default = false)] show_toolbar: bool,
    #[props(default = true)] show_guides: bool,
) -> Element {
    let mut expanded_ids = use_signal(|| default_expanded_ids);
    let mut query = use_signal(String::new);

    let q = query();
    let filtering = !q.trim().is_empty();
    let visible_nodes = if filtering {
        filter_tree_nodes(&nodes, &q)
    } else {
        nodes.clone()
    };
    let all_folders = collect_tree_folder_ids(&nodes);

    rsx! {
        div {
            role: "tree",
            class: "cw-card cw-tree-card",
            if searchable || show_toolbar {
                div {
                    class: "cw-explorer-toolbar",
                    if searchable {
                        div {
                            class: "cw-explorer-search",
                            Icon { name: IconName::Search, size: 13, class: "cw-text-muted cw-shrink-0".to_string() }
                            input {
                                r#type: "text",
                                placeholder: "Filter tree...",
                                aria_label: "Filter tree nodes",
                                value: "{q}",
                                oninput: move |evt| query.set(evt.value()),
                            }
                            if filtering {
                                button {
                                    r#type: "button",
                                    aria_label: "Clear tree filter",
                                    class: "cw-text-muted",
                                    style: "cursor:pointer;display:inline-flex;",
                                    onclick: move |_| query.set(String::new()),
                                    Icon { name: IconName::X, size: 12 }
                                }
                            }
                        }
                    } else {
                        span { class: "cw-flex-1" }
                    }
                    if show_toolbar && !all_folders.is_empty() {
                        button {
                            r#type: "button",
                            title: "Expand all",
                            aria_label: "Expand all folders",
                            class: "cw-icon-btn cw-icon-btn-sm cw-btn-subtle",
                            onclick: move |_| expanded_ids.set(all_folders.clone()),
                            Icon { name: IconName::ChevronDown, size: 14 }
                        }
                        button {
                            r#type: "button",
                            title: "Collapse all",
                            aria_label: "Collapse all folders",
                            class: "cw-icon-btn cw-icon-btn-sm cw-btn-subtle",
                            onclick: move |_| expanded_ids.write().clear(),
                            Icon { name: IconName::ChevronRight, size: 14 }
                        }
                    }
                }
            }

            if visible_nodes.is_empty() {
                div {
                    class: "cw-text-xs cw-text-muted",
                    style: "padding:14px 8px;text-align:center;",
                    "No matching items"
                }
            } else {
                div {
                    class: "cw-stack-xs",
                    style: "gap:2px;",
                    for node in visible_nodes.iter() {
                        {render_tree_branch(node, expanded_ids, filtering, show_guides, &selected_id, on_select_node)}
                    }
                }
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ListViewLayout {
    #[default]
    List,
    Compact,
    Grid,
}

impl ListViewLayout {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::List => "list",
            Self::Compact => "compact",
            Self::Grid => "grid",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::List => "List",
            Self::Compact => "Compact",
            Self::Grid => "Grid",
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ListItem {
    pub id: String,
    pub title: String,
    pub subtitle: Option<String>,
    pub meta: Option<String>,
    pub icon: Option<IconName>,
    pub badge: Option<(String, BadgeSeverity)>,
    pub avatar_name: Option<String>,
    pub status: Option<PresenceStatus>,
}

impl ListItem {
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            subtitle: None,
            meta: None,
            icon: None,
            badge: None,
            avatar_name: None,
            status: None,
        }
    }

    pub fn with_subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn with_meta(mut self, meta: impl Into<String>) -> Self {
        self.meta = Some(meta.into());
        self
    }

    pub fn with_icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn with_badge(mut self, label: impl Into<String>, severity: BadgeSeverity) -> Self {
        self.badge = Some((label.into(), severity));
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
    #[props(default)] layout: ListViewLayout,
    #[props(default = false)] searchable: bool,
    #[props(default = false)] show_layout_switcher: bool,
) -> Element {
    let mut prev_layout = use_signal(|| layout);
    let mut live_layout = use_signal(|| layout);
    let mut query = use_signal(String::new);

    if *prev_layout.peek() != layout {
        prev_layout.set(layout);
        live_layout.set(layout);
    }

    let cur_layout = live_layout();
    let is_compact = cur_layout == ListViewLayout::Compact;
    let is_grid = cur_layout == ListViewLayout::Grid;
    let q = query();
    let q_low = q.trim().to_ascii_lowercase();

    let visible: Vec<&ListItem> = items
        .iter()
        .filter(|it| {
            if q_low.is_empty() {
                return true;
            }
            it.title.to_ascii_lowercase().contains(&q_low)
                || it
                    .subtitle
                    .as_ref()
                    .map(|s| s.to_ascii_lowercase().contains(&q_low))
                    .unwrap_or(false)
                || it
                    .meta
                    .as_ref()
                    .map(|m| m.to_ascii_lowercase().contains(&q_low))
                    .unwrap_or(false)
        })
        .collect();

    rsx! {
        div {
            class: "cw-card cw-listview-card",
            if searchable || show_layout_switcher {
                div {
                    class: "cw-explorer-toolbar",
                    if searchable {
                        div {
                            class: "cw-explorer-search",
                            Icon { name: IconName::Search, size: 13, class: "cw-text-muted cw-shrink-0".to_string() }
                            input {
                                r#type: "text",
                                placeholder: "Filter items...",
                                aria_label: "Filter list items",
                                value: "{q}",
                                oninput: move |evt| query.set(evt.value()),
                            }
                            if !q_low.is_empty() {
                                button {
                                    r#type: "button",
                                    aria_label: "Clear list filter",
                                    class: "cw-text-muted",
                                    style: "cursor:pointer;display:inline-flex;",
                                    onclick: move |_| query.set(String::new()),
                                    Icon { name: IconName::X, size: 12 }
                                }
                            }
                        }
                    } else {
                        span { class: "cw-flex-1" }
                    }
                    if show_layout_switcher {
                        div {
                            class: "cw-row",
                            style: "gap:3px;",
                            for mode in [ListViewLayout::List, ListViewLayout::Compact, ListViewLayout::Grid] {
                                button {
                                    key: "{mode.as_str()}",
                                    r#type: "button",
                                    aria_pressed: "{cur_layout == mode}",
                                    class: if cur_layout == mode {
                                        "cw-btn-accent cw-text-xs"
                                    } else {
                                        "cw-btn-subtle cw-text-xs"
                                    },
                                    style: "height:26px;padding:0 8px;border-radius:7px;font-size:11px;font-weight:600;cursor:pointer;",
                                    onclick: move |_| live_layout.set(mode),
                                    "{mode.label()}"
                                }
                            }
                        }
                    }
                }
            }

            if visible.is_empty() {
                div {
                    class: "cw-text-xs cw-text-muted",
                    style: "padding:14px 8px;text-align:center;",
                    "No matching items"
                }
            } else {
                div {
                    role: "listbox",
                    "data-layout": "{cur_layout.as_str()}",
                    class: "cw-listview-body",
                    for item in visible {
                        {
                            let id = item.id.clone();
                            let active = selected_id.as_deref() == Some(id.as_str());
                            let title = item.title.clone();
                            let subtitle = item.subtitle.clone();
                            let meta = item.meta.clone();
                            let icon = item.icon;
                            let badge = item.badge.clone();
                            let av_name = item.avatar_name.clone();
                            let av_status = item.status;
                            rsx! {
                                button {
                                    key: "{id}",
                                    r#type: "button",
                                    role: "option",
                                    aria_selected: "{active}",
                                    "data-selected": "{active}",
                                    class: "cw-list-item",
                                    onclick: move |_| on_select.call(id.clone()),
                                    div {
                                        class: if is_grid { "cw-row-between cw-w-full" } else { "cw-row cw-flex-1" },
                                        style: "min-width:0;gap:10px;",
                                        if let Some(nm) = av_name {
                                            Avatar { name: nm, size_px: if is_compact { 24 } else { 34 }, status: av_status }
                                        } else if let Some(ic) = icon {
                                            span {
                                                class: "cw-list-icon-tile",
                                                Icon { name: ic, size: if is_compact { 13 } else { 16 } }
                                            }
                                        }
                                        if !is_grid {
                                            div {
                                                class: if is_compact { "cw-row cw-flex-1" } else { "cw-stack-xs cw-flex-1" },
                                                style: if is_compact { "gap:8px;min-width:0;" } else { "gap:2px;min-width:0;" },
                                                span {
                                                    class: "cw-text-sm cw-text-fg cw-truncate",
                                                    style: "font-weight:700;",
                                                    "{title}"
                                                }
                                                if let Some(sub) = subtitle.clone() {
                                                    span { class: "cw-text-xs cw-text-muted cw-truncate", "{sub}" }
                                                }
                                            }
                                        } else if let Some((b_lbl, b_sev)) = badge.clone() {
                                            InfoBadge { value: b_lbl, severity: b_sev }
                                        }
                                    }

                                    if is_grid {
                                        div {
                                            class: "cw-stack-xs cw-w-full",
                                            style: "gap:3px;min-width:0;",
                                            div {
                                                class: "cw-text-sm cw-text-fg cw-truncate",
                                                style: "font-weight:700;",
                                                "{title}"
                                            }
                                            div {
                                                class: "cw-row-between cw-w-full",
                                                if let Some(sub) = subtitle {
                                                    span { class: "cw-text-xs cw-text-muted cw-truncate", "{sub}" }
                                                } else {
                                                    span {}
                                                }
                                                if let Some(m) = meta {
                                                    span { class: "cw-mono cw-text-xs cw-text-subtle cw-shrink-0", "{m}" }
                                                }
                                            }
                                        }
                                    } else if meta.is_some() || badge.is_some() {
                                        div {
                                            class: "cw-row cw-shrink-0",
                                            style: "gap:6px;",
                                            if let Some((b_lbl, b_sev)) = badge {
                                                InfoBadge { value: b_lbl, severity: b_sev }
                                            }
                                            if let Some(m) = meta {
                                                span { class: "cw-mono cw-text-xs cw-text-subtle", "{m}" }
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
}
