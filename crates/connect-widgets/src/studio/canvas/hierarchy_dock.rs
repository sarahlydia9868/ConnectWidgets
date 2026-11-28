use dioxus::prelude::*;

use crate::icons::{Icon, IconName};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum DockOrientation {
    #[default]
    Horizontal,
    Vertical,
}

impl DockOrientation {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Horizontal => "horizontal",
            Self::Vertical => "vertical",
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ToolDockItem {
    pub id: String,
    pub label: String,
    pub icon: IconName,
    pub shortcut: Option<String>,
    pub disabled: bool,
}

impl ToolDockItem {
    pub fn new(id: impl Into<String>, label: impl Into<String>, icon: IconName) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon,
            shortcut: None,
            disabled: false,
        }
    }

    pub fn with_shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

#[component]
pub fn ToolDock(
    items: Vec<ToolDockItem>,
    #[props(default)] active_id: String,
    #[props(default = DockOrientation::Horizontal)] orientation: DockOrientation,
    #[props(default = true)] show_labels: bool,
    #[props(default = true)] show_shortcuts: bool,
    #[props(default)] on_select: Option<EventHandler<String>>,
) -> Element {
    let fallback_id = if active_id.is_empty() {
        items.first().map(|i| i.id.clone()).unwrap_or_default()
    } else {
        active_id.clone()
    };
    let mut prev_prop = use_signal(|| fallback_id.clone());
    let mut live_active = use_signal(|| fallback_id);

    if !active_id.is_empty() && *prev_prop.peek() != active_id {
        prev_prop.set(active_id.clone());
        live_active.set(active_id);
    }

    let cur = live_active();

    rsx! {
        div {
            role: "toolbar",
            "data-orientation": "{orientation.as_str()}",
            class: "cw-tooldock",
            for item in items {
                {
                    let id_str = item.id.clone();
                    let is_active = cur == item.id;
                    let title_str = match &item.shortcut {
                        Some(sc) => format!("{} ({sc})", item.label),
                        None => item.label.clone(),
                    };
                    rsx! {
                        button {
                            key: "{item.id}",
                            r#type: "button",
                            disabled: item.disabled,
                            aria_label: "{title_str}",
                            title: "{title_str}",
                            "data-active": "{is_active}",
                            class: "cw-tooldock-btn",
                            onclick: move |_| {
                                live_active.set(id_str.clone());
                                if let Some(cb) = &on_select {
                                    cb.call(id_str.clone());
                                }
                            },
                            Icon { name: item.icon, size: 15 }
                            if show_labels {
                                span { "{item.label}" }
                            }
                            if show_shortcuts {
                                if let Some(sc) = item.shortcut {
                                    span { class: "cw-tooldock-kbd cw-mono", "{sc}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct HierarchyNode {
    pub id: String,
    pub label: String,
    pub subtitle: Option<String>,
    pub icon: Option<IconName>,
    pub parent_id: Option<String>,
    pub expanded: bool,
    pub visible: bool,
    pub locked: bool,
}

impl HierarchyNode {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            subtitle: None,
            icon: None,
            parent_id: None,
            expanded: true,
            visible: true,
            locked: false,
        }
    }

    pub fn with_parent(mut self, parent_id: impl Into<String>) -> Self {
        self.parent_id = Some(parent_id.into());
        self
    }

    pub fn with_subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn with_icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = expanded;
        self
    }

    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    pub fn locked(mut self, locked: bool) -> Self {
        self.locked = locked;
        self
    }
}

/// Returns `(node_index, depth)` in depth-first tree order, omitting descendants of collapsed nodes.
pub fn flatten_visible_hierarchy(nodes: &[HierarchyNode]) -> Vec<(usize, usize)> {
    fn walk(
        nodes: &[HierarchyNode],
        parent: Option<&str>,
        depth: usize,
        out: &mut Vec<(usize, usize)>,
    ) {
        if depth > 32 {
            return;
        }
        for (idx, n) in nodes.iter().enumerate() {
            let matches_parent = match (&n.parent_id, parent) {
                (None, None) => true,
                (Some(p), Some(target)) => p == target,
                (Some(p), None) => !nodes.iter().any(|x| x.id == *p),
                _ => false,
            };
            if matches_parent && !out.iter().any(|(seen, _)| *seen == idx) {
                out.push((idx, depth));
                if n.expanded {
                    walk(nodes, Some(n.id.as_str()), depth + 1, out);
                }
            }
        }
    }
    let mut out = Vec::with_capacity(nodes.len());
    walk(nodes, None, 0, &mut out);
    out
}

fn is_descendant(nodes: &[HierarchyNode], candidate_id: &str, ancestor_id: &str) -> bool {
    let mut cur = Some(candidate_id);
    let mut guard = 0;
    while let Some(cid) = cur {
        if cid == ancestor_id {
            return true;
        }
        guard += 1;
        if guard > nodes.len() {
            break;
        }
        cur = nodes
            .iter()
            .find(|n| n.id == cid)
            .and_then(|n| n.parent_id.as_deref());
    }
    false
}

/// Reorders `from_id` before/at `to_id` (same parent) or nests `from_id` inside `to_id`
/// while preventing ancestor cycles.
pub fn reorder_hierarchy_node(
    nodes: &[HierarchyNode],
    from_id: &str,
    to_id: &str,
    nest_into_target: bool,
) -> Vec<HierarchyNode> {
    if from_id == to_id || is_descendant(nodes, to_id, from_id) {
        return nodes.to_vec();
    }
    let mut list = nodes.to_vec();
    let Some(src_idx) = list.iter().position(|n| n.id == from_id) else {
        return list;
    };
    let Some(target_parent) = list.iter().find(|n| n.id == to_id).map(|n| n.parent_id.clone()) else {
        return list;
    };

    let mut moved = list.remove(src_idx);
    if nest_into_target {
        moved.parent_id = Some(to_id.to_string());
        if let Some(t) = list.iter_mut().find(|n| n.id == to_id) {
            t.expanded = true;
        }
        let dst = list
            .iter()
            .position(|n| n.id == to_id)
            .map(|p| p + 1)
            .unwrap_or(list.len());
        list.insert(dst, moved);
    } else {
        moved.parent_id = target_parent;
        let dst = list
            .iter()
            .position(|n| n.id == to_id)
            .unwrap_or(list.len());
        list.insert(dst, moved);
    }
    list
}

#[component]
pub fn HierarchyTree(
    nodes: Vec<HierarchyNode>,
    #[props(default)] selected_id: Option<String>,
    #[props(default = true)] allow_reorder: bool,
    #[props(default = true)] show_toggles: bool,
    #[props(default)] on_select: Option<EventHandler<String>>,
    #[props(default)] on_change: Option<EventHandler<Vec<HierarchyNode>>>,
) -> Element {
    let mut prev_nodes = use_signal(|| nodes.clone());
    let mut live_nodes = use_signal(|| nodes.clone());
    let mut prev_sel = use_signal(|| selected_id.clone());
    let mut live_sel = use_signal(|| selected_id.clone());
    let mut drag_src: Signal<Option<String>> = use_signal(|| None);
    let mut hover_dst: Signal<Option<String>> = use_signal(|| None);

    if *prev_nodes.peek() != nodes {
        prev_nodes.set(nodes.clone());
        live_nodes.set(nodes);
    }
    if *prev_sel.peek() != selected_id {
        prev_sel.set(selected_id.clone());
        live_sel.set(selected_id);
    }

    let snapshot = live_nodes.read().clone();
    let visible_rows = flatten_visible_hierarchy(&snapshot);
    let active_sel = live_sel();
    let cur_hover = hover_dst();

    rsx! {
        div {
            role: "tree",
            class: "cw-hierarchy",
            onmouseleave: move |_| {
                drag_src.set(None);
                hover_dst.set(None);
            },
            for (idx, depth) in visible_rows {
                {
                    let node = &snapshot[idx];
                    let nid = node.id.clone();
                    let nid_click = node.id.clone();
                    let nid_down = node.id.clone();
                    let nid_enter = node.id.clone();
                    let nid_up = node.id.clone();
                    let has_children = snapshot.iter().any(|c| c.parent_id.as_deref() == Some(node.id.as_str()));
                    let is_expanded = node.expanded;
                    let is_vis = node.visible;
                    let is_lock = node.locked;
                    let is_selected = active_sel.as_deref() == Some(node.id.as_str());
                    let is_drop = cur_hover.as_deref() == Some(node.id.as_str())
                        && drag_src().as_deref() != Some(node.id.as_str());
                    let indent_px = depth * 18;
                    let lbl = node.label.clone();
                    let sub = node.subtitle.clone();
                    let lead_icon = node.icon;

                    rsx! {
                        div {
                            key: "{nid}",
                            role: "treeitem",
                            "data-selected": "{is_selected}",
                            "data-drop-target": "{is_drop}",
                            "data-muted": "{!is_vis}",
                            class: "cw-hierarchy-row",
                            onmousedown: move |_| {
                                if allow_reorder {
                                    drag_src.set(Some(nid_down.clone()));
                                }
                            },
                            onmouseenter: move |_| {
                                if drag_src().is_some() {
                                    hover_dst.set(Some(nid_enter.clone()));
                                }
                            },
                            onmouseup: move |evt| {
                                if let Some(src) = drag_src() {
                                    if src != nid_up {
                                        let nest = evt.modifiers().alt();
                                        let updated = reorder_hierarchy_node(
                                            &live_nodes.read(),
                                            &src,
                                            &nid_up,
                                            nest,
                                        );
                                        live_nodes.set(updated.clone());
                                        if let Some(cb) = &on_change {
                                            cb.call(updated);
                                        }
                                    }
                                }
                                drag_src.set(None);
                                hover_dst.set(None);
                            },
                            onclick: move |_| {
                                live_sel.set(Some(nid_click.clone()));
                                if let Some(cb) = &on_select {
                                    cb.call(nid_click.clone());
                                }
                            },

                            div {
                                class: "cw-row cw-truncate",
                                style: "padding-left:{indent_px}px;gap:6px;min-width:0;flex:1 1 0%;",
                                if has_children {
                                    button {
                                        r#type: "button",
                                        aria_label: if is_expanded { "Collapse {lbl}" } else { "Expand {lbl}" },
                                        class: "cw-hierarchy-chevron",
                                        onmousedown: move |e| e.stop_propagation(),
                                        onclick: move |e| {
                                            e.stop_propagation();
                                            let mut list = live_nodes.read().clone();
                                            if let Some(n) = list.get_mut(idx) {
                                                n.expanded = !n.expanded;
                                            }
                                            live_nodes.set(list.clone());
                                            if let Some(cb) = &on_change {
                                                cb.call(list);
                                            }
                                        },
                                        Icon {
                                            name: if is_expanded { IconName::ChevronDown } else { IconName::ChevronRight },
                                            size: 12,
                                        }
                                    }
                                } else {
                                    span { style: "width:18px;flex-shrink:0;" }
                                }

                                if let Some(ic) = lead_icon {
                                    Icon { name: ic, size: 13, class: "cw-text-muted".to_string() }
                                }
                                span {
                                    class: "cw-text-xs cw-text-fg cw-truncate",
                                    style: "font-weight:600;",
                                    "{lbl}"
                                }
                                if let Some(s) = sub {
                                    span { class: "cw-mono cw-text-subtle", style: "font-size:10.5px;", "{s}" }
                                }
                            }

                            if show_toggles {
                                div {
                                    class: "cw-row",
                                    style: "gap:2px;flex-shrink:0;",
                                    button {
                                        r#type: "button",
                                        aria_label: if is_vis { "Hide {lbl}" } else { "Show {lbl}" },
                                        "data-active": "{!is_vis}",
                                        class: "cw-tl-state-btn",
                                        onmousedown: move |e| e.stop_propagation(),
                                        onclick: move |e| {
                                            e.stop_propagation();
                                            let mut list = live_nodes.read().clone();
                                            if let Some(n) = list.get_mut(idx) {
                                                n.visible = !n.visible;
                                            }
                                            live_nodes.set(list.clone());
                                            if let Some(cb) = &on_change {
                                                cb.call(list);
                                            }
                                        },
                                        Icon { name: if is_vis { IconName::Eye } else { IconName::EyeOff }, size: 12 }
                                    }
                                    button {
                                        r#type: "button",
                                        aria_label: if is_lock { "Unlock {lbl}" } else { "Lock {lbl}" },
                                        "data-active": "{is_lock}",
                                        class: "cw-tl-state-btn",
                                        onmousedown: move |e| e.stop_propagation(),
                                        onclick: move |e| {
                                            e.stop_propagation();
                                            let mut list = live_nodes.read().clone();
                                            if let Some(n) = list.get_mut(idx) {
                                                n.locked = !n.locked;
                                            }
                                            live_nodes.set(list.clone());
                                            if let Some(cb) = &on_change {
                                                cb.call(list);
                                            }
                                        },
                                        Icon { name: if is_lock { IconName::Lock } else { IconName::Unlock }, size: 12 }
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
