use connect_widgets::{
    AudioWaveformScrubber, BadgeSeverity, BarChart, ChartPoint, DonutChart, DonutSlice,
    KanbanBoard, KanbanCard, KanbanColumn, LineAreaChart, LogConsoleViewer, StatusSeverity,
    VirtualLogEntry,
};
use dioxus::prelude::*;

use crate::sample_card::ControlSampleCard;

#[component]
pub fn ChartsWaveformDemoSection() -> Element {
    let mut play_time = use_signal(|| 3.6_f64);
    let mut loop_win = use_signal(|| (2.0_f64, 9.2_f64));

    let peaks: Vec<f32> = (0..72)
        .map(|i| {
            let t = i as f32 * 0.27;
            ((t.sin().abs() * 0.65) + ((t * 2.3).cos().abs() * 0.32)).clamp(0.1, 0.98)
        })
        .collect();

    rsx! {
        ControlSampleCard {
            full_span: true,
            title: "LineAreaChart, BarChart & DonutChart (Pure-Rust Interactive SVG)".to_string(),
            description: "Zero-JS vector charts with hover crosshairs, floating frosted tooltips, categorical bar highlights, and interactive donut slice inspection.".to_string(),
            code: "LineAreaChart { title: Some(\"Frame Throughput\".into()), points, unit: \" fps\".into() }\nBarChart { title: Some(\"Render Pass Budget\".into()), bars, unit: \" ms\".into() }\nDonutChart { title: Some(\"Bundle Breakdown\".into()), slices }".to_string(),
            div {
                class: "cw-stack-md cw-w-full",
                LineAreaChart {
                    title: Some("Frame Throughput (Last 8 Samples)".to_string()),
                    unit: " fps".to_string(),
                    points: vec![
                        ChartPoint::new("00s", 58.0),
                        ChartPoint::new("05s", 60.0),
                        ChartPoint::new("10s", 59.4),
                        ChartPoint::new("15s", 61.2),
                        ChartPoint::new("20s", 60.0),
                        ChartPoint::new("25s", 62.5),
                        ChartPoint::new("30s", 60.8),
                        ChartPoint::new("35s", 63.0),
                    ],
                }
                div {
                    class: "cw-grid-2",
                    BarChart {
                        title: Some("Render Pass Budget".to_string()),
                        unit: " ms".to_string(),
                        bars: vec![
                            ChartPoint::new("Layout", 1.2),
                            ChartPoint::new("Diff", 0.7),
                            ChartPoint::new("Paint", 2.1),
                            ChartPoint::new("Blur", 1.8),
                            ChartPoint::new("Comp", 0.9),
                        ],
                    }
                    DonutChart {
                        title: Some("Asset Memory Split".to_string()),
                        center_label: Some("MB".to_string()),
                        slices: vec![
                            DonutSlice::new("Sprites", 48.0, "#38bdf8"),
                            DonutSlice::new("Shaders", 22.0, "#6366f1"),
                            DonutSlice::new("Audio", 19.0, "#10b981"),
                            DonutSlice::new("Fonts", 11.0, "#f59e0b"),
                        ],
                    }
                }
            }
        }

        ControlSampleCard {
            full_span: true,
            title: "AudioWaveformScrubber (Loop In / Out & Playhead)".to_string(),
            description: "Drag anywhere across the mirrored SVG waveform peaks to scrub timecode, or drag the top Loop In / Out handles to adjust the active playback region.".to_string(),
            code: "AudioWaveformScrubber {\n    peaks,\n    duration_secs: 12.0,\n    current_time: play_time(),\n    loop_range: loop_win(),\n    on_scrub: Some(EventHandler::new(move |t| play_time.set(t))),\n}".to_string(),
            AudioWaveformScrubber {
                label: Some("Ambience_Synth_Master.wav".to_string()),
                peaks,
                duration_secs: 12.0,
                current_time: play_time(),
                loop_range: loop_win(),
                on_scrub: Some(EventHandler::new(move |t| play_time.set(t))),
                on_change_loop: Some(EventHandler::new(move |r| loop_win.set(r))),
            }
        }
    }
}

#[component]
pub fn KanbanAndVirtualLogDemoSection() -> Element {
    let mut columns = use_signal(|| {
        vec![
            KanbanColumn::new(
                "todo",
                "Backlog",
                "#38bdf8",
                vec![
                    KanbanCard::new("k1", "Add multi-node shader export", "Canvas", BadgeSeverity::Accent, "Sarah Lydia"),
                    KanbanCard::new("k2", "Verify Android 15 Material You", "Mobile", BadgeSeverity::Neutral, "Samira Khan"),
                ],
            ),
            KanbanColumn::new(
                "doing",
                "In Progress",
                "#f59e0b",
                vec![
                    KanbanCard::new("k3", "2D free-transform corner gizmo", "Studio", BadgeSeverity::Caution, "Alex Morgan"),
                ],
            ),
            KanbanColumn::new(
                "done",
                "Shipped",
                "#10b981",
                vec![
                    KanbanCard::new("k4", "Windows WinRT system accent sync", "Theme", BadgeSeverity::Success, "Sarah Lydia"),
                    KanbanCard::new("k5", "Keyed toast stack motion", "Feedback", BadgeSeverity::Success, "Devon Park"),
                ],
            ),
        ]
    });

    let logs = use_hook(|| {
        (0..10_000)
            .map(|i| {
                let sev = match i % 17 {
                    0 => StatusSeverity::Error,
                    5 | 11 => StatusSeverity::Warning,
                    _ => StatusSeverity::Informational,
                };
                let sub = match i % 4 {
                    0 => "renderer",
                    1 => "vdom",
                    2 => "audio",
                    _ => "assets",
                };
                VirtualLogEntry::new(
                    i,
                    format!("00:{:02}:{:02}", (i / 60) % 60, i % 60),
                    sev,
                    sub,
                    format!("Frame #{i} processed clean patch batch in 0.42ms (60fps budget ok)"),
                )
            })
            .collect::<Vec<_>>()
    });

    rsx! {
        ControlSampleCard {
            full_span: true,
            title: "KanbanBoard (Drag & Drop Cards Across Columns)".to_string(),
            description: "Press and drag any task card across columns or between siblings with live drop-slot placeholders.".to_string(),
            code: "KanbanBoard {\n    columns: columns(),\n    on_change: Some(EventHandler::new(move |next| columns.set(next))),\n}".to_string(),
            KanbanBoard {
                columns: columns(),
                on_change: Some(EventHandler::new(move |next| columns.set(next))),
            }
        }

        ControlSampleCard {
            full_span: true,
            title: "LogConsoleViewer & VirtualScrollList (10,000 Rows at 60 FPS)".to_string(),
            description: "Windowed virtual scrolling mounts only ~14 visible DOM rows out of 10,000 entries, with instant severity chips and substring search.".to_string(),
            code: "LogConsoleViewer { entries: logs_10k, viewport_height_px: 250.0 }".to_string(),
            LogConsoleViewer {
                entries: logs.clone(),
                viewport_height_px: 250.0,
            }
        }
    }
}
