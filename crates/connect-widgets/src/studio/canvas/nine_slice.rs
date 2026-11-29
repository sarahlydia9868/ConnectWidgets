use std::rc::Rc;

use dioxus::prelude::*;

use crate::inputs::Slider;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct NineSliceInsets {
    pub left_pct: f64,
    pub right_pct: f64,
    pub top_pct: f64,
    pub bottom_pct: f64,
}

impl Default for NineSliceInsets {
    fn default() -> Self {
        Self {
            left_pct: 24.0,
            right_pct: 24.0,
            top_pct: 24.0,
            bottom_pct: 24.0,
        }
    }
}

/// Clamps 9-slice percentage insets so opposing edges never cross (`min 8%` center span).
pub fn clamp_nine_slice_insets(insets: NineSliceInsets) -> NineSliceInsets {
    let left = insets.left_pct.clamp(5.0, 45.0);
    let right = insets.right_pct.clamp(5.0, (92.0 - left).min(45.0));
    let top = insets.top_pct.clamp(5.0, 45.0);
    let bottom = insets.bottom_pct.clamp(5.0, (92.0 - top).min(45.0));
    NineSliceInsets {
        left_pct: (left * 10.0).round() / 10.0,
        right_pct: (right * 10.0).round() / 10.0,
        top_pct: (top * 10.0).round() / 10.0,
        bottom_pct: (bottom * 10.0).round() / 10.0,
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SliceEdge {
    Left,
    Right,
    Top,
    Bottom,
}

#[component]
pub fn NineSliceEditor(
    #[props(default)] value: NineSliceInsets,
    #[props(default)] on_change: Option<EventHandler<NineSliceInsets>>,
) -> Element {
    let clamped_init = clamp_nine_slice_insets(value);
    let mut prev_prop = use_signal(|| value);
    let mut live = use_signal(|| clamped_init);
    let mut preview_w = use_signal(|| 240.0_f64);
    let mut box_el: Signal<Option<Rc<MountedData>>> = use_signal(|| None);
    let mut drag: Signal<Option<(SliceEdge, f64, f64, f64, f64)>> = use_signal(|| None);

    if *prev_prop.peek() != value {
        prev_prop.set(value);
        live.set(clamp_nine_slice_insets(value));
    }

    let emit = move |mut sig: Signal<NineSliceInsets>, next: NineSliceInsets| {
        let safe = clamp_nine_slice_insets(next);
        sig.set(safe);
        if let Some(cb) = &on_change {
            cb.call(safe);
        }
    };

    let ins = live();
    let r_pos = 100.0 - ins.right_pct;
    let b_pos = 100.0 - ins.bottom_pct;
    let corner_px = ((ins.left_pct * 0.72).round() as i32).max(8);

    rsx! {
        if drag().is_some() {
            div {
                style: "position:fixed;inset:0;z-index:9999;cursor:var(--cw-cursor-grabbing);user-select:none;touch-action:none;",
                onmousemove: move |evt| {
                    if evt.data().held_buttons().is_empty() {
                        drag.set(None);
                        return;
                    }
                    if let Some((edge, ox, oy, w, h)) = drag() {
                        let c = evt.data().client_coordinates();
                        let mut next = live();
                        match edge {
                            SliceEdge::Left => next.left_pct = ((c.x - ox) / w.max(1.0)) * 100.0,
                            SliceEdge::Right => next.right_pct = (1.0 - (c.x - ox) / w.max(1.0)) * 100.0,
                            SliceEdge::Top => next.top_pct = ((c.y - oy) / h.max(1.0)) * 100.0,
                            SliceEdge::Bottom => next.bottom_pct = (1.0 - (c.y - oy) / h.max(1.0)) * 100.0,
                        }
                        emit(live, next);
                    }
                },
                onmouseup: move |_| drag.set(None),
            }
        }

        div {
            class: "cw-nineslice-card",
            div {
                class: "cw-grid-2",
                div {
                    class: "cw-stack-xs",
                    span { class: "cw-label-caps", "9-Slice Border Guides (Drag Cyan Lines)" }
                    div {
                        aria_label: "9-slice border guide viewport",
                        class: "cw-nineslice-stage",
                        style: "touch-action:none;",
                        onmounted: move |evt| box_el.set(Some(evt.data())),
                        ontouchmove: move |evt| {
                            if let (Some((edge, ox, oy, w, h)), Some(t)) = (drag(), evt.data().touches().first()) {
                                evt.prevent_default();
                                let c = t.client_coordinates();
                                let mut next = live();
                                match edge {
                                    SliceEdge::Left => next.left_pct = ((c.x - ox) / w.max(1.0)) * 100.0,
                                    SliceEdge::Right => next.right_pct = (1.0 - (c.x - ox) / w.max(1.0)) * 100.0,
                                    SliceEdge::Top => next.top_pct = ((c.y - oy) / h.max(1.0)) * 100.0,
                                    SliceEdge::Bottom => next.bottom_pct = (1.0 - (c.y - oy) / h.max(1.0)) * 100.0,
                                }
                                emit(live, next);
                            }
                        },
                        ontouchend: move |_| drag.set(None),
                        ontouchcancel: move |_| drag.set(None),
                        div {
                            class: "cw-nineslice-sprite",
                            span { class: "cw-mono cw-text-xs cw-text-muted", "Center Stretch" }
                        }
                        for (edge, cls, style_pos, lbl) in [
                            (SliceEdge::Left, "cw-ns-line-v", format!("left:{:.1}%;", ins.left_pct), "Slice left"),
                            (SliceEdge::Right, "cw-ns-line-v", format!("left:{r_pos:.1}%;"), "Slice right"),
                            (SliceEdge::Top, "cw-ns-line-h", format!("top:{:.1}%;", ins.top_pct), "Slice top"),
                            (SliceEdge::Bottom, "cw-ns-line-h", format!("top:{b_pos:.1}%;"), "Slice bottom"),
                        ] {
                            div {
                                key: "{lbl}",
                                role: "separator",
                                aria_label: "{lbl}",
                                class: "{cls}",
                                style: "{style_pos}touch-action:none;",
                                onmousedown: move |evt| {
                                    evt.prevent_default();
                                    spawn(async move {
                                        if let Some(el) = box_el() {
                                            if let Ok(r) = el.get_client_rect().await {
                                                drag.set(Some((
                                                    edge,
                                                    r.origin.x,
                                                    r.origin.y,
                                                    r.size.width.max(1.0),
                                                    r.size.height.max(1.0),
                                                )));
                                            }
                                        }
                                    });
                                },
                                ontouchstart: move |evt| {
                                    evt.stop_propagation();
                                    evt.prevent_default();
                                    spawn(async move {
                                        if let Some(el) = box_el() {
                                            if let Ok(r) = el.get_client_rect().await {
                                                drag.set(Some((
                                                    edge,
                                                    r.origin.x,
                                                    r.origin.y,
                                                    r.size.width.max(1.0),
                                                    r.size.height.max(1.0),
                                                )));
                                            }
                                        }
                                    });
                                },
                            }
                        }
                    }
                }

                div {
                    class: "cw-stack-md",
                    div {
                        class: "cw-row-between cw-mono cw-text-xs cw-text-muted",
                        span { "L:{ins.left_pct:.0}% R:{ins.right_pct:.0}% T:{ins.top_pct:.0}% B:{ins.bottom_pct:.0}%" }
                    }
                    Slider {
                        label: Some("Scaled UI Frame Width".to_string()),
                        value_label: Some(format!("{:.0} px", preview_w())),
                        min: 130.0,
                        max: 320.0,
                        value: preview_w(),
                        on_change: move |w| preview_w.set(w),
                    }
                    div {
                        style: "min-height:110px;display:flex;align-items:center;justify-content:center;padding:12px;\
                                border-radius:14px;background:var(--cw-bg-app);border:1px solid var(--cw-border);",
                        div {
                            style: "width:{preview_w():.0}px;max-width:100%;height:74px;border-radius:{corner_px}px;\
                                    border:2px solid var(--cw-accent-primary);background:rgba(var(--cw-accent-rgb),0.16);\
                                    box-shadow:inset 0 0 0 4px rgba(255,255,255,0.12);display:flex;align-items:center;justify-content:center;",
                            span { class: "cw-mono cw-text-xs cw-text-fg", "Crisp {corner_px}px Corners" }
                        }
                    }
                }
            }
        }
    }
}
