use dioxus::prelude::*;

use crate::icons::{Icon, IconName};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum FloatingPosition {
    #[default]
    Left,
    Right,
    Center,
    Inline,
}

#[derive(Clone, Copy, PartialEq)]
enum MoveState {
    Idle,
    Active {
        start_x: f64,
        start_y: f64,
        orig_x: f64,
        orig_y: f64,
    },
}

#[component]
pub fn FloatingWindow(
    is_open: bool,
    on_close: EventHandler<MouseEvent>,
    title: String,
    #[props(default)] subtitle: Option<String>,
    #[props(default)] icon: Option<IconName>,
    #[props(default)] position: FloatingPosition,
    #[props(default = true)] collapsible: bool,
    #[props(default = true)] allow_ghost: bool,
    #[props(default = 52)] z_index: u32,
    #[props(default)] on_focus: Option<EventHandler<()>>,
    #[props(default)] footer: Option<Element>,
    children: Element,
) -> Element {
    let mut collapsed = use_signal(|| false);
    let mut ghost_mode = use_signal(|| false);
    let mut offset_x = use_signal(|| 0.0_f64);
    let mut offset_y = use_signal(|| 0.0_f64);
    let mut drag = use_signal(|| MoveState::Idle);

    if !is_open {
        return rsx! {};
    }

    let is_collapsed = collapsed();
    let is_ghost = ghost_mode();
    let ox = offset_x();
    let oy = offset_y();
    let is_dragging = !matches!(drag(), MoveState::Idle);

    let is_inline = position == FloatingPosition::Inline;
    let frame_style = match position {
        FloatingPosition::Inline => {
            "position:relative;width:min(420px,100%);border-radius:22px;display:flex;flex-direction:column;"
                .to_string()
        }
        FloatingPosition::Left => format!(
            "position:fixed;left:calc(min(28px, 4vw) + {ox:.1}px);bottom:calc(36px - {oy:.1}px);z-index:{z_index};\
             width:min(420px,calc(100vw - 32px));max-height:72dvh;border-radius:22px;display:flex;flex-direction:column;"
        ),
        FloatingPosition::Right => format!(
            "position:fixed;right:calc(min(28px, 4vw) - {ox:.1}px);bottom:calc(36px - {oy:.1}px);z-index:{z_index};\
             width:min(420px,calc(100vw - 32px));max-height:72dvh;border-radius:22px;display:flex;flex-direction:column;"
        ),
        FloatingPosition::Center => format!(
            "position:fixed;left:calc(50vw - min(220px, 50vw - 16px) + {ox:.1}px);top:calc(96px + {oy:.1}px);\
             z-index:{z_index};width:min(440px,calc(100vw - 32px));max-height:72dvh;border-radius:22px;display:flex;flex-direction:column;"
        ),
    };

    let header_border = if is_collapsed { "" } else { "border-bottom:1px solid var(--cw-border);" };
    let header_cursor = if is_inline {
        "cursor:default;"
    } else if is_dragging {
        "cursor:var(--cw-cursor-grabbing);"
    } else {
        "cursor:var(--cw-cursor-grab);"
    };
    let collapse_label = if is_collapsed { "Expand window" } else { "Collapse window" };

    rsx! {
        if is_dragging {
            div {
                style: "position:fixed;inset:0;z-index:9999;cursor:var(--cw-cursor-grabbing);user-select:none;touch-action:none;",
                onmousemove: move |evt| {
                    if evt.data().held_buttons().is_empty() {
                        drag.set(MoveState::Idle);
                        return;
                    }
                    if let MoveState::Active { start_x, start_y, orig_x, orig_y } = drag() {
                        let coords = evt.data().client_coordinates();
                        offset_x.set(orig_x + (coords.x - start_x));
                        offset_y.set(orig_y + (coords.y - start_y));
                    }
                },
                onmouseup: move |_| drag.set(MoveState::Idle),
            }
        }

        div {
            role: "dialog",
            aria_label: "{title}",
            "data-ghost": "{is_ghost}",
            "data-dragging": "{is_dragging}",
            class: "cw-window cw-anim-pop",
            style: "{frame_style}",
            onmousedown: move |_| {
                if let Some(f) = &on_focus {
                    f.call(());
                }
            },
            ontouchmove: move |evt| {
                if let MoveState::Active { start_x, start_y, orig_x, orig_y } = drag() {
                    if let Some(t) = evt.data().touches().first() {
                        evt.prevent_default();
                        let coords = t.client_coordinates();
                        offset_x.set(orig_x + (coords.x - start_x));
                        offset_y.set(orig_y + (coords.y - start_y));
                    }
                }
            },
            ontouchend: move |_| drag.set(MoveState::Idle),
            ontouchcancel: move |_| drag.set(MoveState::Idle),
            div {
                class: "cw-window-header",
                style: "{header_border}{header_cursor}",
                onmousedown: move |evt| {
                    if let Some(f) = &on_focus {
                        f.call(());
                    }
                    if !is_inline {
                        evt.prevent_default();
                        let coords = evt.data().client_coordinates();
                        drag.set(MoveState::Active {
                            start_x: coords.x,
                            start_y: coords.y,
                            orig_x: offset_x(),
                            orig_y: offset_y(),
                        });
                    }
                },
                ontouchstart: move |evt| {
                    if let Some(f) = &on_focus {
                        f.call(());
                    }
                    if !is_inline {
                        if let Some(t) = evt.data().touches().first() {
                            let coords = t.client_coordinates();
                            drag.set(MoveState::Active {
                                start_x: coords.x,
                                start_y: coords.y,
                                orig_x: offset_x(),
                                orig_y: offset_y(),
                            });
                        }
                    }
                },
                div {
                    style: "display:flex;align-items:center;gap:10px;flex:1 1 0%;min-width:0;",
                    if let Some(ic) = icon {
                        span {
                            style: "width:28px;height:28px;border-radius:9px;background:rgba(var(--cw-accent-rgb),0.15);\
                                    border:1px solid rgba(var(--cw-accent-border-rgb),0.32);display:flex;align-items:center;justify-content:center;flex-shrink:0;",
                            Icon { name: ic, size: 15, class: "cw-text-accent".to_string() }
                        }
                    }
                    div {
                        style: "display:flex;flex-direction:column;gap:1px;min-width:0;flex:1 1 0%;",
                        h3 {
                            class: "cw-text-sm cw-text-fg cw-truncate",
                            style: "font-weight:700;line-height:1.3;",
                            "{title}"
                        }
                        if !is_collapsed {
                            if let Some(sub) = &subtitle {
                                p {
                                    class: "cw-text-xs cw-text-muted cw-truncate",
                                    style: "line-height:1.3;",
                                    "{sub}"
                                }
                            }
                        }
                    }
                }

                div {
                    style: "display:flex;align-items:center;gap:4px;flex-shrink:0;",
                    onmousedown: move |evt| evt.stop_propagation(),
                    ontouchstart: move |evt| evt.stop_propagation(),
                    if allow_ghost {
                        button {
                            r#type: "button",
                            aria_label: "Toggle peek mode",
                            title: "Toggle peek mode",
                            class: if is_ghost { "cw-btn-accent" } else { "cw-btn-subtle" },
                            style: "width:28px;height:28px;border-radius:999px;display:flex;align-items:center;justify-content:center;cursor:pointer;",
                            onclick: move |_| ghost_mode.set(!is_ghost),
                            Icon { name: if is_ghost { IconName::EyeOff } else { IconName::Eye }, size: 13 }
                        }
                    }
                    if collapsible {
                        button {
                            r#type: "button",
                            aria_label: "{collapse_label}",
                            title: "{collapse_label}",
                            class: "cw-btn-subtle",
                            style: "width:28px;height:28px;border-radius:999px;display:flex;align-items:center;justify-content:center;cursor:pointer;",
                            onclick: move |_| collapsed.set(!is_collapsed),
                            Icon {
                                name: if is_collapsed { IconName::Plus } else { IconName::Minus },
                                size: 14,
                            }
                        }
                    }
                    button {
                        r#type: "button",
                        aria_label: "Close window",
                        title: "Close window",
                        class: "cw-btn-subtle",
                        style: "width:28px;height:28px;border-radius:999px;display:flex;align-items:center;justify-content:center;cursor:pointer;",
                        onclick: move |evt| on_close.call(evt),
                        Icon { name: IconName::X, size: 14 }
                    }
                }
            }

            if !is_collapsed {
                div {
                    style: "flex:1 1 0%;min-height:0;overflow-y:auto;padding:16px 18px;display:flex;flex-direction:column;",
                    {children}
                }
                if let Some(ft) = footer {
                    div {
                        style: "padding:11px 18px;border-top:1px solid var(--cw-border);background:var(--cw-bg-subtle);\
                                border-bottom-left-radius:22px;border-bottom-right-radius:22px;flex-shrink:0;",
                        {ft}
                    }
                }
            }
        }
    }
}
