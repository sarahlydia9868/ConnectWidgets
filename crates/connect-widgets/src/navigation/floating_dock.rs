use dioxus::prelude::*;

use crate::icons::{Icon, IconName};

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct DockAppItem {
    pub id: String,
    pub label: String,
    pub icon: IconName,
    pub badge: Option<String>,
}

impl DockAppItem {
    pub fn new(id: impl Into<String>, label: impl Into<String>, icon: IconName) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon,
            badge: None,
        }
    }

    pub fn with_badge(mut self, badge: impl Into<String>) -> Self {
        self.badge = Some(badge.into());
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

#[component]
pub fn FloatingDock(
    items: Vec<DockAppItem>,
    active_id: String,
    on_select: EventHandler<String>,
    #[props(default = false)] vertical: bool,
    #[props(default = false)] fixed_bottom: bool,
) -> Element {
    let mut hovered_idx = use_signal(|| None::<usize>);

    if items.is_empty() {
        return rsx! {};
    }

    rsx! {
        nav {
            aria_label: "Application dock",
            "data-vertical": "{vertical}",
            "data-fixed": "{fixed_bottom}",
            class: "cw-floating-dock",
            onmouseleave: move |_| hovered_idx.set(None),
            for (idx, item) in items.iter().enumerate() {
                {
                    let id = item.id.clone();
                    let label = item.label.clone();
                    let icon = item.icon;
                    let badge = item.badge.clone();
                    let is_active = id == active_id;
                    let is_hovered = hovered_idx() == Some(idx);
                    let (scale, lift) = compute_dock_item_scale(idx, hovered_idx());
                    let btn_transform = if vertical {
                        let lift_x = -lift;
                        format!("transform:translate3d({lift_x:.1}px, 0, 0) scale({scale:.2});")
                    } else {
                        format!("transform:translate3d(0, {lift:.1}px, 0) scale({scale:.2});")
                    };
                    rsx! {
                        div {
                            key: "{id}",
                            class: "cw-floating-dock-slot",
                            if is_hovered {
                                span {
                                    aria_hidden: "true",
                                    class: "cw-floating-dock-tip cw-anim-pop",
                                    "{label}"
                                }
                            }
                            button {
                                r#type: "button",
                                aria_label: "{label}",
                                aria_current: if is_active { "page" } else { "" },
                                "data-active": "{is_active}",
                                class: "cw-floating-dock-btn",
                                style: "{btn_transform}",
                                onmouseenter: move |_| hovered_idx.set(Some(idx)),
                                onfocus: move |_| hovered_idx.set(Some(idx)),
                                onblur: move |_| {
                                    if hovered_idx() == Some(idx) {
                                        hovered_idx.set(None);
                                    }
                                },
                                onclick: move |_| on_select.call(id.clone()),
                                Icon { name: icon, size: 19 }
                                if let Some(b) = badge {
                                    span {
                                        class: "cw-floating-dock-badge cw-tabular",
                                        "{b}"
                                    }
                                }
                            }
                            span {
                                aria_hidden: "true",
                                "data-active": "{is_active}",
                                class: "cw-floating-dock-dot",
                            }
                        }
                    }
                }
            }
        }
    }
}
