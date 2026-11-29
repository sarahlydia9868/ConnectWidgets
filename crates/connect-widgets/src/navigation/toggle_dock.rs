use dioxus::prelude::*;

use super::floating_dock::{
    compute_dock_item_scale, dock_item_transform_css, DockAppItem, DockDivider, DockEdge,
};
use crate::icons::Icon;

pub fn toggle_dock_selection(selected: &[String], id: &str) -> Vec<String> {
    let mut next = selected.to_vec();
    if let Some(pos) = next.iter().position(|x| x == id) {
        next.remove(pos);
    } else {
        next.push(id.to_string());
    }
    next
}

#[component]
pub fn ToggleDock(
    items: Vec<DockAppItem>,
    selected_ids: Vec<String>,
    #[props(default)] on_toggle: Option<EventHandler<String>>,
    #[props(default)] on_change: Option<EventHandler<Vec<String>>>,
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

    let dock_bar = rsx! {
        div {
            role: "toolbar",
            aria_label: "Multi-select tool dock",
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
                    let is_selected = selected_ids.iter().any(|s| s == &id);
                    let is_hovered = hovered_idx() == Some(idx);
                    let (scale, lift) = compute_dock_item_scale(idx, hovered_idx());
                    let btn_transform = dock_item_transform_css(resolved_edge, scale, lift);
                    let cur_selected = selected_ids.clone();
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
                                aria_pressed: "{is_selected}",
                                "data-active": "{is_selected}",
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
                                    if let Some(cb) = &on_toggle {
                                        cb.call(id.clone());
                                    }
                                    if let Some(cb_vec) = &on_change {
                                        cb_vec.call(toggle_dock_selection(&cur_selected, &id));
                                    }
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
                                "data-active": "{is_selected}",
                                class: "cw-floating-dock-dot",
                            }
                        }
                    }
                }
            }
        }
    };

    if fixed_bottom {
        dock_bar
    } else {
        rsx! {
            div {
                "data-vertical": "{is_vert}",
                class: "cw-dock-scroll cw-no-scrollbar",
                {dock_bar}
            }
        }
    }
}
