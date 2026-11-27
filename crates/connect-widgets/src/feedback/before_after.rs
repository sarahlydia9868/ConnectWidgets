use std::rc::Rc;

use dioxus::prelude::*;

use crate::icons::{Icon, IconName};

#[component]
pub fn BeforeAfterSlider(
    #[props(default = 50.0)] split_pct: f64,
    #[props(default = "Before".to_string())] before_label: String,
    #[props(default = "After".to_string())] after_label: String,
    #[props(default = 220.0)] height_px: f64,
    #[props(default)] on_change: Option<EventHandler<f64>>,
    before_slot: Element,
    after_slot: Element,
) -> Element {
    let clamped_prop = split_pct.clamp(2.0, 98.0);
    let mut prev_prop = use_signal(|| clamped_prop);
    let mut live_pct = use_signal(|| clamped_prop);
    let mut frame_el: Signal<Option<Rc<MountedData>>> = use_signal(|| None);
    let mut drag_bounds: Signal<Option<(f64, f64)>> = use_signal(|| None);

    if (*prev_prop.peek() - clamped_prop).abs() > 0.05 {
        prev_prop.set(clamped_prop);
        live_pct.set(clamped_prop);
    }

    let emit = move |mut sig: Signal<f64>, next: f64| {
        let safe = next.clamp(2.0, 98.0);
        sig.set(safe);
        if let Some(cb) = &on_change {
            cb.call(safe);
        }
    };

    let pct = live_pct();
    let clip_right = (100.0 - pct).clamp(0.0, 100.0);
    let safe_h = height_px.max(120.0);

    rsx! {
        if drag_bounds().is_some() {
            div {
                style: "position:fixed;inset:0;z-index:9999;cursor:ew-resize;user-select:none;touch-action:none;",
                onmousemove: move |evt| {
                    if evt.data().held_buttons().is_empty() {
                        drag_bounds.set(None);
                        return;
                    }
                    if let Some((ox, w)) = drag_bounds() {
                        let cx = evt.data().client_coordinates().x;
                        emit(live_pct, ((cx - ox) / w.max(1.0)) * 100.0);
                    }
                },
                onmouseup: move |_| drag_bounds.set(None),
                ontouchmove: move |evt| {
                    if let (Some((ox, w)), Some(t)) = (drag_bounds(), evt.data().touches().first()) {
                        let cx = t.client_coordinates().x;
                        emit(live_pct, ((cx - ox) / w.max(1.0)) * 100.0);
                    }
                },
                ontouchend: move |_| drag_bounds.set(None),
                ontouchcancel: move |_| drag_bounds.set(None),
            }
        }

        div {
            role: "slider",
            tabindex: "0",
            aria_label: "Before and after visual comparison",
            aria_valuemin: "2",
            aria_valuemax: "98",
            aria_valuenow: "{pct:.0}",
            class: "cw-before-after",
            style: "height:{safe_h:.0}px;",
            onmounted: move |evt| frame_el.set(Some(evt.data())),
            onmousedown: move |evt| {
                evt.prevent_default();
                let cx = evt.data().client_coordinates().x;
                spawn(async move {
                    if let Some(el) = frame_el() {
                        if let Ok(r) = el.get_client_rect().await {
                            let w = r.size.width.max(1.0);
                            emit(live_pct, ((cx - r.origin.x) / w) * 100.0);
                            drag_bounds.set(Some((r.origin.x, w)));
                        }
                    }
                });
            },
            ontouchstart: move |evt| {
                if let Some(t) = evt.data().touches().first() {
                    let cx = t.client_coordinates().x;
                    spawn(async move {
                        if let Some(el) = frame_el() {
                            if let Ok(r) = el.get_client_rect().await {
                                let w = r.size.width.max(1.0);
                                emit(live_pct, ((cx - r.origin.x) / w) * 100.0);
                                drag_bounds.set(Some((r.origin.x, w)));
                            }
                        }
                    });
                }
            },
            onkeydown: move |evt| {
                let step = if evt.modifiers().shift() { 10.0 } else { 2.5 };
                match evt.key() {
                    Key::ArrowLeft => {
                        evt.prevent_default();
                        emit(live_pct, live_pct() - step);
                    }
                    Key::ArrowRight => {
                        evt.prevent_default();
                        emit(live_pct, live_pct() + step);
                    }
                    _ => {}
                }
            },

            div {
                class: "cw-ba-layer",
                {after_slot}
            }

            div {
                class: "cw-ba-layer",
                style: "clip-path:inset(0 {clip_right:.2}% 0 0);",
                {before_slot}
            }

            span {
                class: "cw-ba-badge cw-flyout",
                style: "left:12px;top:12px;",
                "{before_label}"
            }
            span {
                class: "cw-ba-badge cw-flyout",
                style: "right:12px;top:12px;",
                "{after_label}"
            }

            div {
                aria_hidden: "true",
                class: "cw-ba-divider",
                style: "left:{pct:.2}%;",
                div {
                    class: "cw-ba-knob cw-flyout",
                    Icon { name: IconName::ChevronLeft, size: 13 }
                    Icon { name: IconName::ChevronRight, size: 13 }
                }
            }
        }
    }
}
