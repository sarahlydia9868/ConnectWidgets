use dioxus::prelude::*;

use super::model::{AlignmentGuide, CanvasItem, GuideAxis};
use crate::inputs::{Button, ButtonVariant, ControlSize};

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct MarqueeBox {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

pub fn normalize_marquee_rect(x0: f64, y0: f64, x1: f64, y1: f64) -> MarqueeBox {
    MarqueeBox {
        x: x0.min(x1),
        y: y0.min(y1),
        width: (x1 - x0).abs(),
        height: (y1 - y0).abs(),
    }
}

pub fn items_intersecting_marquee(items: &[CanvasItem], rect: MarqueeBox) -> Vec<String> {
    if rect.width < 2.0 && rect.height < 2.0 {
        return Vec::new();
    }
    let rx2 = rect.x + rect.width;
    let ry2 = rect.y + rect.height;
    items
        .iter()
        .filter(|it| {
            it.visible
                && !it.locked
                && it.x < rx2
                && (it.x + it.width) > rect.x
                && it.y < ry2
                && (it.y + it.height) > rect.y
        })
        .map(|it| it.id.clone())
        .collect()
}

#[derive(Clone, PartialEq, Debug)]
pub struct CustomCanvasGuide {
    pub id: String,
    pub axis: GuideAxis,
    pub position: f64,
}

impl CustomCanvasGuide {
    pub fn new(id: impl Into<String>, axis: GuideAxis, position: f64) -> Self {
        Self {
            id: id.into(),
            axis,
            position,
        }
    }
}

pub fn compute_ruler_ticks(length_px: f64, major_step: f64) -> Vec<(f64, Option<i32>)> {
    let step = major_step.max(40.0);
    let minor = step * 0.25;
    let mut out = Vec::new();
    let mut pos = 0.0;
    let mut idx = 0_usize;
    while pos <= length_px + 0.5 {
        let lbl = if idx % 4 == 0 {
            Some(pos.round() as i32)
        } else {
            None
        };
        out.push((pos, lbl));
        pos += minor;
        idx += 1;
    }
    out
}

#[component]
pub fn CanvasRuler(
    axis: GuideAxis,
    length_px: f64,
    #[props(default)] on_add_guide: Option<EventHandler<f64>>,
) -> Element {
    let mut ruler_el: Signal<Option<std::rc::Rc<MountedData>>> = use_signal(|| None);
    let ticks = compute_ruler_ticks(length_px, 100.0);
    let is_horiz = axis == GuideAxis::Horizontal;

    rsx! {
        div {
            aria_label: if is_horiz { "Horizontal pixel ruler" } else { "Vertical pixel ruler" },
            title: "Click ruler to drop a reference guide line onto the stage",
            "data-axis": if is_horiz { "h" } else { "v" },
            class: "cw-canvas-ruler",
            onmounted: move |evt| ruler_el.set(Some(evt.data())),
            onmousedown: move |evt| {
                evt.stop_propagation();
                let c = evt.data().client_coordinates();
                let cb = on_add_guide;
                spawn(async move {
                    if let Some(el) = ruler_el() {
                        if let Ok(r) = el.get_client_rect().await {
                            let pos = if is_horiz {
                                c.x - r.origin.x
                            } else {
                                c.y - r.origin.y
                            };
                            if let Some(handler) = &cb {
                                handler.call(pos.clamp(0.0, length_px));
                            }
                        }
                    }
                });
            },
            ontouchstart: move |evt| {
                if let Some(t) = evt.data().touches().first() {
                    evt.stop_propagation();
                    evt.prevent_default();
                    let c = t.client_coordinates();
                    let cb = on_add_guide;
                    spawn(async move {
                        if let Some(el) = ruler_el() {
                            if let Ok(r) = el.get_client_rect().await {
                                let pos = if is_horiz {
                                    c.x - r.origin.x
                                } else {
                                    c.y - r.origin.y
                                };
                                if let Some(handler) = &cb {
                                    handler.call(pos.clamp(0.0, length_px));
                                }
                            }
                        }
                    });
                }
            },
            for (ti, (pos, lbl)) in ticks.into_iter().enumerate() {
                span {
                    key: "tk-{ti}",
                    class: if lbl.is_some() { "cw-ruler-tick-major" } else { "cw-ruler-tick-minor" },
                    style: if is_horiz {
                        format!("left:{pos:.1}px;")
                    } else {
                        format!("top:{pos:.1}px;")
                    },
                    if let Some(v) = lbl {
                        span { class: "cw-ruler-label cw-mono", "{v}" }
                    }
                }
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct MotionPathPoint {
    pub x: f64,
    pub y: f64,
    pub ctrl_dx: f64,
    pub ctrl_dy: f64,
}

impl MotionPathPoint {
    pub const fn new(x: f64, y: f64, ctrl_dx: f64, ctrl_dy: f64) -> Self {
        Self {
            x,
            y,
            ctrl_dx,
            ctrl_dy,
        }
    }
}

pub fn build_motion_path_svg(points: &[MotionPathPoint]) -> String {
    if points.is_empty() {
        return String::new();
    }
    let mut d = format!("M {:.1} {:.1}", points[0].x, points[0].y);
    for pair in points.windows(2) {
        let a = pair[0];
        let b = pair[1];
        let c1x = a.x + a.ctrl_dx;
        let c1y = a.y + a.ctrl_dy;
        let c2x = b.x - b.ctrl_dx;
        let c2y = b.y - b.ctrl_dy;
        d.push_str(&format!(
            " C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1}",
            c1x, c1y, c2x, c2y, b.x, b.y
        ));
    }
    d
}

#[component]
pub fn MotionPathOverlay(
    stage_width: f64,
    stage_height: f64,
    points: Vec<MotionPathPoint>,
) -> Element {
    if points.len() < 2 {
        return rsx! {};
    }
    let path_d = build_motion_path_svg(&points);

    rsx! {
        svg {
            "aria-label": "Stage motion trajectory path",
            class: "cw-motion-path-svg",
            view_box: "0 0 {stage_width:.1} {stage_height:.1}",
            path {
                d: "{path_d}",
                fill: "none",
                stroke: "var(--cw-accent-primary)",
                stroke_width: "2",
                stroke_dasharray: "6 4",
            }
            for (pi, pt) in points.iter().enumerate() {
                line {
                    key: "tan-{pi}",
                    x1: "{pt.x:.1}",
                    y1: "{pt.y:.1}",
                    x2: "{pt.x + pt.ctrl_dx:.1}",
                    y2: "{pt.y + pt.ctrl_dy:.1}",
                    stroke: "rgba(255,255,255,0.45)",
                    stroke_width: "1.2",
                }
                circle {
                    key: "kf-{pi}",
                    cx: "{pt.x:.1}",
                    cy: "{pt.y:.1}",
                    r: "4.5",
                    fill: "var(--cw-accent-primary)",
                    stroke: "#ffffff",
                    stroke_width: "1.8",
                }
                circle {
                    key: "ct-{pi}",
                    cx: "{pt.x + pt.ctrl_dx:.1}",
                    cy: "{pt.y + pt.ctrl_dy:.1}",
                    r: "3",
                    fill: "#ffffff",
                }
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct OnionSkinRange {
    pub enabled: bool,
    pub past_frames: u8,
    pub future_frames: u8,
    pub falloff_pct: u8,
}

impl Default for OnionSkinRange {
    fn default() -> Self {
        Self {
            enabled: true,
            past_frames: 2,
            future_frames: 2,
            falloff_pct: 35,
        }
    }
}

#[component]
pub fn OnionSkinRangeBar(
    #[props(default)] value: OnionSkinRange,
    #[props(default)] on_change: Option<EventHandler<OnionSkinRange>>,
) -> Element {
    let live = use_signal(|| value);
    let cur = live();

    let update = move |mut l: Signal<OnionSkinRange>, next: OnionSkinRange| {
        l.set(next);
        if let Some(cb) = &on_change {
            cb.call(next);
        }
    };

    rsx! {
        div {
            class: "cw-onion-bar cw-row-between",
            div {
                class: "cw-row-wrap",
                style: "gap:10px;",
                Button {
                    size: ControlSize::Sm,
                    variant: if cur.enabled { ButtonVariant::Accent } else { ButtonVariant::Standard },
                    onclick: move |_| {
                        let mut next = live();
                        next.enabled = !next.enabled;
                        update(live, next);
                    },
                    "Onion Skin"
                }
                div {
                    class: "cw-row",
                    style: "gap:5px;",
                    span { class: "cw-text-xs cw-text-muted", "Past" }
                    for n in [1_u8, 2, 3, 4] {
                        button {
                            key: "p-{n}",
                            r#type: "button",
                            class: if cur.past_frames == n { "cw-onion-chip cw-onion-past" } else { "cw-onion-chip" },
                            onclick: move |_| {
                                let mut next = live();
                                next.past_frames = n;
                                update(live, next);
                            },
                            "-{n}f"
                        }
                    }
                }
                div {
                    class: "cw-row",
                    style: "gap:5px;",
                    span { class: "cw-text-xs cw-text-muted", "Next" }
                    for n in [1_u8, 2, 3, 4] {
                        button {
                            key: "n-{n}",
                            r#type: "button",
                            class: if cur.future_frames == n { "cw-onion-chip cw-onion-next" } else { "cw-onion-chip" },
                            onclick: move |_| {
                                let mut next = live();
                                next.future_frames = n;
                                update(live, next);
                            },
                            "+{n}f"
                        }
                    }
                }
            }
            div {
                class: "cw-row",
                style: "gap:8px;",
                span { class: "cw-text-xs cw-text-muted", "Opacity" }
                input {
                    r#type: "range",
                    min: "10",
                    max: "80",
                    value: "{cur.falloff_pct}",
                    aria_label: "Onion skin opacity falloff",
                    class: "cw-range",
                    style: "width:90px;",
                    oninput: move |evt| {
                        if let Ok(v) = evt.value().parse::<u8>() {
                            let mut next = live();
                            next.falloff_pct = v.clamp(10, 80);
                            update(live, next);
                        }
                    },
                }
                span { class: "cw-mono cw-text-xs cw-text-fg", "{cur.falloff_pct}%" }
            }
        }
    }
}

#[component]
pub(crate) fn StageGuidesLayer(
    active_guides: Vec<AlignmentGuide>,
    custom_guides: Vec<CustomCanvasGuide>,
    marquee: Option<MarqueeBox>,
    on_remove_custom_guide: EventHandler<String>,
) -> Element {
    rsx! {
        for (gi, g) in active_guides.iter().enumerate() {
            match g.axis {
                GuideAxis::Vertical => rsx! {
                    div {
                        key: "gv-{gi}",
                        class: "cw-canvas-guide-v",
                        style: "left:{g.position:.1}px;",
                    }
                },
                GuideAxis::Horizontal => rsx! {
                    div {
                        key: "gh-{gi}",
                        class: "cw-canvas-guide-h",
                        style: "top:{g.position:.1}px;",
                    }
                },
            }
        }
        for cg in custom_guides {
            {
                let (cid, key_id) = (cg.id.clone(), cg.id.clone());
                match cg.axis {
                    GuideAxis::Vertical => rsx! {
                        div {
                            key: "cgv-{key_id}",
                            title: "Double-click to remove custom guide",
                            class: "cw-canvas-custom-guide-v",
                            style: "left:{cg.position:.1}px;",
                            onmousedown: move |evt| evt.stop_propagation(),
                            ondoubleclick: move |evt| {
                                evt.stop_propagation();
                                on_remove_custom_guide.call(cid.clone());
                            },
                        }
                    },
                    GuideAxis::Horizontal => rsx! {
                        div {
                            key: "cgh-{key_id}",
                            title: "Double-click to remove custom guide",
                            class: "cw-canvas-custom-guide-h",
                            style: "top:{cg.position:.1}px;",
                            onmousedown: move |evt| evt.stop_propagation(),
                            ondoubleclick: move |evt| {
                                evt.stop_propagation();
                                on_remove_custom_guide.call(cid.clone());
                            },
                        }
                    },
                }
            }
        }
        if let Some(m) = marquee {
            div {
                aria_label: "Marquee selection box",
                class: "cw-marquee-box",
                style: "left:{m.x:.1}px;top:{m.y:.1}px;width:{m.width:.1}px;height:{m.height:.1}px;",
            }
        }
    }
}
