use std::rc::Rc;

use dioxus::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum SplitDirection {
    #[default]
    Horizontal,
    Vertical,
}

pub fn compute_split_ratio(
    coord: f64,
    origin: f64,
    span: f64,
    min_ratio: f64,
    max_ratio: f64,
) -> f64 {
    let lo = min_ratio.clamp(0.1, 0.9);
    let hi = max_ratio.clamp(lo, 0.9);
    if span <= 1.0 {
        return ((lo + hi) * 0.5).clamp(lo, hi);
    }
    ((coord - origin) / span).clamp(lo, hi)
}

#[component]
pub fn ResizableSplitPane(
    first: Element,
    second: Element,
    #[props(default)] direction: SplitDirection,
    #[props(default = 0.42)] default_ratio: f64,
    #[props(default = 0.18)] min_ratio: f64,
    #[props(default = 0.82)] max_ratio: f64,
    #[props(default = 240)] min_height_px: u32,
    #[props(default)] class: String,
) -> Element {
    let lo = min_ratio.clamp(0.1, 0.9);
    let hi = max_ratio.clamp(lo, 0.9);
    let init = default_ratio.clamp(lo, hi);

    let mut ratio = use_signal(|| init);
    let mut container_el: Signal<Option<Rc<MountedData>>> = use_signal(|| None);
    let mut active_bounds: Signal<Option<(f64, f64)>> = use_signal(|| None);

    let is_horiz = direction == SplitDirection::Horizontal;
    let is_dragging = active_bounds().is_some();
    let pct = (ratio() * 100.0).clamp(lo * 100.0, hi * 100.0);
    let shield_cursor = if is_horiz { "col-resize" } else { "row-resize" };

    let container_style = if is_horiz {
        format!(
            "border-radius:18px;display:flex;flex-direction:row;min-height:{min_height_px}px;overflow:hidden;"
        )
    } else {
        format!(
            "border-radius:18px;display:flex;flex-direction:column;height:{min_height_px}px;overflow:hidden;"
        )
    };

    let first_style = if is_horiz {
        format!("flex:0 0 calc({pct:.2}% - 5px);min-width:0;overflow:auto;padding:16px;")
    } else {
        format!("flex:0 0 calc({pct:.2}% - 5px);min-height:0;overflow:auto;padding:16px;")
    };

    let divider_style = if is_horiz {
        "width:10px;cursor:col-resize;display:flex;align-items:center;justify-content:center;\
         background:var(--cw-bg-subtle);border-left:1px solid var(--cw-border);\
         border-right:1px solid var(--cw-border);flex-shrink:0;user-select:none;touch-action:none;"
    } else {
        "height:10px;cursor:row-resize;display:flex;align-items:center;justify-content:center;\
         background:var(--cw-bg-subtle);border-top:1px solid var(--cw-border);\
         border-bottom:1px solid var(--cw-border);flex-shrink:0;user-select:none;touch-action:none;"
    };

    let grip_bg = if is_dragging {
        "var(--cw-accent-primary)"
    } else {
        "var(--cw-border-strong)"
    };
    let grip_style = if is_horiz {
        format!("width:3px;height:28px;border-radius:999px;background:{grip_bg};transition:background-color 0.15s ease;")
    } else {
        format!("width:28px;height:3px;border-radius:999px;background:{grip_bg};transition:background-color 0.15s ease;")
    };

    rsx! {
        if is_dragging {
            div {
                style: "position:fixed;inset:0;z-index:9999;cursor:{shield_cursor};user-select:none;touch-action:none;",
                onmousemove: move |evt| {
                    if evt.data().held_buttons().is_empty() {
                        active_bounds.set(None);
                        return;
                    }
                    if let Some((origin, span)) = active_bounds() {
                        let coords = evt.data().client_coordinates();
                        let c = if is_horiz { coords.x } else { coords.y };
                        ratio.set(compute_split_ratio(c, origin, span, lo, hi));
                    }
                },
                onmouseup: move |_| active_bounds.set(None),
            }
        }

        div {
            "data-dir": if is_horiz { "horizontal" } else { "vertical" },
            class: "cw-card cw-w-full cw-split-pane {class}",
            style: "{container_style}",
            onmounted: move |evt| container_el.set(Some(evt.data())),
            ontouchmove: move |evt| {
                if let Some((origin, span)) = active_bounds() {
                    if let Some(t) = evt.data().touches().first() {
                        let coords = t.client_coordinates();
                        let c = if is_horiz { coords.x } else { coords.y };
                        ratio.set(compute_split_ratio(c, origin, span, lo, hi));
                    }
                }
            },
            ontouchend: move |_| {
                if active_bounds().is_some() {
                    active_bounds.set(None);
                }
            },
            ontouchcancel: move |_| {
                if active_bounds().is_some() {
                    active_bounds.set(None);
                }
            },
            div {
                class: "cw-split-first",
                style: "{first_style}",
                {first}
            }
            div {
                role: "separator",
                aria_label: "Resize split pane",
                aria_orientation: if is_horiz { "vertical" } else { "horizontal" },
                title: "Drag to resize (double-click to reset)",
                class: "cw-split-divider",
                style: "{divider_style}",
                ondoubleclick: move |_| ratio.set(init),
                onmousedown: move |evt| {
                    evt.prevent_default();
                    spawn(async move {
                        if let Some(el) = container_el() {
                            if let Ok(rect) = el.get_client_rect().await {
                                let bounds = if is_horiz {
                                    (rect.origin.x, rect.size.width)
                                } else {
                                    (rect.origin.y, rect.size.height)
                                };
                                active_bounds.set(Some(bounds));
                            }
                        }
                    });
                },
                ontouchstart: move |_| {
                    spawn(async move {
                        if let Some(el) = container_el() {
                            if let Ok(rect) = el.get_client_rect().await {
                                let bounds = if is_horiz {
                                    (rect.origin.x, rect.size.width)
                                } else {
                                    (rect.origin.y, rect.size.height)
                                };
                                active_bounds.set(Some(bounds));
                            }
                        }
                    });
                },
                span { style: "{grip_style}" }
            }
            div {
                class: "cw-split-second",
                style: "flex:1 1 0%;min-width:0;min-height:0;overflow:auto;padding:16px;",
                {second}
            }
        }
    }
}
