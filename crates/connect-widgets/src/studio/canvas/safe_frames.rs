use dioxus::prelude::*;

use crate::inputs::ToggleSwitch;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SafeFrameConfig {
    pub action_safe: bool,
    pub title_safe: bool,
    pub rule_of_thirds: bool,
    pub center_crosshair: bool,
    pub cinemascope_matte: bool,
}

impl Default for SafeFrameConfig {
    fn default() -> Self {
        Self {
            action_safe: true,
            title_safe: true,
            rule_of_thirds: true,
            center_crosshair: true,
            cinemascope_matte: false,
        }
    }
}

/// Computes inset `(x, y, width, height)` for an action/title safe percentage (`0.80` or `0.90`).
pub fn compute_safe_frame_rect(
    stage_width: f64,
    stage_height: f64,
    coverage_ratio: f64,
) -> (f64, f64, f64, f64) {
    let r = coverage_ratio.clamp(0.1, 1.0);
    let w = stage_width * r;
    let h = stage_height * r;
    let x = (stage_width - w) * 0.5;
    let y = (stage_height - h) * 0.5;
    (x, y, w, h)
}

/// Computes top/bottom letterbox bar height for a target aspect ratio (e.g. `2.35` on `16:9`).
pub fn compute_letterbox_bar_height(
    stage_width: f64,
    stage_height: f64,
    target_aspect: f64,
) -> f64 {
    if target_aspect <= 0.1 || stage_height <= 0.0 {
        return 0.0;
    }
    let active_h = (stage_width / target_aspect).min(stage_height);
    ((stage_height - active_h) * 0.5).max(0.0)
}

#[component]
pub fn SafeFrameOverlay(
    #[props(default = 640.0)] stage_width: f64,
    #[props(default = 360.0)] stage_height: f64,
    #[props(default)] config: SafeFrameConfig,
) -> Element {
    let (ax, ay, aw, ah) = compute_safe_frame_rect(stage_width, stage_height, 0.90);
    let (tx, ty, tw, th) = compute_safe_frame_rect(stage_width, stage_height, 0.80);
    let bar_h = if config.cinemascope_matte {
        compute_letterbox_bar_height(stage_width, stage_height, 2.35)
    } else {
        0.0
    };
    let bottom_bar_y = stage_height - bar_h;
    let t1_x = stage_width / 3.0;
    let t2_x = stage_width * 2.0 / 3.0;
    let t1_y = stage_height / 3.0;
    let t2_y = stage_height * 2.0 / 3.0;
    let cx = stage_width * 0.5;
    let cy = stage_height * 0.5;
    let c_left = cx - 12.0;
    let c_right = cx + 12.0;
    let c_top = cy - 12.0;
    let c_bot = cy + 12.0;
    let view_box = format!("0 0 {stage_width:.0} {stage_height:.0}");
    let action_lbl_x = ax + 6.0;
    let action_lbl_y = ay + 13.0;
    let title_lbl_x = tx + 6.0;
    let title_lbl_y = ty + 13.0;

    rsx! {
        svg {
            style: "position:absolute;inset:0;width:100%;height:100%;pointer-events:none;",
            view_box: "{view_box}",
            preserve_aspect_ratio: "none",
            role: "img",
            "aria-label": "Broadcast safe frame and composition guides",
            if bar_h > 0.5 {
                rect {
                    x: "0",
                    y: "0",
                    width: "{stage_width:.1}",
                    height: "{bar_h:.1}",
                    fill: "rgba(5, 7, 13, 0.82)",
                }
                rect {
                    x: "0",
                    y: "{bottom_bar_y:.1}",
                    width: "{stage_width:.1}",
                    height: "{bar_h:.1}",
                    fill: "rgba(5, 7, 13, 0.82)",
                }
            }
            if config.rule_of_thirds {
                g {
                    stroke: "rgba(255, 255, 255, 0.22)",
                    stroke_width: "1",
                    line { x1: "{t1_x:.1}", y1: "0", x2: "{t1_x:.1}", y2: "{stage_height:.1}" }
                    line { x1: "{t2_x:.1}", y1: "0", x2: "{t2_x:.1}", y2: "{stage_height:.1}" }
                    line { x1: "0", y1: "{t1_y:.1}", x2: "{stage_width:.1}", y2: "{t1_y:.1}" }
                    line { x1: "0", y1: "{t2_y:.1}", x2: "{stage_width:.1}", y2: "{t2_y:.1}" }
                }
            }
            if config.action_safe {
                rect {
                    x: "{ax:.1}",
                    y: "{ay:.1}",
                    width: "{aw:.1}",
                    height: "{ah:.1}",
                    fill: "none",
                    stroke: "#38bdf8",
                    stroke_width: "1.2",
                    stroke_dasharray: "6 4",
                }
                text {
                    x: "{action_lbl_x:.1}",
                    y: "{action_lbl_y:.1}",
                    fill: "#38bdf8",
                    font_size: "10",
                    font_weight: "700",
                    "ACTION SAFE 90%"
                }
            }
            if config.title_safe {
                rect {
                    x: "{tx:.1}",
                    y: "{ty:.1}",
                    width: "{tw:.1}",
                    height: "{th:.1}",
                    fill: "none",
                    stroke: "#fbbf24",
                    stroke_width: "1.2",
                    stroke_dasharray: "4 4",
                }
                text {
                    x: "{title_lbl_x:.1}",
                    y: "{title_lbl_y:.1}",
                    fill: "#fbbf24",
                    font_size: "10",
                    font_weight: "700",
                    "TITLE SAFE 80%"
                }
            }
            if config.center_crosshair {
                g {
                    stroke: "#f472b6",
                    stroke_width: "1.4",
                    line { x1: "{c_left:.1}", y1: "{cy:.1}", x2: "{c_right:.1}", y2: "{cy:.1}" }
                    line { x1: "{cx:.1}", y1: "{c_top:.1}", x2: "{cx:.1}", y2: "{c_bot:.1}" }
                    circle { cx: "{cx:.1}", cy: "{cy:.1}", r: "4", fill: "none" }
                }
            }
        }
    }
}

#[component]
pub fn SafeFrameViewportCard(
    #[props(default)] default_config: SafeFrameConfig,
    #[props(default)] class: String,
) -> Element {
    let mut cfg = use_signal(|| default_config);
    let cur = cfg();

    rsx! {
        div {
            class: "cw-safeframe-card {class}",
            div {
                class: "cw-row-between cw-row-wrap",
                span { class: "cw-text-sm cw-text-fg", style: "font-weight:700;", "Broadcast & Cinema SafeFrameOverlay" }
                div {
                    class: "cw-row-wrap",
                    style: "gap:12px;",
                    ToggleSwitch {
                        small: true,
                        checked: cur.action_safe,
                        on_toggle: move |v| cfg.write().action_safe = v,
                        on_label: Some("Action 90%".to_string()),
                        off_label: Some("Action 90%".to_string()),
                    }
                    ToggleSwitch {
                        small: true,
                        checked: cur.title_safe,
                        on_toggle: move |v| cfg.write().title_safe = v,
                        on_label: Some("Title 80%".to_string()),
                        off_label: Some("Title 80%".to_string()),
                    }
                    ToggleSwitch {
                        small: true,
                        checked: cur.rule_of_thirds,
                        on_toggle: move |v| cfg.write().rule_of_thirds = v,
                        on_label: Some("Thirds".to_string()),
                        off_label: Some("Thirds".to_string()),
                    }
                    ToggleSwitch {
                        small: true,
                        checked: cur.cinemascope_matte,
                        on_toggle: move |v| cfg.write().cinemascope_matte = v,
                        on_label: Some("2.35:1 Matte".to_string()),
                        off_label: Some("2.35:1 Matte".to_string()),
                    }
                }
            }
            div {
                class: "cw-safeframe-stage",
                div {
                    style: "position:absolute;inset:0;display:flex;flex-direction:column;align-items:center;justify-content:center;gap:4px;",
                    span { class: "cw-text-sm cw-text-fg", style: "font-weight:800;letter-spacing:0.06em;", "SCENE CAMERA 01 · 24 FPS" }
                    span { class: "cw-mono cw-text-xs cw-text-muted", "1920 × 1080 · Rec.709" }
                }
                SafeFrameOverlay {
                    stage_width: 640.0,
                    stage_height: 360.0,
                    config: cur,
                }
            }
        }
    }
}
