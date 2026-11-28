use connect_widgets::{
    Button, ButtonVariant, ControlSize, RadarAxis, RadarSeries, RadarSpiderChart, SparkBarItem,
    SparkBarList,
};
use dioxus::prelude::*;

use crate::sample_card::ControlSampleCard;

#[component]
pub fn RadarMetricsDemoSection() -> Element {
    let mut show_baseline = use_signal(|| true);
    let mut turbo_profile = use_signal(|| false);
    let mut selected_pass = use_signal(|| Some("pass-glass".to_string()));

    let axes = vec![
        RadarAxis::new("fps", "Frame Pacing", 100.0),
        RadarAxis::new("mem", "Memory Budget", 100.0),
        RadarAxis::new("a11y", "WCAG Contrast", 100.0),
        RadarAxis::new("wasm", "WASM Size", 100.0),
        RadarAxis::new("touch", "Touch Latency", 100.0),
        RadarAxis::new("gpu", "Shader Fill", 100.0),
    ];

    let current_vals = if turbo_profile() {
        vec![98.0, 91.0, 96.0, 94.0, 95.0, 89.0]
    } else {
        vec![92.0, 86.0, 96.0, 90.0, 88.0, 82.0]
    };

    let mut series = vec![RadarSeries::new(
        "active",
        if turbo_profile() {
            "v0.37 Turbo Glass"
        } else {
            "v0.37 Balanced"
        },
        current_vals,
        "#38bdf8",
    )];
    if show_baseline() {
        series.push(RadarSeries::new(
            "baseline",
            "v0.20 Baseline",
            vec![74.0, 68.0, 82.0, 76.0, 71.0, 64.0],
            "#a855f7",
        ));
    }

    let bars = vec![
        SparkBarItem::new("pass-glass", "Backdrop Frosted Blur Pass", 1.42, "1.42 ms")
            .with_color("#38bdf8"),
        SparkBarItem::new("pass-svg", "Vector Curve & Gizmo Batch", 0.86, "0.86 ms")
            .with_color("#818cf8"),
        SparkBarItem::new("pass-vdom", "Dioxus VirtualDom Diff", 0.54, "0.54 ms")
            .with_color("#34d399"),
        SparkBarItem::new("pass-layout", "Subgrid & Bento Flexbox", 0.39, "0.39 ms")
            .with_color("#fbbf24"),
        SparkBarItem::new("pass-audio", "Timeline Waveform Scrub", 0.21, "0.21 ms")
            .with_color("#f472b6"),
    ];

    let toggle_base_lbl = if show_baseline() {
        "Hide Baseline"
    } else {
        "Compare Baseline"
    };
    let toggle_prof_lbl = if turbo_profile() {
        "Switch to Balanced"
    } else {
        "Switch to Turbo"
    };

    rsx! {
        ControlSampleCard {
            full_span: true,
            title: "RadarSpiderChart & SparkBarList".to_string(),
            description: "Multi-axis SVG spider telemetry polygon with baseline comparison and ranked proportional GPU pass breakdown bars.".to_string(),
            options_slot: Some(rsx! {
                div {
                    class: "cw-row-wrap",
                    style: "gap:8px;",
                    Button {
                        size: ControlSize::Sm,
                        variant: ButtonVariant::Accent,
                        onclick: move |_| turbo_profile.set(!turbo_profile()),
                        "{toggle_prof_lbl}"
                    }
                    Button {
                        size: ControlSize::Sm,
                        variant: ButtonVariant::Standard,
                        onclick: move |_| show_baseline.set(!show_baseline()),
                        "{toggle_base_lbl}"
                    }
                }
            }),
            code: "RadarSpiderChart {\n    title: Some(\"Engine Readiness\".into()),\n    axes,\n    series,\n}\nSparkBarList { title: Some(\"Render Pass Breakdown\".into()), items: passes }".to_string(),
            div {
                class: "cw-grid-2 cw-w-full",
                RadarSpiderChart {
                    title: Some("Cross-Platform Telemetry".to_string()),
                    axes,
                    series,
                    size_px: 248,
                }
                SparkBarList {
                    title: Some("Render Frame Budget (3.42 ms)".to_string()),
                    items: bars,
                    selected_id: selected_pass(),
                    on_select: move |id| selected_pass.set(Some(id)),
                }
            }
        }
    }
}
