use connect_widgets::{
    BadgeSeverity, BarChart, ChartPoint, DonutChart, DonutSlice, GaugeMeter, IconName, KanbanBoard,
    KanbanCard, KanbanColumn, LineAreaChart, LogConsoleViewer, StatCard, StatusSeverity, Timeline,
    TimelineItem, TrendDirection, VirtualLogEntry,
};
use dioxus::prelude::*;

use crate::sample_card::ControlSampleCard;

#[component]
pub fn ChartsAndTelemetrySection() -> Element {
    rsx! {
        ControlSampleCard {
            full_span: true,
            title: "LineAreaChart, BarChart, DonutChart & GaugeMeter".to_string(),
            code: "LineAreaChart { title: Some(\"Throughput\".into()), points, unit: \" fps\".into() }\nBarChart { title: Some(\"Pass Budget\".into()), bars, unit: \" ms\".into() }\nDonutChart { title: Some(\"Memory\".into()), slices }".to_string(),
            div {
                class: "cw-stack-md cw-w-full",
                LineAreaChart {
                    title: Some("Frame Throughput".to_string()),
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
                        title: Some("Pass Budget".to_string()),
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
                        title: Some("Asset Memory".to_string()),
                        center_label: Some("MB".to_string()),
                        slices: vec![
                            DonutSlice::new("Sprites", 48.0, "#38bdf8"),
                            DonutSlice::new("Shaders", 22.0, "#6366f1"),
                            DonutSlice::new("Audio", 19.0, "#10b981"),
                            DonutSlice::new("Fonts", 11.0, "#f59e0b"),
                        ],
                    }
                }
                div {
                    class: "cw-grid-3",
                    GaugeMeter {
                        label: "GPU Budget".to_string(),
                        value: 5.4,
                        min: 0.0,
                        max: 16.6,
                        unit: " ms".to_string(),
                        subtitle: Some("60 FPS".to_string()),
                    }
                    GaugeMeter {
                        label: "VRAM Pool".to_string(),
                        value: 81.0,
                        min: 0.0,
                        max: 100.0,
                        unit: "%".to_string(),
                        subtitle: Some("Warning".to_string()),
                    }
                    GaugeMeter {
                        label: "DSP Headroom".to_string(),
                        value: 34.0,
                        min: 0.0,
                        max: 100.0,
                        unit: "%".to_string(),
                        subtitle: Some("Nominal".to_string()),
                    }
                }
            }
        }

        ControlSampleCard {
            full_span: true,
            title: "StatCard, Sparkline & Timeline".to_string(),
            code: "StatCard {\n    title: \"Frame Latency\",\n    value: \"1.8 ms\",\n    delta: Some(\"+18%\".into()),\n    trend: TrendDirection::Up,\n    sparkline: Some(vec![18.0, 24.0, 31.0, 44.0, 52.0]),\n}".to_string(),
            div {
                class: "cw-grid-2",
                div {
                    class: "cw-stack-md",
                    StatCard {
                        title: "Patch Latency".to_string(),
                        value: "1.8 ms".to_string(),
                        delta: Some("+18%".to_string()),
                        trend: TrendDirection::Up,
                        icon: Some(IconName::Rocket),
                        sparkline: Some(vec![18.0, 24.0, 22.0, 31.0, 36.0, 44.0, 52.0]),
                    }
                    StatCard {
                        title: "Stylesheet Size".to_string(),
                        value: "21.4 kB".to_string(),
                        delta: Some("Self-contained".to_string()),
                        trend: TrendDirection::Neutral,
                        icon: Some(IconName::Layers),
                        sparkline: Some(vec![20.0, 20.5, 21.0, 21.1, 21.4, 21.4]),
                    }
                }
                Timeline {
                    items: vec![
                        TimelineItem::new("e1", "Release v0.49.0 Tagged", "Just now")
                            .with_description("Domain module layout and streamlined gallery.")
                            .with_severity(BadgeSeverity::Success)
                            .with_icon(IconName::Check),
                        TimelineItem::new("e2", "Keyboard Navigation Verified", "12m ago")
                            .with_description("Focus rings and Escape dismissal active.")
                            .with_severity(BadgeSeverity::Accent)
                            .with_icon(IconName::Sparkles),
                        TimelineItem::new("e3", "Workspace Hygiene Check", "28m ago")
                            .with_description("All source modules within 560-line modular cap.")
                            .with_severity(BadgeSeverity::Neutral),
                    ],
                }
            }
        }
    }
}

#[component]
pub fn KanbanAndVirtualLogSection() -> Element {
    let mut columns = use_signal(|| {
        vec![
            KanbanColumn::new(
                "todo",
                "Backlog",
                "#38bdf8",
                vec![
                    KanbanCard::new("k1", "Multi-node shader export", "Canvas", BadgeSeverity::Accent, "Sarah Lydia"),
                    KanbanCard::new("k2", "Android 15 dynamic accent", "Mobile", BadgeSeverity::Neutral, "Samira Khan"),
                ],
            ),
            KanbanColumn::new(
                "doing",
                "In Progress",
                "#f59e0b",
                vec![
                    KanbanCard::new("k3", "2D free-transform gizmo", "Studio", BadgeSeverity::Caution, "Alex Morgan"),
                ],
            ),
            KanbanColumn::new(
                "done",
                "Shipped",
                "#10b981",
                vec![
                    KanbanCard::new("k4", "Windows WinRT accent sync", "Theme", BadgeSeverity::Success, "Sarah Lydia"),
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
                    format!("Frame #{i} processed clean patch batch in 0.42ms"),
                )
            })
            .collect::<Vec<_>>()
    });

    rsx! {
        ControlSampleCard {
            full_span: true,
            title: "KanbanBoard".to_string(),
            code: "KanbanBoard {\n    columns: columns(),\n    on_change: Some(EventHandler::new(move |next| columns.set(next))),\n}".to_string(),
            KanbanBoard {
                columns: columns(),
                on_change: Some(EventHandler::new(move |next| columns.set(next))),
            }
        }

        ControlSampleCard {
            full_span: true,
            title: "LogConsoleViewer & VirtualScrollList".to_string(),
            code: "LogConsoleViewer { entries: logs_10k, viewport_height_px: 250.0 }".to_string(),
            LogConsoleViewer {
                entries: logs.clone(),
                viewport_height_px: 250.0,
            }
        }
    }
}
