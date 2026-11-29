use dioxus::prelude::*;

use crate::icons::{Icon, IconName};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum DockEdge {
    #[default]
    Bottom,
    Top,
    Left,
    Right,
}

impl DockEdge {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Bottom => "bottom",
            Self::Top => "top",
            Self::Left => "left",
            Self::Right => "right",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Bottom => "Bottom",
            Self::Top => "Top",
            Self::Left => "Left",
            Self::Right => "Right",
        }
    }

    pub const fn is_vertical(self) -> bool {
        matches!(self, Self::Left | Self::Right)
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct DockAppItem {
    pub id: String,
    pub label: String,
    pub icon: IconName,
    pub badge: Option<String>,
    pub shortcut: Option<String>,
    pub divider_before: bool,
}

impl DockAppItem {
    pub fn new(id: impl Into<String>, label: impl Into<String>, icon: IconName) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon,
            badge: None,
            shortcut: None,
            divider_before: false,
        }
    }

    pub fn with_badge(mut self, badge: impl Into<String>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    pub fn with_shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    pub fn with_divider_before(mut self) -> Self {
        self.divider_before = true;
        self
    }
}

pub fn compute_dock_item_scale(index: usize, hovered: Option<usize>) -> (f64, f64) {
    let Some(h) = hovered else {
        return (1.0, 0.0);
    };
    match index.abs_diff(h) {
        0 => (1.22, -7.0),
        1 => (1.10, -3.0),
        2 => (1.03, -1.0),
        _ => (1.0, 0.0),
    }
}

pub(crate) fn dock_item_transform_css(edge: DockEdge, scale: f64, lift: f64) -> String {
    let mag = -lift;
    let (dx, dy) = match edge {
        DockEdge::Bottom => (0.0, -mag),
        DockEdge::Top => (0.0, mag),
        DockEdge::Left => (mag, 0.0),
        DockEdge::Right => (-mag, 0.0),
    };
    format!("transform:translate3d({dx:.1}px, {dy:.1}px, 0) scale({scale:.2});")
}

#[component]
pub fn DockDivider(#[props(default = false)] vertical: bool) -> Element {
    rsx! {
        span {
            aria_hidden: "true",
            "data-vertical": "{vertical}",
            class: "cw-floating-dock-sep",
        }
    }
}

#[component]
pub fn FloatingDock(
    items: Vec<DockAppItem>,
    active_id: String,
    on_select: EventHandler<String>,
    #[props(default = false)] vertical: bool,
    #[props(default)] edge: Option<DockEdge>,
    #[props(default = false)] fixed_bottom: bool,
) -> Element {
    let mut hovered_idx = use_signal(|| None::<usize>);

    if items.is_empty() {
        return rsx! {};
    }

    let resolved_edge = edge.unwrap_or(if vertical {
        DockEdge::Left
    } else {
        DockEdge::Bottom
    });
    let is_vert = resolved_edge.is_vertical();

    let dock_nav = rsx! {
        nav {
            aria_label: "Application dock",
            "data-edge": "{resolved_edge.as_str()}",
            "data-vertical": "{is_vert}",
            "data-fixed": "{fixed_bottom}",
            class: "cw-floating-dock",
            onpointerleave: move |_| hovered_idx.set(None),
            for (idx, item) in items.iter().enumerate() {
                {
                    let id = item.id.clone();
                    let tip_text = match &item.shortcut {
                        Some(sc) => format!("{} · {sc}", item.label),
                        None => item.label.clone(),
                    };
                    let aria_lbl = item.label.clone();
                    let icon = item.icon;
                    let badge = item.badge.clone();
                    let show_sep = idx > 0 && item.divider_before;
                    let is_active = id == active_id;
                    let is_hovered = hovered_idx() == Some(idx);
                    let (scale, lift) = compute_dock_item_scale(idx, hovered_idx());
                    let btn_transform = dock_item_transform_css(resolved_edge, scale, lift);
                    rsx! {
                        if show_sep {
                            DockDivider { key: "sep-{id}", vertical: is_vert }
                        }
                        div {
                            key: "{id}",
                            "data-hovered": "{is_hovered}",
                            class: "cw-floating-dock-slot",
                            if is_hovered {
                                span {
                                    key: "tip",
                                    aria_hidden: "true",
                                    class: "cw-floating-dock-tip cw-anim-pop",
                                    "{tip_text}"
                                }
                            }
                            button {
                                key: "btn",
                                r#type: "button",
                                aria_label: "{aria_lbl}",
                                aria_current: if is_active { "page" } else { "" },
                                "data-active": "{is_active}",
                                class: "cw-floating-dock-btn",
                                style: "{btn_transform}",
                                onpointerenter: move |evt| {
                                    if evt.data().pointer_type() == "mouse" {
                                        hovered_idx.set(Some(idx));
                                    }
                                },
                                onpointerleave: move |evt| {
                                    if evt.data().pointer_type() != "mouse" && hovered_idx() == Some(idx) {
                                        hovered_idx.set(None);
                                    }
                                },
                                onclick: move |_| {
                                    on_select.call(id.clone());
                                },
                                Icon { name: icon, size: 19 }
                                if let Some(b) = badge {
                                    span {
                                        class: "cw-floating-dock-badge cw-tabular",
                                        "{b}"
                                    }
                                }
                            }
                            span {
                                key: "dot",
                                aria_hidden: "true",
                                "data-active": "{is_active}",
                                class: "cw-floating-dock-dot",
                            }
                        }
                    }
                }
            }
        }
    };

    if fixed_bottom {
        dock_nav
    } else {
        rsx! {
            div {
                "data-vertical": "{is_vert}",
                class: "cw-dock-scroll cw-no-scrollbar",
                {dock_nav}
            }
        }
    }
}
