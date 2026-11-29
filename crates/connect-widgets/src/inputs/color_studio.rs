use std::rc::Rc;

use dioxus::prelude::*;

use crate::overlays::AnchoredFlyout;
use crate::theme::normalize_hex_with_fallback;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ColorReadoutMode {
    #[default]
    Hex,
    Rgba,
    Hsla,
}

impl ColorReadoutMode {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Hex => "HEX",
            Self::Rgba => "RGBA",
            Self::Hsla => "HSLA",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct HsvaColor {
    pub h: f64,
    pub s: f64,
    pub v: f64,
    pub a: f64,
}

impl Default for HsvaColor {
    fn default() -> Self {
        Self::from_hex("#38bdf8", 1.0)
    }
}

impl HsvaColor {
    pub fn new(h: f64, s: f64, v: f64, a: f64) -> Self {
        Self {
            h: h.rem_euclid(360.0),
            s: s.clamp(0.0, 1.0),
            v: v.clamp(0.0, 1.0),
            a: a.clamp(0.0, 1.0),
        }
    }

    pub fn from_rgba_u8(r: u8, g: u8, b: u8, a: f64) -> Self {
        let rf = f64::from(r) / 255.0;
        let gf = f64::from(g) / 255.0;
        let bf = f64::from(b) / 255.0;
        let max = rf.max(gf).max(bf);
        let min = rf.min(gf).min(bf);
        let delta = max - min;
        let h = if delta <= 1e-6 {
            0.0
        } else if (max - rf).abs() <= 1e-6 {
            60.0 * (((gf - bf) / delta).rem_euclid(6.0))
        } else if (max - gf).abs() <= 1e-6 {
            60.0 * (((bf - rf) / delta) + 2.0)
        } else {
            60.0 * (((rf - gf) / delta) + 4.0)
        };
        let s = if max <= 1e-6 { 0.0 } else { delta / max };
        Self::new(h, s, max, a)
    }

    pub fn from_hex(hex: &str, alpha: f64) -> Self {
        let norm = normalize_hex_with_fallback(hex, "#38bdf8");
        let body = &norm[1..];
        let r = u8::from_str_radix(&body[0..2], 16).unwrap_or(56);
        let g = u8::from_str_radix(&body[2..4], 16).unwrap_or(189);
        let b = u8::from_str_radix(&body[4..6], 16).unwrap_or(248);
        Self::from_rgba_u8(r, g, b, alpha)
    }

    pub fn to_rgb_u8(self) -> [u8; 3] {
        let c = self.v * self.s;
        let x = c * (1.0 - ((self.h / 60.0).rem_euclid(2.0) - 1.0).abs());
        let m = self.v - c;
        let (r1, g1, b1) = match (self.h / 60.0).floor() as i32 {
            0 => (c, x, 0.0),
            1 => (x, c, 0.0),
            2 => (0.0, c, x),
            3 => (0.0, x, c),
            4 => (x, 0.0, c),
            _ => (c, 0.0, x),
        };
        [
            ((r1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
            ((g1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
            ((b1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ]
    }

    pub fn to_hex(self) -> String {
        let [r, g, b] = self.to_rgb_u8();
        format!("#{r:02x}{g:02x}{b:02x}")
    }

    pub fn to_rgba_css(self) -> String {
        let [r, g, b] = self.to_rgb_u8();
        format!("rgba({r}, {g}, {b}, {:.2})", self.a)
    }

    pub fn to_hsla_css(self) -> String {
        let l = self.v * (1.0 - self.s * 0.5);
        let sl = if l <= 1e-6 || (1.0 - l) <= 1e-6 {
            0.0
        } else {
            (self.v - l) / l.min(1.0 - l)
        };
        format!(
            "hsla({:.0}, {:.0}%, {:.0}%, {:.2})",
            self.h,
            sl * 100.0,
            l * 100.0,
            self.a
        )
    }

    pub fn format_mode(self, mode: ColorReadoutMode) -> String {
        match mode {
            ColorReadoutMode::Hex => self.to_hex().to_ascii_uppercase(),
            ColorReadoutMode::Rgba => self.to_rgba_css(),
            ColorReadoutMode::Hsla => self.to_hsla_css(),
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum HsvDragKind {
    Idle,
    SvPad { ox: f64, oy: f64, w: f64, h: f64 },
    Hue { ox: f64, w: f64 },
    Alpha { ox: f64, w: f64 },
}

#[component]
pub fn HsvColorPicker(
    #[props(default)] value: HsvaColor,
    #[props(default = true)] show_alpha: bool,
    #[props(default = true)] show_recent: bool,
    #[props(default)] on_change: Option<EventHandler<HsvaColor>>,
) -> Element {
    let mut prev_prop = use_signal(|| value);
    let mut live = use_signal(|| value);
    let mut readout_mode = use_signal(ColorReadoutMode::default);
    let mut recent = use_signal(|| {
        vec![
            "#c97b63".to_string(),
            "#38bdf8".to_string(),
            "#6366f1".to_string(),
            "#10b981".to_string(),
            "#f59e0b".to_string(),
            "#f43f5e".to_string(),
        ]
    });
    let mut drag = use_signal(|| HsvDragKind::Idle);

    let mut sv_el: Signal<Option<Rc<MountedData>>> = use_signal(|| None);
    let mut hue_el: Signal<Option<Rc<MountedData>>> = use_signal(|| None);
    let mut alpha_el: Signal<Option<Rc<MountedData>>> = use_signal(|| None);

    if *prev_prop.peek() != value {
        prev_prop.set(value);
        live.set(value);
    }

    let cur = live();
    let hex_str = cur.to_hex();
    let rgba_css = cur.to_rgba_css();
    let formatted = cur.format_mode(readout_mode());
    let is_dragging = !matches!(drag(), HsvDragKind::Idle);
    let pure_hue_bg = format!("hsl({:.1}, 100%, 50%)", cur.h);
    let alpha_grad = format!("linear-gradient(to right, rgba(0,0,0,0), {hex_str})");

    let apply_next = move |mut l: Signal<HsvaColor>, next: HsvaColor| {
        l.set(next);
        if let Some(cb) = &on_change {
            cb.call(next);
        }
    };

    rsx! {
        if is_dragging {
            div {
                style: "position:fixed;inset:0;z-index:9999;cursor:crosshair;user-select:none;touch-action:none;",
                onmousemove: move |evt| {
                    if evt.data().held_buttons().is_empty() {
                        drag.set(HsvDragKind::Idle);
                        return;
                    }
                    let c = evt.data().client_coordinates();
                    let mut next = live();
                    match drag() {
                        HsvDragKind::Idle => {}
                        HsvDragKind::SvPad { ox, oy, w, h } => {
                            next.s = ((c.x - ox) / w.max(1.0)).clamp(0.0, 1.0);
                            next.v = (1.0 - (c.y - oy) / h.max(1.0)).clamp(0.0, 1.0);
                            apply_next(live, next);
                        }
                        HsvDragKind::Hue { ox, w } => {
                            next.h = (((c.x - ox) / w.max(1.0)).clamp(0.0, 1.0) * 359.9).clamp(0.0, 359.9);
                            apply_next(live, next);
                        }
                        HsvDragKind::Alpha { ox, w } => {
                            next.a = ((c.x - ox) / w.max(1.0)).clamp(0.0, 1.0);
                            apply_next(live, next);
                        }
                    }
                },
                onmouseup: move |_| {
                    let committed_hex = live().to_hex();
                    let mut list = recent.write();
                    list.retain(|x| !x.eq_ignore_ascii_case(&committed_hex));
                    list.insert(0, committed_hex);
                    list.truncate(8);
                    drag.set(HsvDragKind::Idle);
                },
            }
        }

        div {
            class: "cw-hsv-card",
            ontouchmove: move |evt| {
                if !matches!(drag(), HsvDragKind::Idle) {
                    if let Some(t) = evt.data().touches().first() {
                        evt.prevent_default();
                        let c = t.client_coordinates();
                        let mut next = live();
                        match drag() {
                            HsvDragKind::Idle => {}
                            HsvDragKind::SvPad { ox, oy, w, h } => {
                                next.s = ((c.x - ox) / w.max(1.0)).clamp(0.0, 1.0);
                                next.v = (1.0 - (c.y - oy) / h.max(1.0)).clamp(0.0, 1.0);
                                apply_next(live, next);
                            }
                            HsvDragKind::Hue { ox, w } => {
                                next.h = (((c.x - ox) / w.max(1.0)).clamp(0.0, 1.0) * 359.9).clamp(0.0, 359.9);
                                apply_next(live, next);
                            }
                            HsvDragKind::Alpha { ox, w } => {
                                next.a = ((c.x - ox) / w.max(1.0)).clamp(0.0, 1.0);
                                apply_next(live, next);
                            }
                        }
                    }
                }
            },
            ontouchend: move |_| {
                if !matches!(drag(), HsvDragKind::Idle) {
                    let committed_hex = live().to_hex();
                    let mut list = recent.write();
                    list.retain(|x| !x.eq_ignore_ascii_case(&committed_hex));
                    list.insert(0, committed_hex);
                    list.truncate(8);
                    drag.set(HsvDragKind::Idle);
                }
            },
            ontouchcancel: move |_| drag.set(HsvDragKind::Idle),
            div {
                aria_label: "2D saturation and value picker",
                class: "cw-hsv-sv-pad",
                style: "background-color:{pure_hue_bg};touch-action:none;",
                onmounted: move |evt| sv_el.set(Some(evt.data())),
                onmousedown: move |evt| {
                    evt.prevent_default();
                    let c = evt.data().client_coordinates();
                    spawn(async move {
                        if let Some(el) = sv_el() {
                            if let Ok(r) = el.get_client_rect().await {
                                let w = r.size.width.max(1.0);
                                let h = r.size.height.max(1.0);
                                let mut next = live();
                                next.s = ((c.x - r.origin.x) / w).clamp(0.0, 1.0);
                                next.v = (1.0 - (c.y - r.origin.y) / h).clamp(0.0, 1.0);
                                apply_next(live, next);
                                drag.set(HsvDragKind::SvPad {
                                    ox: r.origin.x,
                                    oy: r.origin.y,
                                    w,
                                    h,
                                });
                            }
                        }
                    });
                },
                ontouchstart: move |evt| {
                    if let Some(t) = evt.data().touches().first() {
                        evt.prevent_default();
                        let c = t.client_coordinates();
                        spawn(async move {
                            if let Some(el) = sv_el() {
                                if let Ok(r) = el.get_client_rect().await {
                                    let w = r.size.width.max(1.0);
                                    let h = r.size.height.max(1.0);
                                    let mut next = live();
                                    next.s = ((c.x - r.origin.x) / w).clamp(0.0, 1.0);
                                    next.v = (1.0 - (c.y - r.origin.y) / h).clamp(0.0, 1.0);
                                    apply_next(live, next);
                                    drag.set(HsvDragKind::SvPad { ox: r.origin.x, oy: r.origin.y, w, h });
                                }
                            }
                        });
                    }
                },
                div { class: "cw-hsv-sv-white" }
                div { class: "cw-hsv-sv-black" }
                span {
                    class: "cw-hsv-reticle",
                    style: "left:{cur.s * 100.0:.1}%;top:{(1.0 - cur.v) * 100.0:.1}%;background:{hex_str};",
                }
            }

            div {
                class: "cw-row",
                style: "gap:12px;",
                div {
                    class: "cw-checker-chip",
                    span {
                        style: "position:absolute;inset:0;background:{rgba_css};",
                    }
                }
                div {
                    class: "cw-stack-xs cw-flex-1",
                    div {
                        aria_label: "Hue slider",
                        class: "cw-hsv-track-hue",
                        style: "touch-action:none;",
                        onmounted: move |evt| hue_el.set(Some(evt.data())),
                        onmousedown: move |evt| {
                            evt.prevent_default();
                            let cx = evt.data().client_coordinates().x;
                            spawn(async move {
                                if let Some(el) = hue_el() {
                                    if let Ok(r) = el.get_client_rect().await {
                                        let w = r.size.width.max(1.0);
                                        let mut next = live();
                                        next.h = (((cx - r.origin.x) / w).clamp(0.0, 1.0) * 359.9).clamp(0.0, 359.9);
                                        apply_next(live, next);
                                        drag.set(HsvDragKind::Hue { ox: r.origin.x, w });
                                    }
                                }
                            });
                        },
                        ontouchstart: move |evt| {
                            if let Some(t) = evt.data().touches().first() {
                                evt.prevent_default();
                                let cx = t.client_coordinates().x;
                                spawn(async move {
                                    if let Some(el) = hue_el() {
                                        if let Ok(r) = el.get_client_rect().await {
                                            let w = r.size.width.max(1.0);
                                            let mut next = live();
                                            next.h = (((cx - r.origin.x) / w).clamp(0.0, 1.0) * 359.9).clamp(0.0, 359.9);
                                            apply_next(live, next);
                                            drag.set(HsvDragKind::Hue { ox: r.origin.x, w });
                                        }
                                    }
                                });
                            }
                        },
                        span {
                            class: "cw-hsv-thumb",
                            style: "left:{(cur.h / 360.0) * 100.0:.1}%;",
                        }
                    }

                    if show_alpha {
                        div {
                            aria_label: "Alpha opacity slider",
                            class: "cw-hsv-track-alpha",
                            style: "touch-action:none;",
                            onmounted: move |evt| alpha_el.set(Some(evt.data())),
                            onmousedown: move |evt| {
                                evt.prevent_default();
                                let cx = evt.data().client_coordinates().x;
                                spawn(async move {
                                    if let Some(el) = alpha_el() {
                                        if let Ok(r) = el.get_client_rect().await {
                                            let w = r.size.width.max(1.0);
                                            let mut next = live();
                                            next.a = ((cx - r.origin.x) / w).clamp(0.0, 1.0);
                                            apply_next(live, next);
                                            drag.set(HsvDragKind::Alpha { ox: r.origin.x, w });
                                        }
                                    }
                                });
                            },
                            ontouchstart: move |evt| {
                                if let Some(t) = evt.data().touches().first() {
                                    evt.prevent_default();
                                    let cx = t.client_coordinates().x;
                                    spawn(async move {
                                        if let Some(el) = alpha_el() {
                                            if let Ok(r) = el.get_client_rect().await {
                                                let w = r.size.width.max(1.0);
                                                let mut next = live();
                                                next.a = ((cx - r.origin.x) / w).clamp(0.0, 1.0);
                                                apply_next(live, next);
                                                drag.set(HsvDragKind::Alpha { ox: r.origin.x, w });
                                            }
                                        }
                                    });
                                }
                            },
                            span {
                                class: "cw-hsv-alpha-fill",
                                style: "background:{alpha_grad};",
                            }
                            span {
                                class: "cw-hsv-thumb",
                                style: "left:{cur.a * 100.0:.1}%;",
                            }
                        }
                    }
                }
            }

            div {
                class: "cw-row-between",
                style: "flex-wrap:wrap;gap:8px;",
                div {
                    class: "cw-row",
                    style: "gap:4px;",
                    for m in [ColorReadoutMode::Hex, ColorReadoutMode::Rgba, ColorReadoutMode::Hsla] {
                        button {
                            key: "{m.label()}",
                            r#type: "button",
                            class: if readout_mode() == m {
                                "cw-btn-accent cw-mono cw-text-xs"
                            } else {
                                "cw-btn-standard cw-mono cw-text-xs"
                            },
                            style: "height:26px;padding:0 8px;border-radius:8px;font-size:11px;font-weight:700;cursor:pointer;",
                            onclick: move |_| readout_mode.set(m),
                            "{m.label()}"
                        }
                    }
                }
                input {
                    r#type: "text",
                    aria_label: "Color value readout",
                    value: "{formatted}",
                    class: "cw-input-surface cw-mono cw-text-xs",
                    style: "height:28px;padding:0 10px;border-radius:8px;width:min(190px,100%);text-align:right;",
                    onchange: move |evt| {
                        let raw = evt.value();
                        let norm = normalize_hex_with_fallback(&raw, "");
                        if !norm.is_empty() {
                            let next = HsvaColor::from_hex(&norm, live().a);
                            apply_next(live, next);
                        }
                    },
                }
            }

            if show_recent {
                div {
                    class: "cw-row-wrap",
                    style: "gap:8px;",
                    span { class: "cw-label-caps", "Recent" }
                    for hex in recent.read().iter() {
                        {
                            let (sw, key_sw) = (hex.clone(), hex.clone());
                            rsx! {
                                button {
                                    key: "{key_sw}",
                                    r#type: "button",
                                    title: "{sw}",
                                    aria_label: "Recent color {sw}",
                                    style: "width:22px;height:22px;border-radius:7px;background:{sw};\
                                            border:1px solid rgba(255,255,255,0.28);cursor:pointer;",
                                    onclick: move |_| {
                                        let next = HsvaColor::from_hex(&sw, live().a);
                                        apply_next(live, next);
                                    },
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn ColorSwatchPopover(
    value_hex: String,
    on_change: EventHandler<String>,
    #[props(default = false)] rainbow_trigger: bool,
    #[props(default = "Custom color".to_string())] label: String,
    #[props(default = 30)] size_px: u16,
) -> Element {
    let mut open = use_signal(|| false);
    let mut anchor: Signal<Option<Rc<MountedData>>> = use_signal(|| None);
    let norm = normalize_hex_with_fallback(&value_hex, "#38bdf8");
    let is_open = open();

    let chip_bg = if rainbow_trigger {
        "background:conic-gradient(from 45deg,#fb7185,#fbbf24,#34d399,#38bdf8,#818cf8,#e879f9,#fb7185);\
         border:1.5px dashed var(--cw-border-strong);"
            .to_string()
    } else {
        format!(
            "background:{norm};border:1.5px solid var(--cw-border-strong);box-shadow:inset 0 1px 0 rgba(255,255,255,0.28);"
        )
    };
    let radius = if rainbow_trigger { "9999px" } else { "9px" };

    rsx! {
        div {
            class: "cw-anchor-wrap",
            button {
                r#type: "button",
                title: "{label} ({norm.to_ascii_uppercase()})",
                aria_label: "{label}",
                aria_haspopup: "dialog",
                aria_expanded: "{is_open}",
                style: "width:{size_px}px;height:{size_px}px;border-radius:{radius};cursor:pointer;\
                        transition:transform 0.15s ease,box-shadow 0.15s ease;{chip_bg}",
                onmounted: move |evt| anchor.set(Some(evt.data())),
                onclick: move |_| open.set(!is_open),
            }
            AnchoredFlyout {
                open: is_open,
                anchor: anchor,
                align_end: true,
                min_width: 296.0,
                estimated_height: 360.0,
                role: "dialog".to_string(),
                extra_style: "padding:8px;".to_string(),
                on_close: move |_| open.set(false),
                HsvColorPicker {
                    value: HsvaColor::from_hex(&norm, 1.0),
                    show_alpha: false,
                    show_recent: true,
                    on_change: Some(EventHandler::new(move |next: HsvaColor| {
                        on_change.call(next.to_hex());
                    })),
                }
            }
        }
    }
}
