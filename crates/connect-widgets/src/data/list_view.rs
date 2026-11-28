use dioxus::prelude::*;

use super::tree_list::render_item_context_menu;
use crate::feedback::{Avatar, BadgeSeverity, InfoBadge, PresenceStatus};
use crate::icons::{Icon, IconName};
use crate::overlays::{clamp_context_menu_coords, FlyoutMenuItem};
use crate::theme::use_connect_theme;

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

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ListSortField {
    #[default]
    Default,
    Name,
    Size,
    Type,
}

impl ListSortField {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Default => "Order",
            Self::Name => "Name",
            Self::Size => "Size",
            Self::Type => "Type",
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ListItem {
    pub id: String,
    pub title: String,
    pub subtitle: Option<String>,
    pub meta: Option<String>,
    pub sort_bytes: u64,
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
            sort_bytes: 0,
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
        let m = meta.into();
        if self.sort_bytes == 0 {
            self.sort_bytes = parse_approx_bytes(&m);
        }
        self.meta = Some(m);
        self
    }

    pub fn with_sort_bytes(mut self, bytes: u64) -> Self {
        self.sort_bytes = bytes;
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

pub fn parse_approx_bytes(text: &str) -> u64 {
    let mut parts = text.split_whitespace();
    let Some(num_s) = parts.next() else {
        return 0;
    };
    let Ok(val) = num_s.parse::<f64>() else {
        return 0;
    };
    match parts
        .next()
        .map(|u| u.to_ascii_uppercase())
        .as_deref()
        .unwrap_or("B")
    {
        "GB" => (val * 1024.0 * 1024.0 * 1024.0) as u64,
        "MB" => (val * 1024.0 * 1024.0) as u64,
        "KB" => (val * 1024.0) as u64,
        _ => val.max(0.0) as u64,
    }
}

#[component]
pub fn ListView(
    items: Vec<ListItem>,
    #[props(default)] selected_id: Option<String>,
    on_select: EventHandler<String>,
    #[props(default)] layout: ListViewLayout,
    #[props(default = false)] searchable: bool,
    #[props(default = false)] sortable: bool,
    #[props(default = false)] show_layout_switcher: bool,
    #[props(default = false)] multi_select: bool,
    #[props(default)] selected_ids: Vec<String>,
    #[props(default)] on_selection_change: Option<EventHandler<Vec<String>>>,
    #[props(default)] context_items: Vec<FlyoutMenuItem>,
    #[props(default)] on_context_action: Option<EventHandler<(String, String)>>,
) -> Element {
    let theme = use_connect_theme();
    let mut prev_layout = use_signal(|| layout);
    let mut live_layout = use_signal(|| layout);
    let mut query = use_signal(String::new);
    let mut sort_field = use_signal(ListSortField::default);
    let mut sort_asc = use_signal(|| true);
    let mut ctx_state: Signal<Option<(String, f64, f64)>> = use_signal(|| None);

    if *prev_layout.peek() != layout {
        prev_layout.set(layout);
        live_layout.set(layout);
    }

    let cur_layout = live_layout();
    let is_compact = cur_layout == ListViewLayout::Compact;
    let is_grid = cur_layout == ListViewLayout::Grid;
    let q = query();
    let q_low = q.trim().to_ascii_lowercase();
    let has_ctx = !context_items.is_empty();
    let est_menu_h = (context_items.len() as f64 * 36.0 + 16.0).clamp(72.0, 320.0);
    let cur_sort = sort_field();
    let asc = sort_asc();

    let mut visible: Vec<&ListItem> = items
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

    match cur_sort {
        ListSortField::Default => {}
        ListSortField::Name => {
            visible.sort_by(|a, b| {
                let cmp = a
                    .title
                    .to_ascii_lowercase()
                    .cmp(&b.title.to_ascii_lowercase());
                if asc { cmp } else { cmp.reverse() }
            });
        }
        ListSortField::Size => {
            visible.sort_by(|a, b| {
                let cmp = a.sort_bytes.cmp(&b.sort_bytes);
                if asc { cmp } else { cmp.reverse() }
            });
        }
        ListSortField::Type => {
            visible.sort_by(|a, b| {
                let ta = a.badge.as_ref().map(|x| x.0.as_str()).unwrap_or("");
                let tb = b.badge.as_ref().map(|x| x.0.as_str()).unwrap_or("");
                let cmp = ta.cmp(tb).then_with(|| a.title.cmp(&b.title));
                if asc { cmp } else { cmp.reverse() }
            });
        }
    }

    let visible_ids: Vec<String> = visible.iter().map(|i| i.id.clone()).collect();
    let multi_count = selected_ids.len();

    rsx! {
        div {
            class: "cw-card cw-listview-card",
            onkeydown: move |evt| {
                if evt.key() == Key::Escape && ctx_state().is_some() {
                    ctx_state.set(None);
                }
            },
            if searchable || sortable || show_layout_switcher {
                div {
                    class: "cw-explorer-toolbar",
                    style: "flex-wrap:wrap;",
                    if searchable {
                        div {
                            class: "cw-explorer-search",
                            style: "min-width:120px;",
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
                    if sortable {
                        div {
                            class: "cw-row",
                            style: "gap:2px;",
                            for f in [ListSortField::Name, ListSortField::Size, ListSortField::Type] {
                                button {
                                    key: "{f.label()}",
                                    r#type: "button",
                                    class: if cur_sort == f { "cw-btn-accent cw-text-xs" } else { "cw-btn-subtle cw-text-xs" },
                                    style: "height:26px;padding:0 7px;border-radius:7px;font-size:11px;font-weight:600;cursor:pointer;",
                                    onclick: move |_| {
                                        if sort_field() == f {
                                            sort_asc.set(!sort_asc());
                                        } else {
                                            sort_field.set(f);
                                            sort_asc.set(true);
                                        }
                                    },
                                    if cur_sort == f {
                                        if asc { "{f.label()} ↑" } else { "{f.label()} ↓" }
                                    } else {
                                        "{f.label()}"
                                    }
                                }
                            }
                        }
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

            if multi_select && multi_count > 1 {
                div {
                    class: "cw-row-between cw-text-xs",
                    style: "padding:4px 10px;border-radius:8px;background:rgba(var(--cw-accent-rgb),0.12);border:1px solid rgba(var(--cw-accent-border-rgb),0.32);",
                    span { class: "cw-text-fg", style: "font-weight:700;", "{multi_count} items selected" }
                    button {
                        r#type: "button",
                        class: "cw-text-accent",
                        style: "font-weight:600;cursor:pointer;",
                        onclick: move |_| {
                            if let Some(cb) = &on_selection_change {
                                cb.call(Vec::new());
                            }
                        },
                        "Clear"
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
                    aria_multiselectable: "{multi_select}",
                    "data-layout": "{cur_layout.as_str()}",
                    class: "cw-listview-body",
                    for item in visible {
                        {
                            let (id, key_id) = (item.id.clone(), item.id.clone());
                            let ctx_id = item.id.clone();
                            let ctx_sel_id = item.id.clone();
                            let more_id = item.id.clone();
                            let more_sel_id = item.id.clone();
                            let active = selected_id.as_deref() == Some(id.as_str())
                                || (multi_select && selected_ids.iter().any(|s| s == &id));
                            let title = item.title.clone();
                            let subtitle = item.subtitle.clone();
                            let meta = item.meta.clone();
                            let icon = item.icon;
                            let badge = item.badge.clone();
                            let av_name = item.avatar_name.clone();
                            let av_status = item.status;
                            let cur_sel_vec = selected_ids.clone();
                            let anchor_opt = selected_id.clone();
                            let vis_snapshot = visible_ids.clone();
                            rsx! {
                                div {
                                    key: "{key_id}",
                                    role: "option",
                                    tabindex: "0",
                                    aria_selected: "{active}",
                                    "data-selected": "{active}",
                                    class: "cw-list-item",
                                    onclick: move |evt| {
                                        let m = evt.modifiers();
                                        if multi_select && (m.ctrl() || m.meta()) {
                                            let mut next = cur_sel_vec.clone();
                                            if let Some(p) = next.iter().position(|x| x == &id) {
                                                next.remove(p);
                                            } else {
                                                next.push(id.clone());
                                            }
                                            if let Some(cb) = &on_selection_change {
                                                cb.call(next);
                                            }
                                        } else if multi_select && m.shift() {
                                            if let Some(anc) = &anchor_opt {
                                                let a_i = vis_snapshot.iter().position(|x| x == anc).unwrap_or(0);
                                                let b_i = vis_snapshot.iter().position(|x| x == &id).unwrap_or(0);
                                                let (lo, hi) = if a_i <= b_i { (a_i, b_i) } else { (b_i, a_i) };
                                                let slice = vis_snapshot[lo..=hi].to_vec();
                                                if let Some(cb) = &on_selection_change {
                                                    cb.call(slice);
                                                }
                                            }
                                            on_select.call(id.clone());
                                        } else {
                                            if multi_select {
                                                if let Some(cb) = &on_selection_change {
                                                    cb.call(vec![id.clone()]);
                                                }
                                            }
                                            on_select.call(id.clone());
                                        }
                                    },
                                    oncontextmenu: move |evt| {
                                        if has_ctx {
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
                                    } else {
                                        div {
                                            class: "cw-row cw-shrink-0",
                                            style: "gap:5px;",
                                            if let Some((b_lbl, b_sev)) = badge {
                                                InfoBadge { value: b_lbl, severity: b_sev }
                                            }
                                            if let Some(m) = meta {
                                                span { class: "cw-mono cw-text-xs cw-text-subtle", "{m}" }
                                            }
                                            if has_ctx {
                                                button {
                                                    r#type: "button",
                                                    aria_label: "Item actions",
                                                    class: "cw-btn-subtle cw-text-muted",
                                                    style: "width:24px;height:24px;border-radius:6px;display:inline-flex;align-items:center;justify-content:center;cursor:pointer;",
                                                    onclick: move |evt| {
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
                            }
                        }
                    }
                }
            }

            {render_item_context_menu(ctx_state, &context_items, on_context_action)}
        }
    }
}
