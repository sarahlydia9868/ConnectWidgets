use dioxus::prelude::*;

use crate::icons::{Icon, IconName};
use crate::overlays::{clamp_context_menu_coords, FlyoutMenuItem};
use crate::theme::use_connect_theme;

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

pub(crate) fn render_item_context_menu(
    mut ctx_state: Signal<Option<(String, f64, f64)>>,
    items: &[FlyoutMenuItem],
    on_action: Option<EventHandler<(String, String)>>,
) -> Element {
    let Some((target_id, lx, ly)) = ctx_state() else {
        return rsx! {};
    };
    if items.is_empty() {
        return rsx! {};
    }

    rsx! {
        div {
            class: "cw-backdrop-dismiss",
            style: "z-index:9100;",
            onclick: move |_| ctx_state.set(None),
            oncontextmenu: move |evt| {
                evt.prevent_default();
                ctx_state.set(None);
            },
        }
        div {
            role: "menu",
            class: "cw-flyout cw-anim-flyout",
            style: "position:fixed;left:{lx:.1}px;top:{ly:.1}px;min-width:196px;z-index:9200;\
                    border-radius:14px;padding:6px;display:flex;flex-direction:column;gap:2px;",
            for item in items.iter() {
                {
                    let (act_id, key_id) = (item.id.clone(), item.id.clone());
                    let t_id = target_id.clone();
                    let lbl = item.label.clone();
                    let ic = item.icon;
                    let sc = item.shortcut.clone();
                    let danger = item.danger;
                    let div_before = item.divider_before;
                    let disabled = item.disabled;
                    rsx! {
                        div {
                            key: "{key_id}",
                            if div_before {
                                div { style: "height:1px;background:var(--cw-border);margin:4px 0;" }
                            }
                            button {
                                r#type: "button",
                                role: "menuitem",
                                disabled,
                                "data-danger": "{danger}",
                                class: "cw-menu-item",
                                onclick: move |evt| {
                                    evt.stop_propagation();
                                    if !disabled {
                                        ctx_state.set(None);
                                        if let Some(cb) = &on_action {
                                            cb.call((t_id.clone(), act_id.clone()));
                                        }
                                    }
                                },
                                span {
                                    class: "cw-row",
                                    if let Some(icon_name) = ic {
                                        Icon { name: icon_name, size: 14 }
                                    }
                                    span { "{lbl}" }
                                }
                                if let Some(shortcut) = sc {
                                    span { class: "cw-mono cw-text-xs cw-text-subtle", "{shortcut}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render_tree_branch(
    node: &TreeNode,
    mut expanded_ids: Signal<Vec<String>>,
    force_expand: bool,
    show_guides: bool,
    selected_id: &Option<String>,
    on_select: EventHandler<String>,
    has_ctx_menu: bool,
    mut ctx_state: Signal<Option<(String, f64, f64)>>,
    est_menu_h: f64,
) -> Element {
    let theme = use_connect_theme();
    let (id, key_id) = (node.id.clone(), node.id.clone());
    let ctx_id = node.id.clone();
    let ctx_sel_id = node.id.clone();
    let more_id = node.id.clone();
    let more_sel_id = node.id.clone();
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
            key: "{key_id}",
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
                oncontextmenu: move |evt| {
                    if has_ctx_menu && !is_disabled {
                        evt.prevent_default();
                        evt.stop_propagation();
                        on_select.call(ctx_sel_id.clone());
                        let coords = evt.data().client_coordinates();
                        let tid = ctx_id.clone();
                        spawn(async move {
                            let vp = theme.viewport_size().await;
                            let (lx, ly) = clamp_context_menu_coords(coords.x, coords.y, vp, 200.0, est_menu_h);
                            ctx_state.set(Some((tid, lx, ly)));
                        });
                    }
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
                if meta.is_some() || badge.is_some() || (has_ctx_menu && !is_disabled) {
                    span {
                        class: "cw-row cw-shrink-0",
                        style: "gap:5px;",
                        if let Some(m) = meta {
                            span { class: "cw-mono cw-text-xs cw-text-subtle", "{m}" }
                        }
                        if let Some(b) = badge {
                            span { class: "cw-tree-badge cw-tabular", "{b}" }
                        }
                        if has_ctx_menu && !is_disabled {
                            span {
                                role: "button",
                                tabindex: "0",
                                title: "Item actions",
                                aria_label: "Item actions",
                                class: "cw-icon-btn cw-icon-btn-sm cw-btn-subtle",
                                style: "width:22px;height:22px;",
                                onclick: move |evt| {
                                    evt.prevent_default();
                                    evt.stop_propagation();
                                    on_select.call(more_sel_id.clone());
                                    let coords = evt.data().client_coordinates();
                                    let tid = more_id.clone();
                                    spawn(async move {
                                        let vp = theme.viewport_size().await;
                                        let (lx, ly) = clamp_context_menu_coords(coords.x, coords.y, vp, 200.0, est_menu_h);
                                        ctx_state.set(Some((tid, lx, ly)));
                                    });
                                },
                                Icon { name: IconName::MoreHorizontal, size: 13 }
                            }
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
                        {render_tree_branch(child, expanded_ids, force_expand, show_guides, selected_id, on_select, has_ctx_menu, ctx_state, est_menu_h)}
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
    #[props(default)] context_items: Vec<FlyoutMenuItem>,
    #[props(default)] on_context_action: Option<EventHandler<(String, String)>>,
) -> Element {
    let mut expanded_ids = use_signal(|| default_expanded_ids);
    let mut query = use_signal(String::new);
    let mut ctx_state: Signal<Option<(String, f64, f64)>> = use_signal(|| None);

    let q = query();
    let filtering = !q.trim().is_empty();
    let visible_nodes = if filtering {
        filter_tree_nodes(&nodes, &q)
    } else {
        nodes.clone()
    };
    let all_folders = collect_tree_folder_ids(&nodes);
    let has_ctx = !context_items.is_empty();
    let est_menu_h = (context_items.len() as f64 * 36.0 + 16.0).clamp(72.0, 320.0);

    rsx! {
        div {
            role: "tree",
            class: "cw-card cw-tree-card",
            onkeydown: move |evt| {
                if evt.key() == Key::Escape && ctx_state().is_some() {
                    ctx_state.set(None);
                }
            },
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
                        {render_tree_branch(node, expanded_ids, filtering, show_guides, &selected_id, on_select_node, has_ctx, ctx_state, est_menu_h)}
                    }
                }
            }

            {render_item_context_menu(ctx_state, &context_items, on_context_action)}
        }
    }
}
