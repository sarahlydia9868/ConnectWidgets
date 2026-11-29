use std::rc::Rc;

use dioxus::prelude::*;

use crate::inputs::{Button, ButtonVariant, ControlSize, ToggleSwitch};

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct IkSolution {
    pub root: (f64, f64),
    pub joint: (f64, f64),
    pub effector: (f64, f64),
    pub shoulder_deg: f64,
    pub elbow_deg: f64,
    pub reachable: bool,
}

/// Analytical 2D two-bone Inverse Kinematics solver using the Law of Cosines.
pub fn solve_two_bone_ik(
    root: (f64, f64),
    target: (f64, f64),
    len_a: f64,
    len_b: f64,
    bend_clockwise: bool,
) -> IkSolution {
    let a = len_a.max(8.0);
    let b = len_b.max(8.0);
    let dx = target.0 - root.0;
    let dy = target.1 - root.1;
    let raw_dist = dx.hypot(dy);
    let max_reach = a + b;
    let min_reach = (a - b).abs() + 0.01;
    let reachable = raw_dist <= max_reach && raw_dist >= (a - b).abs();

    let d = raw_dist.clamp(min_reach, (max_reach - 0.001).max(min_reach));
    let base_angle = if raw_dist <= 1e-6 {
        0.0
    } else {
        dy.atan2(dx)
    };

    let cos_shoulder = ((a * a + d * d - b * b) / (2.0 * a * d)).clamp(-1.0, 1.0);
    let offset_angle = cos_shoulder.acos();
    let theta_a = if bend_clockwise {
        base_angle + offset_angle
    } else {
        base_angle - offset_angle
    };

    let joint = (root.0 + a * theta_a.cos(), root.1 + a * theta_a.sin());
    let effector_dir = if raw_dist > max_reach {
        theta_a
    } else {
        (target.1 - joint.1).atan2(target.0 - joint.0)
    };
    let effector = if raw_dist > max_reach {
        (root.0 + max_reach * base_angle.cos(), root.1 + max_reach * base_angle.sin())
    } else {
        (joint.0 + b * effector_dir.cos(), joint.1 + b * effector_dir.sin())
    };

    IkSolution {
        root,
        joint,
        effector,
        shoulder_deg: theta_a.to_degrees(),
        elbow_deg: (effector_dir - theta_a).to_degrees(),
        reachable,
    }
}

#[component]
pub fn IkChainPreview(
    #[props(default = (118.0, 96.0))] bone_lengths: (f64, f64),
    #[props(default = (330.0, 126.0))] default_target: (f64, f64),
) -> Element {
    let svg_w = 520.0_f64;
    let svg_h = 220.0_f64;
    let root = (140.0_f64, 112.0_f64);

    let mut target = use_signal(|| default_target);
    let mut bend_cw = use_signal(|| false);
    let mut stage_el: Signal<Option<Rc<MountedData>>> = use_signal(|| None);
    let mut drag_box: Signal<Option<(f64, f64, f64, f64)>> = use_signal(|| None);

    let (la, lb) = bone_lengths;
    let cur_target = target();
    let sol = solve_two_bone_ik(root, cur_target, la, lb, bend_cw());
    let max_r = la.max(8.0) + lb.max(8.0);
    let tgt_x_pct = ((cur_target.0 / svg_w) * 100.0).clamp(2.0, 98.0);
    let tgt_y_pct = ((cur_target.1 / svg_h) * 100.0).clamp(4.0, 96.0);

    rsx! {
        if drag_box().is_some() {
            div {
                style: "position:fixed;inset:0;z-index:9999;cursor:crosshair;user-select:none;touch-action:none;",
                onmousemove: move |evt| {
                    if evt.data().held_buttons().is_empty() {
                        drag_box.set(None);
                        return;
                    }
                    if let Some((ox, oy, w, h)) = drag_box() {
                        let c = evt.data().client_coordinates();
                        let sx = (((c.x - ox) / w.max(1.0)).clamp(0.02, 0.98)) * svg_w;
                        let sy = (((c.y - oy) / h.max(1.0)).clamp(0.04, 0.96)) * svg_h;
                        target.set((sx, sy));
                    }
                },
                onmouseup: move |_| drag_box.set(None),
            }
        }

        div {
            class: "cw-ik-card",
            div {
                class: "cw-row-between",
                style: "flex-wrap:wrap;gap:10px;",
                div {
                    class: "cw-row-wrap",
                    style: "gap:8px;",
                    span { class: "cw-text-sm cw-text-fg", style: "font-weight:700;", "2D Two-Bone IK Limb Solver" }
                    span {
                        class: "cw-chart-tooltip cw-mono",
                        "θ₁={sol.shoulder_deg:.1}° · θ₂={sol.elbow_deg:.1}°"
                    }
                }
                div {
                    class: "cw-row",
                    style: "gap:10px;",
                    ToggleSwitch {
                        small: true,
                        checked: bend_cw(),
                        on_toggle: move |v| bend_cw.set(v),
                        on_label: Some("Flip Pole".to_string()),
                        off_label: Some("Flip Pole".to_string()),
                    }
                    Button {
                        size: ControlSize::Sm,
                        variant: ButtonVariant::Subtle,
                        onclick: move |_| target.set(default_target),
                        "Reset Target"
                    }
                }
            }

            div {
                aria_label: "2D inverse kinematics viewport",
                class: "cw-ik-stage",
                style: "touch-action:none;",
                onmounted: move |evt| stage_el.set(Some(evt.data())),
                onmousedown: move |evt| {
                    evt.prevent_default();
                    let c = evt.data().client_coordinates();
                    spawn(async move {
                        if let Some(el) = stage_el() {
                            if let Ok(r) = el.get_client_rect().await {
                                let w = r.size.width.max(1.0);
                                let h = r.size.height.max(1.0);
                                let sx = (((c.x - r.origin.x) / w).clamp(0.02, 0.98)) * svg_w;
                                let sy = (((c.y - r.origin.y) / h).clamp(0.04, 0.96)) * svg_h;
                                target.set((sx, sy));
                                drag_box.set(Some((r.origin.x, r.origin.y, w, h)));
                            }
                        }
                    });
                },
                ontouchstart: move |evt| {
                    if let Some(t) = evt.data().touches().first() {
                        evt.prevent_default();
                        let c = t.client_coordinates();
                        spawn(async move {
                            if let Some(el) = stage_el() {
                                if let Ok(r) = el.get_client_rect().await {
                                    let w = r.size.width.max(1.0);
                                    let h = r.size.height.max(1.0);
                                    let sx = (((c.x - r.origin.x) / w).clamp(0.02, 0.98)) * svg_w;
                                    let sy = (((c.y - r.origin.y) / h).clamp(0.04, 0.96)) * svg_h;
                                    target.set((sx, sy));
                                    drag_box.set(Some((r.origin.x, r.origin.y, w, h)));
                                }
                            }
                        });
                    }
                },
                ontouchmove: move |evt| {
                    if let (Some((ox, oy, w, h)), Some(t)) = (drag_box(), evt.data().touches().first()) {
                        evt.prevent_default();
                        let c = t.client_coordinates();
                        let sx = (((c.x - ox) / w.max(1.0)).clamp(0.02, 0.98)) * svg_w;
                        let sy = (((c.y - oy) / h.max(1.0)).clamp(0.04, 0.96)) * svg_h;
                        target.set((sx, sy));
                    }
                },
                ontouchend: move |_| drag_box.set(None),
                ontouchcancel: move |_| drag_box.set(None),

                svg {
                    "aria-label": "IK bone chain",
                    view_box: "0 0 {svg_w} {svg_h}",
                    preserve_aspect_ratio: "none",
                    class: "cw-curve-svg",
                    circle {
                        cx: "{root.0:.1}",
                        cy: "{root.1:.1}",
                        r: "{max_r:.1}",
                        fill: "none",
                        stroke: "var(--cw-border)",
                        stroke_dasharray: "5 5",
                        stroke_width: "1",
                    }
                    line {
                        x1: "{sol.root.0:.1}",
                        y1: "{sol.root.1:.1}",
                        x2: "{sol.joint.0:.1}",
                        y2: "{sol.joint.1:.1}",
                        stroke: "var(--cw-accent-primary)",
                        stroke_width: "7",
                        stroke_linecap: "round",
                    }
                    line {
                        x1: "{sol.joint.0:.1}",
                        y1: "{sol.joint.1:.1}",
                        x2: "{sol.effector.0:.1}",
                        y2: "{sol.effector.1:.1}",
                        stroke: "var(--cw-accent-light)",
                        stroke_width: "5",
                        stroke_linecap: "round",
                    }
                    for (jx, jy) in [sol.root, sol.joint, sol.effector] {
                        circle {
                            key: "jt-{jx:.1}-{jy:.1}",
                            cx: "{jx:.1}",
                            cy: "{jy:.1}",
                            r: "6",
                            fill: "#ffffff",
                            stroke: "var(--cw-accent-primary)",
                            stroke_width: "2.5",
                        }
                    }
                }

                span {
                    title: "IK Target Effector",
                    class: "cw-ik-target",
                    style: "left:{tgt_x_pct:.2}%;top:{tgt_y_pct:.2}%;",
                }
            }
        }
    }
}
