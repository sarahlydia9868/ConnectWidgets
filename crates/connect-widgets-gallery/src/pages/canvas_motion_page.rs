use connect_widgets::{
    BadgeSeverity, Button, ButtonVariant, CanvasBackdrop, CanvasGhost, CanvasItem, ControlSize,
    CubicBezierCurve, CubicBezierEditor, InfoBadge, InteractiveCanvas, MotionPathPoint,
    SectionHeader, SegmentedControl, TabOption, ToggleSwitch, TransformInspector, TransformValues,
};
use dioxus::prelude::*;

use crate::pages::studio_panels_demo::StudioPanelsDemoSection;
use crate::sample_card::ControlSampleCard;

fn sprite_svg_uri() -> String {
    "data:image/svg+xml;utf8,\
    <svg xmlns='http://www.w3.org/2000/svg' width='120' height='120' viewBox='0 0 120 120'>\
    <defs><linearGradient id='sg' x1='0' y1='0' x2='1' y2='1'>\
    <stop offset='0%' stop-color='%2338bdf8'/><stop offset='100%' stop-color='%236366f1'/>\
    </linearGradient></defs>\
    <rect x='14' y='18' width='92' height='84' rx='24' fill='url(%23sg)'/>\
    <circle cx='44' cy='54' r='8' fill='white'/><circle cx='76' cy='54' r='8' fill='white'/>\
    <path d='M44 78 Q60 90 76 78' stroke='white' stroke-width='5' fill='none' stroke-linecap='round'/>\
    </svg>"
        .to_string()
}

#[component]
pub fn CanvasMotionPage() -> Element {
    let mut backdrop_mode = use_signal(|| "checkerboard".to_string());
    let mut snap_guides = use_signal(|| true);
    let mut lock_aspect = use_signal(|| false);
    let mut show_ghosts = use_signal(|| true);
    let mut show_rulers = use_signal(|| true);
    let mut show_minimap = use_signal(|| true);
    let mut marquee_mode = use_signal(|| false);
    let mut show_motion_path = use_signal(|| true);
    let mut selected_ids: Signal<Vec<String>> = use_signal(|| vec!["hero-sprite".to_string()]);
    let mut easing_curve = use_signal(CubicBezierCurve::default);
    let mut keyframed_props = use_signal(|| vec!["x".to_string(), "rotation".to_string()]);
    let mut selected_id: Signal<Option<String>> = use_signal(|| Some("hero-sprite".to_string()));
    let mut items = use_signal(|| {
        vec![
            CanvasItem::new("hero-sprite", "Hero Character", 190.0, 92.0, 140.0, 128.0)
                .with_color("#38bdf8")
                .with_image(sprite_svg_uri())
                .with_ghosts(vec![
                    CanvasGhost::new(132.0, 108.0, 132.0, 120.0, "#f43f5e")
                        .with_rotation(-12.0)
                        .with_opacity(0.32),
                    CanvasGhost::new(248.0, 82.0, 144.0, 132.0, "#22c55e")
                        .with_rotation(10.0)
                        .with_opacity(0.28),
                ]),
            CanvasItem::new("badge-card", "Title Banner", 48.0, 34.0, 150.0, 56.0)
                .with_color("#a855f7"),
            CanvasItem::new("prop-box", "Stage Prop", 380.0, 196.0, 120.0, 76.0)
                .with_color("#10b981")
                .with_rotation(-8.0),
        ]
    });

    let backdrop = match backdrop_mode().as_str() {
        "grid" => CanvasBackdrop::Grid,
        "dots" => CanvasBackdrop::Dots,
        "none" => CanvasBackdrop::None,
        _ => CanvasBackdrop::Checkerboard,
    };

    let active_summary = selected_id()
        .and_then(|id| items.read().iter().find(|i| i.id == id).cloned())
        .map(|it| {
            if it.skew_x_deg.abs() > 0.05 || it.skew_y_deg.abs() > 0.05 {
                format!(
                    "{} · ({:.0}, {:.0}) · {:.0}×{:.0} · {:.1}° · skew ({:.1}°, {:.1}°)",
                    it.label,
                    it.x,
                    it.y,
                    it.width,
                    it.height,
                    it.rotation_deg,
                    it.skew_x_deg,
                    it.skew_y_deg
                )
            } else {
                format!(
                    "{} · ({:.0}, {:.0}) · {:.0}×{:.0} · {:.1}°",
                    it.label, it.x, it.y, it.width, it.height, it.rotation_deg
                )
            }
        })
        .unwrap_or_else(|| "No selection (drag stage to pan)".to_string());

    let inspector_vals = selected_id()
        .and_then(|id| items.read().iter().find(|i| i.id == id).cloned())
        .map(|it| TransformValues {
            x: it.x,
            y: it.y,
            width: it.width,
            height: it.height,
            rotation_deg: it.rotation_deg,
            skew_x_deg: it.skew_x_deg,
            skew_y_deg: it.skew_y_deg,
            opacity_pct: (it.opacity * 100.0).round(),
        })
        .unwrap_or_default();

    rsx! {
        div {
            class: "cw-stack-lg cw-w-full cw-anim-fade",
            SectionHeader {
                title: "Canvas, Motion & Inspectors".to_string(),
                subtitle: Some("General-purpose 2D viewport, free-transform gizmos, motion curve editors, numeric scrubbers, hierarchy trees, and asset grids.".to_string()),
            }

            div {
                class: "cw-demo-grid",
                ControlSampleCard {
                    full_span: true,
                    title: "InteractiveCanvas, ContextualFloatingBar & 2D TransformGizmo".to_string(),
                    description: "Click any item to reveal 8 resize handles, outer-corner rotation zones (Shift snaps 15°), 4-edge X/Y skew bars (Shift snaps 5°), a stationary pivot anchor, and an upright ContextualFloatingBar (Duplicate, Flip, Reset, Front, Lock, Delete).".to_string(),
                    code: "InteractiveCanvas {\n    stage_width: 560.0,\n    stage_height: 315.0,\n    items: items(),\n    selected_id: selected_id(),\n    backdrop: CanvasBackdrop::Checkerboard,\n    snap_to_guides: true,\n    on_select: Some(EventHandler::new(move |id| selected_id.set(id))),\n    on_change_items: Some(EventHandler::new(move |next| items.set(next))),\n}".to_string(),
                    div {
                        class: "cw-stack",
                        style: "gap:12px;",
                        div {
                            class: "cw-row-between",
                            style: "flex-wrap:wrap;gap:10px;padding:8px 12px;border-radius:14px;background:var(--cw-bg-subtle);border:1px solid var(--cw-border);",
                            div {
                                class: "cw-row-wrap",
                                style: "gap:8px;",
                                span { class: "cw-label-caps", "Backdrop" }
                                SegmentedControl {
                                    options: vec![
                                        TabOption::new("checkerboard", "Checker"),
                                        TabOption::new("grid", "Grid"),
                                        TabOption::new("dots", "Dots"),
                                        TabOption::new("none", "Plain"),
                                    ],
                                    value: backdrop_mode(),
                                    on_change: move |v| backdrop_mode.set(v),
                                }
                            }
                            div {
                                class: "cw-row-wrap",
                                style: "gap:14px;",
                                ToggleSwitch {
                                    small: true,
                                    checked: snap_guides(),
                                    on_toggle: move |v| snap_guides.set(v),
                                    on_label: Some("Smart Guides".into()),
                                    off_label: Some("Smart Guides".into()),
                                }
                                ToggleSwitch {
                                    small: true,
                                    checked: lock_aspect(),
                                    on_toggle: move |v| lock_aspect.set(v),
                                    on_label: Some("Lock Ratio".into()),
                                    off_label: Some("Lock Ratio".into()),
                                }
                                ToggleSwitch {
                                    small: true,
                                    checked: show_ghosts(),
                                    on_toggle: move |v| show_ghosts.set(v),
                                    on_label: Some("Onion Ghosts".into()),
                                    off_label: Some("Onion Ghosts".into()),
                                }
                                ToggleSwitch {
                                    small: true,
                                    checked: show_rulers(),
                                    on_toggle: move |v| show_rulers.set(v),
                                    on_label: Some("Rulers".into()),
                                    off_label: Some("Rulers".into()),
                                }
                                ToggleSwitch {
                                    small: true,
                                    checked: show_minimap(),
                                    on_toggle: move |v| show_minimap.set(v),
                                    on_label: Some("Minimap".into()),
                                    off_label: Some("Minimap".into()),
                                }
                                ToggleSwitch {
                                    small: true,
                                    checked: marquee_mode(),
                                    on_toggle: move |v| marquee_mode.set(v),
                                    on_label: Some("Marquee".into()),
                                    off_label: Some("Marquee".into()),
                                }
                                ToggleSwitch {
                                    small: true,
                                    checked: show_motion_path(),
                                    on_toggle: move |v| show_motion_path.set(v),
                                    on_label: Some("Path".into()),
                                    off_label: Some("Path".into()),
                                }
                                Button {
                                    size: ControlSize::Sm,
                                    variant: ButtonVariant::Standard,
                                    onclick: move |_| {
                                        if let Some(id) = selected_id() {
                                            if let Some(it) = items.write().iter_mut().find(|x| x.id == id) {
                                                it.flip_x = !it.flip_x;
                                            }
                                        }
                                    },
                                    "Flip H"
                                }
                                Button {
                                    size: ControlSize::Sm,
                                    variant: ButtonVariant::Standard,
                                    onclick: move |_| {
                                        if let Some(id) = selected_id() {
                                            if let Some(it) = items.write().iter_mut().find(|x| x.id == id) {
                                                it.flip_y = !it.flip_y;
                                            }
                                        }
                                    },
                                    "Flip V"
                                }
                                InfoBadge {
                                    value: active_summary,
                                    severity: BadgeSeverity::Accent,
                                }
                            }
                        }

                        InteractiveCanvas {
                            stage_width: 560.0,
                            stage_height: 315.0,
                            items: items(),
                            selected_id: selected_id(),
                            selected_ids: selected_ids(),
                            backdrop: backdrop,
                            snap_to_guides: snap_guides(),
                            lock_aspect_ratio: lock_aspect(),
                            show_ghosts: show_ghosts(),
                            show_rulers: show_rulers(),
                            show_minimap: show_minimap(),
                            marquee_select: marquee_mode(),
                            motion_path: if show_motion_path() {
                                vec![
                                    MotionPathPoint::new(132.0, 168.0, 42.0, -34.0),
                                    MotionPathPoint::new(260.0, 156.0, 48.0, -18.0),
                                    MotionPathPoint::new(392.0, 148.0, 34.0, 22.0),
                                ]
                            } else {
                                Vec::new()
                            },
                            on_select: Some(EventHandler::new(move |id| selected_id.set(id))),
                            on_select_many: Some(EventHandler::new(move |ids| selected_ids.set(ids))),
                            on_change_items: Some(EventHandler::new(move |next| items.set(next))),
                        }
                    }
                }

                ControlSampleCard {
                    full_span: true,
                    title: "TransformInspector & ScrubNumberInput (Live Bound to Selected Canvas Item)".to_string(),
                    description: "Drag horizontally on any field label (X, Y, W, H, Rot, Skew X, Skew Y, Alpha) to scrub values continuously (Shift = 5×, Alt = 0.1×), lock W/H aspect ratio, align to stage bounds, or toggle property keyframe pins.".to_string(),
                    code: "TransformInspector {\n    value: inspector_vals,\n    lock_aspect: lock_aspect(),\n    keyframed_props: keyframed_props(),\n    on_change: Some(EventHandler::new(update_selected_item)),\n}".to_string(),
                    TransformInspector {
                        value: inspector_vals,
                        stage_width: 560.0,
                        stage_height: 315.0,
                        lock_aspect: lock_aspect(),
                        keyframed_props: keyframed_props(),
                        on_toggle_lock_aspect: Some(EventHandler::new(move |l| lock_aspect.set(l))),
                        on_keyframe_property: Some(EventHandler::new(move |prop: String| {
                            let mut list = keyframed_props.write();
                            if let Some(pos) = list.iter().position(|x| x == &prop) {
                                list.remove(pos);
                            } else {
                                list.push(prop);
                            }
                        })),
                        on_change: Some(EventHandler::new(move |vals: TransformValues| {
                            let target_id = selected_id().unwrap_or_else(|| "hero-sprite".to_string());
                            if let Some(it) = items.write().iter_mut().find(|x| x.id == target_id) {
                                it.x = vals.x;
                                it.y = vals.y;
                                it.width = vals.width;
                                it.height = vals.height;
                                it.rotation_deg = vals.rotation_deg;
                                it.skew_x_deg = vals.skew_x_deg;
                                it.skew_y_deg = vals.skew_y_deg;
                                it.opacity = (vals.opacity_pct / 100.0).clamp(0.05, 1.0);
                            }
                        })),
                    }
                }

                ControlSampleCard {
                    full_span: true,
                    title: "CubicBezierEditor (Interactive Easing & Transition Curve)".to_string(),
                    description: "General-purpose cubic-bezier(x1, y1, x2, y2) curve editor with draggable tangent handles, overshoot range, one-click presets, and live motion preview.".to_string(),
                    code: "CubicBezierEditor {\n    value: easing_curve(),\n    on_change: Some(EventHandler::new(move |c| easing_curve.set(c))),\n}".to_string(),
                    CubicBezierEditor {
                        value: easing_curve(),
                        on_change: Some(EventHandler::new(move |c| easing_curve.set(c))),
                    }
                }

                crate::pages::node_studio_demo::NodeStudioDemoSection {}

                crate::pages::ik_rig_demo::IkRigDemoSection {}

                crate::pages::spring_physics_demo::SpringPhysicsDemoSection {}

                crate::pages::pixel_and_nineslice_demo::PixelAndNineSliceDemoSection {}

                StudioPanelsDemoSection {}
            }
        }
    }
}
