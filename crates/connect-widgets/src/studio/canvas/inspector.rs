use dioxus::prelude::*;

use super::model::MAX_SKEW_DEG;
use crate::icons::{Icon, IconName};
use crate::inputs::{Button, ButtonVariant, ControlSize};

pub fn compute_scrubbed_value(
    orig_val: f64,
    delta_px: f64,
    step: f64,
    min: f64,
    max: f64,
    shift_fast: bool,
    alt_fine: bool,
    decimals: usize,
) -> f64 {
    let mult = if shift_fast {
        5.0
    } else if alt_fine {
        0.1
    } else {
        1.0
    };
    let raw = (orig_val + delta_px * 0.5 * step * mult).clamp(min, max);
    let factor = 10_f64.powi(decimals.min(4) as i32);
    (raw * factor).round() / factor
}

#[component]
pub fn ScrubNumberInput(
    label: String,
    value: f64,
    #[props(default = -9999.0)] min: f64,
    #[props(default = 9999.0)] max: f64,
    #[props(default = 1.0)] step: f64,
    #[props(default = 1)] decimals: usize,
    #[props(default)] suffix: Option<String>,
    #[props(default = false)] keyframed: bool,
    #[props(default = false)] disabled: bool,
    #[props(default)] on_change: Option<EventHandler<f64>>,
    #[props(default)] on_toggle_keyframe: Option<EventHandler<bool>>,
) -> Element {
    let clamped = value.clamp(min, max);
    let mut prev_prop = use_signal(|| clamped);
    let mut live_val = use_signal(|| clamped);
    let mut scrub_drag: Signal<Option<(f64, f64)>> = use_signal(|| None);

    if (*prev_prop.peek() - clamped).abs() > 1e-5 {
        prev_prop.set(clamped);
        live_val.set(clamped);
    }

    let v = live_val();
    let formatted = format!("{v:.prec$}", prec = decimals.min(4));
    let is_scrubbing = scrub_drag().is_some();

    rsx! {
        if is_scrubbing {
            div {
                style: "position:fixed;inset:0;z-index:9999;cursor:ew-resize;user-select:none;touch-action:none;",
                onmousemove: move |evt| {
                    if evt.data().held_buttons().is_empty() {
                        scrub_drag.set(None);
                        return;
                    }
                    if let Some((start_x, orig_v)) = scrub_drag() {
                        let dx = evt.data().client_coordinates().x - start_x;
                        let mods = evt.modifiers();
                        let next = compute_scrubbed_value(
                            orig_v,
                            dx,
                            step,
                            min,
                            max,
                            mods.shift(),
                            mods.alt(),
                            decimals,
                        );
                        live_val.set(next);
                        if let Some(cb) = &on_change {
                            cb.call(next);
                        }
                    }
                },
                onmouseup: move |_| scrub_drag.set(None),
            }
        }

        div {
            "data-scrubbing": "{is_scrubbing}",
            "data-disabled": "{disabled}",
            class: "cw-scrub-field",
            ontouchmove: move |evt| {
                if let (Some((start_x, orig_v)), Some(t)) = (scrub_drag(), evt.data().touches().first()) {
                    evt.prevent_default();
                    let dx = t.client_coordinates().x - start_x;
                    let next = compute_scrubbed_value(orig_v, dx, step, min, max, false, false, decimals);
                    live_val.set(next);
                    if let Some(cb) = &on_change {
                        cb.call(next);
                    }
                }
            },
            ontouchend: move |_| scrub_drag.set(None),
            ontouchcancel: move |_| scrub_drag.set(None),
            span {
                title: "Drag horizontally to scrub (Shift = 5×, Alt = 0.1×)",
                class: "cw-scrub-label",
                onmousedown: move |evt| {
                    if !disabled {
                        evt.prevent_default();
                        scrub_drag.set(Some((evt.data().client_coordinates().x, live_val())));
                    }
                },
                ontouchstart: move |evt| {
                    if !disabled {
                        if let Some(t) = evt.data().touches().first() {
                            evt.prevent_default();
                            scrub_drag.set(Some((t.client_coordinates().x, live_val())));
                        }
                    }
                },
                "{label}"
            }
            input {
                r#type: "number",
                step: "{step}",
                min: "{min}",
                max: "{max}",
                disabled: disabled,
                aria_label: "{label}",
                value: "{formatted}",
                class: "cw-scrub-input cw-mono",
                oninput: move |evt| {
                    if let Ok(parsed) = evt.value().parse::<f64>() {
                        let next = parsed.clamp(min, max);
                        live_val.set(next);
                        if let Some(cb) = &on_change {
                            cb.call(next);
                        }
                    }
                },
            }
            if let Some(suf) = suffix {
                span { class: "cw-scrub-suffix cw-mono", "{suf}" }
            }
            if let Some(kf_cb) = &on_toggle_keyframe {
                {
                    let handler = *kf_cb;
                    rsx! {
                        button {
                            r#type: "button",
                            aria_label: "Toggle keyframe for {label}",
                            title: "Insert / toggle keyframe",
                            "data-active": "{keyframed}",
                            class: "cw-scrub-kf-btn",
                            onclick: move |_| handler.call(!keyframed),
                            Icon { name: IconName::Diamond, size: 11 }
                        }
                    }
                }
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AlignAction {
    Left,
    CenterH,
    Right,
    Top,
    CenterV,
    Bottom,
}

impl AlignAction {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Left => "Left",
            Self::CenterH => "Center X",
            Self::Right => "Right",
            Self::Top => "Top",
            Self::CenterV => "Center Y",
            Self::Bottom => "Bottom",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct TransformValues {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub rotation_deg: f64,
    pub skew_x_deg: f64,
    pub skew_y_deg: f64,
    pub opacity_pct: f64,
}

impl Default for TransformValues {
    fn default() -> Self {
        Self {
            x: 100.0,
            y: 80.0,
            width: 140.0,
            height: 120.0,
            rotation_deg: 0.0,
            skew_x_deg: 0.0,
            skew_y_deg: 0.0,
            opacity_pct: 100.0,
        }
    }
}

pub fn apply_alignment_action(
    vals: TransformValues,
    action: AlignAction,
    bounds_w: f64,
    bounds_h: f64,
) -> TransformValues {
    let mut next = vals;
    match action {
        AlignAction::Left => next.x = 0.0,
        AlignAction::CenterH => next.x = ((bounds_w - vals.width) * 0.5).round(),
        AlignAction::Right => next.x = (bounds_w - vals.width).max(0.0).round(),
        AlignAction::Top => next.y = 0.0,
        AlignAction::CenterV => next.y = ((bounds_h - vals.height) * 0.5).round(),
        AlignAction::Bottom => next.y = (bounds_h - vals.height).max(0.0).round(),
    }
    next
}

#[component]
pub fn TransformInspector(
    #[props(default)] value: TransformValues,
    #[props(default = 560.0)] stage_width: f64,
    #[props(default = 315.0)] stage_height: f64,
    #[props(default = false)] lock_aspect: bool,
    #[props(default = true)] show_alignment: bool,
    #[props(default)] keyframed_props: Vec<String>,
    #[props(default)] on_change: Option<EventHandler<TransformValues>>,
    #[props(default)] on_toggle_lock_aspect: Option<EventHandler<bool>>,
    #[props(default)] on_keyframe_property: Option<EventHandler<String>>,
) -> Element {
    let mut prev_prop = use_signal(|| value);
    let mut live = use_signal(|| value);
    let mut prev_lock = use_signal(|| lock_aspect);
    let mut aspect_locked = use_signal(|| lock_aspect);

    if *prev_prop.peek() != value {
        prev_prop.set(value);
        live.set(value);
    }
    if *prev_lock.peek() != lock_aspect {
        prev_lock.set(lock_aspect);
        aspect_locked.set(lock_aspect);
    }

    let cur = live();
    let locked = aspect_locked();
    let ratio = (cur.width / cur.height.max(1.0)).max(0.05);

    let emit_vals = move |mut l: Signal<TransformValues>, next: TransformValues| {
        l.set(next);
        if let Some(cb) = &on_change {
            cb.call(next);
        }
    };

    let has_kf_cb = on_keyframe_property.is_some();
    let is_kf = |name: &str| keyframed_props.iter().any(|k| k == name);

    rsx! {
        div {
            class: "cw-inspector-card",
            if show_alignment {
                div {
                    class: "cw-stack-xs",
                    span { class: "cw-label-caps", "Quick Align to Bounds" }
                    div {
                        class: "cw-row-wrap",
                        style: "gap:6px;",
                        for act in [
                            AlignAction::Left,
                            AlignAction::CenterH,
                            AlignAction::Right,
                            AlignAction::Top,
                            AlignAction::CenterV,
                            AlignAction::Bottom,
                        ] {
                            Button {
                                key: "{act.label()}",
                                size: ControlSize::Sm,
                                variant: ButtonVariant::Standard,
                                onclick: move |_| {
                                    let next = apply_alignment_action(live(), act, stage_width, stage_height);
                                    emit_vals(live, next);
                                },
                                "{act.label()}"
                            }
                        }
                    }
                }
            }

            div {
                class: "cw-inspector-grid",
                ScrubNumberInput {
                    label: "X".to_string(),
                    value: cur.x,
                    suffix: Some("px".into()),
                    keyframed: is_kf("x"),
                    on_change: move |nx| {
                        let mut next = live();
                        next.x = nx;
                        emit_vals(live, next);
                    },
                    on_toggle_keyframe: if has_kf_cb {
                        Some(EventHandler::new(move |_| {
                            if let Some(cb) = &on_keyframe_property {
                                cb.call("x".to_string());
                            }
                        }))
                    } else {
                        None
                    },
                }
                ScrubNumberInput {
                    label: "Y".to_string(),
                    value: cur.y,
                    suffix: Some("px".into()),
                    keyframed: is_kf("y"),
                    on_change: move |ny| {
                        let mut next = live();
                        next.y = ny;
                        emit_vals(live, next);
                    },
                    on_toggle_keyframe: if has_kf_cb {
                        Some(EventHandler::new(move |_| {
                            if let Some(cb) = &on_keyframe_property {
                                cb.call("y".to_string());
                            }
                        }))
                    } else {
                        None
                    },
                }
                ScrubNumberInput {
                    label: "W".to_string(),
                    value: cur.width,
                    min: 16.0,
                    max: 4000.0,
                    suffix: Some("px".into()),
                    keyframed: is_kf("width"),
                    on_change: move |nw| {
                        let mut next = live();
                        next.width = nw;
                        if aspect_locked() {
                            next.height = ((nw / ratio) * 10.0).round() / 10.0;
                        }
                        emit_vals(live, next);
                    },
                    on_toggle_keyframe: if has_kf_cb {
                        Some(EventHandler::new(move |_| {
                            if let Some(cb) = &on_keyframe_property {
                                cb.call("width".to_string());
                            }
                        }))
                    } else {
                        None
                    },
                }
                div {
                    class: "cw-row",
                    style: "gap:6px;",
                    div {
                        class: "cw-flex-1",
                        ScrubNumberInput {
                            label: "H".to_string(),
                            value: cur.height,
                            min: 16.0,
                            max: 4000.0,
                            suffix: Some("px".into()),
                            keyframed: is_kf("height"),
                            on_change: move |nh| {
                                let mut next = live();
                                next.height = nh;
                                if aspect_locked() {
                                    next.width = ((nh * ratio) * 10.0).round() / 10.0;
                                }
                                emit_vals(live, next);
                            },
                            on_toggle_keyframe: if has_kf_cb {
                                Some(EventHandler::new(move |_| {
                                    if let Some(cb) = &on_keyframe_property {
                                        cb.call("height".to_string());
                                    }
                                }))
                            } else {
                                None
                            },
                        }
                    }
                    button {
                        r#type: "button",
                        aria_label: "Lock aspect ratio",
                        title: "Lock W / H aspect ratio",
                        "data-active": "{locked}",
                        class: "cw-aspect-btn",
                        onclick: move |_| {
                            let next_l = !aspect_locked();
                            aspect_locked.set(next_l);
                            if let Some(cb) = &on_toggle_lock_aspect {
                                cb.call(next_l);
                            }
                        },
                        Icon { name: if locked { IconName::Lock } else { IconName::Unlock }, size: 13 }
                    }
                }
                ScrubNumberInput {
                    label: "Rot".to_string(),
                    value: cur.rotation_deg,
                    min: -360.0,
                    max: 360.0,
                    suffix: Some("°".into()),
                    keyframed: is_kf("rotation"),
                    on_change: move |nr| {
                        let mut next = live();
                        next.rotation_deg = nr;
                        emit_vals(live, next);
                    },
                    on_toggle_keyframe: if has_kf_cb {
                        Some(EventHandler::new(move |_| {
                            if let Some(cb) = &on_keyframe_property {
                                cb.call("rotation".to_string());
                            }
                        }))
                    } else {
                        None
                    },
                }
                ScrubNumberInput {
                    label: "Skew X".to_string(),
                    value: cur.skew_x_deg,
                    min: -MAX_SKEW_DEG,
                    max: MAX_SKEW_DEG,
                    suffix: Some("°".into()),
                    keyframed: is_kf("skew_x"),
                    on_change: move |nsx| {
                        let mut next = live();
                        next.skew_x_deg = nsx;
                        emit_vals(live, next);
                    },
                    on_toggle_keyframe: if has_kf_cb {
                        Some(EventHandler::new(move |_| {
                            if let Some(cb) = &on_keyframe_property {
                                cb.call("skew_x".to_string());
                            }
                        }))
                    } else {
                        None
                    },
                }
                ScrubNumberInput {
                    label: "Skew Y".to_string(),
                    value: cur.skew_y_deg,
                    min: -MAX_SKEW_DEG,
                    max: MAX_SKEW_DEG,
                    suffix: Some("°".into()),
                    keyframed: is_kf("skew_y"),
                    on_change: move |nsy| {
                        let mut next = live();
                        next.skew_y_deg = nsy;
                        emit_vals(live, next);
                    },
                    on_toggle_keyframe: if has_kf_cb {
                        Some(EventHandler::new(move |_| {
                            if let Some(cb) = &on_keyframe_property {
                                cb.call("skew_y".to_string());
                            }
                        }))
                    } else {
                        None
                    },
                }
                ScrubNumberInput {
                    label: "Alpha".to_string(),
                    value: cur.opacity_pct,
                    min: 5.0,
                    max: 100.0,
                    decimals: 0,
                    suffix: Some("%".into()),
                    keyframed: is_kf("opacity"),
                    on_change: move |na| {
                        let mut next = live();
                        next.opacity_pct = na;
                        emit_vals(live, next);
                    },
                    on_toggle_keyframe: if has_kf_cb {
                        Some(EventHandler::new(move |_| {
                            if let Some(cb) = &on_keyframe_property {
                                cb.call("opacity".to_string());
                            }
                        }))
                    } else {
                        None
                    },
                }
            }
        }
    }
}
