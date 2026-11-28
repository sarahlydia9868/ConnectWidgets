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
    #[props(default)] context_items: Vec<FlyoutMenuItem>,
    #[props(default)] on_context_action: Option<EventHandler<(String, String)>>,
) -> Element {
    let theme = use_connect_theme();
    let mut prev_layout = use_signal(|| layout);
    let mut live_layout = use_signal(|| layout);
    let mut query = use_signal(String::new);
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
            onkeydown: move |evt| {
                if evt.key() == Key::Escape && ctx_state().is_some() {
                    ctx_state.set(None);
                }
            },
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
                            let ctx_id = item.id.clone();
                            let ctx_sel_id = item.id.clone();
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

            {render_item_context_menu(ctx_state, &context_items, on_context_action)}
        }
    }
}
