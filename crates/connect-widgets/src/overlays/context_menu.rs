use dioxus::prelude::*;

use super::flyouts::FlyoutMenuItem;
use super::focus_trap::{boundary_enabled_menu_index, step_enabled_menu_index};
use crate::icons::Icon;
use crate::theme::use_connect_theme;

pub fn clamp_context_menu_coords(
    click_x: f64,
    click_y: f64,
    viewport: (f64, f64),
    menu_width: f64,
    menu_height: f64,
) -> (f64, f64) {
    let margin = 12.0;
    let max_x = (viewport.0 - menu_width - margin).max(margin);
    let max_y = (viewport.1 - menu_height - margin).max(margin);
    (click_x.clamp(margin, max_x), click_y.clamp(margin, max_y))
}

#[component]
pub fn ContextMenuArea(
    items: Vec<FlyoutMenuItem>,
    on_select: EventHandler<String>,
    #[props(default = 205.0)] min_width: f64,
    #[props(default)] class: String,
    #[props(default)] style: String,
    children: Element,
) -> Element {
    let theme = use_connect_theme();
    let mut open_pos: Signal<Option<(f64, f64)>> = use_signal(|| None);
    let mut highlight_idx: Signal<Option<usize>> = use_signal(|| None);
    let est_h = (items.len() as f64 * 38.0 + 16.0).clamp(80.0, 340.0);
    let current_pos = open_pos();
    let cur_hi = highlight_idx();
    let enabled_flags: Vec<bool> = items.iter().map(|it| !it.disabled).collect();
    let enabled_open = enabled_flags.clone();
    let items_for_key = items.clone();

    rsx! {
        div {
            class: if current_pos.is_some() { "cw-flyout-open {class}" } else { "{class}" },
            style: "{style}",
            oncontextmenu: move |evt| {
                evt.prevent_default();
                let coords = evt.data().client_coordinates();
                let raw_x = coords.x;
                let raw_y = coords.y;
                let flags = enabled_open.clone();
                spawn(async move {
                    let vp = theme.viewport_size().await;
                    let clamped = clamp_context_menu_coords(raw_x, raw_y, vp, min_width, est_h);
                    open_pos.set(Some(clamped));
                    highlight_idx.set(boundary_enabled_menu_index(&flags, false));
                });
            },
            onkeydown: move |evt| {
                if current_pos.is_none() {
                    return;
                }
                match evt.key() {
                    Key::Escape => {
                        evt.prevent_default();
                        open_pos.set(None);
                        highlight_idx.set(None);
                    }
                    Key::ArrowDown => {
                        evt.prevent_default();
                        highlight_idx.set(step_enabled_menu_index(&enabled_flags, highlight_idx(), 1));
                    }
                    Key::ArrowUp => {
                        evt.prevent_default();
                        highlight_idx.set(step_enabled_menu_index(&enabled_flags, highlight_idx(), -1));
                    }
                    Key::Home => {
                        evt.prevent_default();
                        highlight_idx.set(boundary_enabled_menu_index(&enabled_flags, false));
                    }
                    Key::End => {
                        evt.prevent_default();
                        highlight_idx.set(boundary_enabled_menu_index(&enabled_flags, true));
                    }
                    Key::Enter => {
                        if let Some(idx) = highlight_idx() {
                            if let Some(item) = items_for_key.get(idx) {
                                if !item.disabled {
                                    evt.prevent_default();
                                    open_pos.set(None);
                                    highlight_idx.set(None);
                                    on_select.call(item.id.clone());
                                }
                            }
                        }
                    }
                    _ => {}
                }
            },
            {children}

            if let Some((lx, ly)) = current_pos {
                div {
                    class: "cw-backdrop-dismiss",
                    style: "z-index:9100;",
                    onclick: move |_| {
                        open_pos.set(None);
                        highlight_idx.set(None);
                    },
                    oncontextmenu: move |evt| {
                        evt.prevent_default();
                        open_pos.set(None);
                        highlight_idx.set(None);
                    },
                }
                div {
                    role: "menu",
                    tabindex: "-1",
                    onmounted: move |evt| {
                        let data = evt.data();
                        spawn(async move {
                            let _ = data.set_focus(true).await;
                        });
                    },
                    class: "cw-flyout cw-anim-flyout",
                    style: "position:fixed;left:{lx:.1}px;top:{ly:.1}px;min-width:{min_width:.1}px;z-index:9200;\
                            border-radius:16px;padding:6px;display:flex;flex-direction:column;gap:3px;outline:none;",
                    for (idx, item) in items.iter().enumerate() {
                        {
                            let id = item.id.clone();
                            let lbl = item.label.clone();
                            let ic = item.icon;
                            let sc = item.shortcut.clone();
                            let danger = item.danger;
                            let div_before = item.divider_before;
                            let disabled = item.disabled;
                            let is_hi = cur_hi == Some(idx);
                            rsx! {
                                div {
                                    key: "{item.id}",
                                    if div_before {
                                        div { style: "height:1px;background:var(--cw-border);margin:4px 0;" }
                                    }
                                    button {
                                        r#type: "button",
                                        role: "menuitem",
                                        disabled: disabled,
                                        "data-danger": "{danger}",
                                        "data-highlighted": "{is_hi}",
                                        class: "cw-menu-item",
                                        onmouseenter: move |_| {
                                            if !disabled {
                                                highlight_idx.set(Some(idx));
                                            }
                                        },
                                        onmouseleave: move |_| {
                                            if highlight_idx() == Some(idx) {
                                                highlight_idx.set(None);
                                            }
                                        },
                                        onclick: move |evt| {
                                            evt.stop_propagation();
                                            if !disabled {
                                                open_pos.set(None);
                                                highlight_idx.set(None);
                                                on_select.call(id.clone());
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
    }
}
