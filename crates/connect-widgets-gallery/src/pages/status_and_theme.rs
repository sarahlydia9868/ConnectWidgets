use connect_widgets::{
    use_connect_theme, use_toast, Avatar, AvatarGroup, BadgeSeverity, Button, ButtonVariant,
    CodeBlock, ColorSwatchPicker, ControlSize, EmptyState, FileDropzone, GlassCard,
    GlassCustomizerPanel, IconName, InfoBadge, InfoBar, PresenceStatus, ProgressBar, ProgressRing,
    SectionHeader, SegmentedControl, Skeleton, Slider, StatCard, StatusSeverity, TabOption,
    ThemePreference, Timeline, TimelineItem, ToggleSwitchRow, TrendDirection,
};
use dioxus::prelude::*;

use crate::pages::studio_timeline_demo::StudioTimelineSampleCard;
use crate::sample_card::{ControlSampleCard, SampleGrid};

#[component]
pub fn StatusInfoPage() -> Element {
    let mut toast = use_toast();
    let mut progress = use_signal(|| 64.0_f64);
    let mut indeterminate = use_signal(|| false);
    let mut last_file: Signal<Option<String>> = use_signal(|| None);

    let mode_lbl = if indeterminate() {
        "Switch to Determinate"
    } else {
        "Switch to Indeterminate"
    };
    let empty_desc = match last_file() {
        Some(f) => format!("Last selected file: {f}"),
        None => "Select any file on the right to test.".to_string(),
    };

    rsx! {
        div {
            class: "cw-stack-lg cw-w-full",
            SectionHeader {
                title: "Status, Info & Media".to_string(),
                subtitle: Some("Severity alerts, live toast notifications, progress indicators, badges, avatars, skeletons, and dropzones.".to_string()),
            }

            SampleGrid {
                StudioTimelineSampleCard {}

                crate::pages::media_transport_demo::MediaTransportDemoSection {}

                crate::pages::charts_and_kanban_demo::ChartsWaveformDemoSection {}

                crate::pages::radar_metrics_demo::RadarMetricsDemoSection {}

                ControlSampleCard {
                    full_span: true,
                    title: "StatCard, Sparkline & Timeline".to_string(),
                    description: "Pure-RSX vector sparklines inside KPI telemetry cards paired with a chronological activity timeline.".to_string(),
                    code: "StatCard {\n    title: \"Frame Latency\",\n    value: \"1.8 ms\",\n    delta: Some(\"-14%\".into()),\n    trend: TrendDirection::Up,\n    sparkline: Some(vec![3.1, 2.8, 2.5, 2.2, 1.9, 1.8]),\n}".to_string(),
                    div {
                        class: "cw-grid-2",
                        div {
                            class: "cw-stack-md",
                            StatCard {
                                title: "VirtualDom Patch Latency".to_string(),
                                value: "1.8 ms".to_string(),
                                delta: Some("+18% faster".to_string()),
                                trend: TrendDirection::Up,
                                subtitle: Some("vs previous build".to_string()),
                                icon: Some(IconName::Rocket),
                                sparkline: Some(vec![18.0, 24.0, 22.0, 31.0, 36.0, 44.0, 52.0]),
                            }
                            StatCard {
                                title: "Embedded Stylesheet Footprint".to_string(),
                                value: "21.4 kB".to_string(),
                                delta: Some("Zero Node".to_string()),
                                trend: TrendDirection::Neutral,
                                subtitle: Some("self-contained CSS".to_string()),
                                icon: Some(IconName::Layers),
                                sparkline: Some(vec![20.0, 20.5, 21.0, 21.1, 21.4, 21.4]),
                            }
                        }
                        Timeline {
                            items: vec![
                                TimelineItem::new("e1", "Release v0.3.0 Tagged", "Just now")
                                    .with_description("Added CommandPalette, Stepper, ResizableSplitPane, and telemetry widgets.")
                                    .with_severity(BadgeSeverity::Success)
                                    .with_icon(IconName::Check),
                                TimelineItem::new("e2", "Keyboard Navigation Verified", "12m ago")
                                    .with_description("Focus-visible rings and Escape dismissal active across overlays.")
                                    .with_severity(BadgeSeverity::Accent)
                                    .with_icon(IconName::Sparkles),
                                TimelineItem::new("e3", "Workspace Hygiene Check", "28m ago")
                                    .with_description("All source modules within 560-line modular cap.")
                                    .with_severity(BadgeSeverity::Neutral),
                            ],
                        }
                    }
                }

                ControlSampleCard {
                    title: "InfoBar & Toast Notifications".to_string(),
                    description: "Inline contextual status bars across four severities plus stacked floating toasts with optional action buttons.".to_string(),
                    code: "let mut toast = use_toast();\ntoast.push_with_action(\"Saved\", Some(\"Changes synced.\".into()), StatusSeverity::Success, Some(\"Acknowledge\".into()));".to_string(),
                    div {
                        class: "cw-stack-sm cw-w-full",
                        InfoBar {
                            severity: StatusSeverity::Informational,
                            title: "System Update".to_string(),
                            message: "Design tokens ready for cross-platform builds.".to_string(),
                            action: Some(rsx! {
                                div {
                                    class: "cw-row",
                                    Button {
                                        size: ControlSize::Sm,
                                        variant: ButtonVariant::Accent,
                                        onclick: move |_| {
                                            toast.push_with_action(
                                                "Toast Dispatched",
                                                Some("Stacked glass notification with action.".into()),
                                                StatusSeverity::Success,
                                                Some("Acknowledge".into()),
                                            );
                                        },
                                        "Trigger Toast"
                                    }
                                    Button {
                                        size: ControlSize::Sm,
                                        variant: ButtonVariant::Subtle,
                                        onclick: move |_| toast.clear_all(),
                                        "Clear"
                                    }
                                }
                            }),
                        }
                        InfoBar {
                            severity: StatusSeverity::Success,
                            title: "Verification Passed".to_string(),
                            message: "All unit and VirtualDom render checks green.".to_string(),
                        }
                        InfoBar {
                            severity: StatusSeverity::Warning,
                            title: "Quota Notice".to_string(),
                            message: "82% of hourly build cache utilized.".to_string(),
                        }
                        InfoBar {
                            severity: StatusSeverity::Error,
                            title: "Stream Paused".to_string(),
                            message: "Reconnecting telemetry channel.".to_string(),
                        }
                    }
                }

                ControlSampleCard {
                    title: "ProgressBar, ProgressRing & InfoBadge".to_string(),
                    description: "Determinate and indeterminate linear/circular progress controls and numeric badges.".to_string(),
                    options_slot: Some(rsx! {
                        div {
                            class: "cw-stack-sm",
                            Slider {
                                label: Some("Progress Value".to_string()),
                                value_label: Some(format!("{}%", progress() as i32)),
                                min: 0.0,
                                max: 100.0,
                                value: progress(),
                                on_change: move |v| progress.set(v),
                            }
                            Button {
                                size: ControlSize::Sm,
                                variant: ButtonVariant::Standard,
                                onclick: move |_| indeterminate.set(!indeterminate()),
                                "{mode_lbl}"
                            }
                        }
                    }),
                    code: format!(
                        "ProgressBar {{ label: Some(\"Compilation\".into()), value: {:.0}, indeterminate: {}, show_value_label: true }}",
                        progress(),
                        indeterminate()
                    ),
                    div {
                        class: "cw-stack-md cw-w-full",
                        ProgressBar {
                            label: Some("Crate Compilation".to_string()),
                            value: progress(),
                            indeterminate: indeterminate(),
                            show_value_label: true,
                        }
                        div {
                            class: "cw-row-wrap",
                            style: "gap:16px;",
                            ProgressRing {
                                value: progress(),
                                indeterminate: indeterminate(),
                                size_px: 42,
                            }
                            InfoBadge { value: "14", severity: BadgeSeverity::Accent }
                            InfoBadge { value: "OK", severity: BadgeSeverity::Success }
                            InfoBadge { value: "3", severity: BadgeSeverity::Caution }
                            InfoBadge { value: "99", severity: BadgeSeverity::Critical }
                        }
                    }
                }

                ControlSampleCard {
                    full_span: true,
                    title: "Avatar, Skeleton, EmptyState & FileDropzone".to_string(),
                    description: "Presence avatars, shimmer loading placeholders, empty states, and file upload.".to_string(),
                    code: "AvatarGroup { names: users, max: 3 }\nSkeleton { style: \"height:14px;width:180px;\".into() }\nFileDropzone { on_file_selected: move |name| {} }".to_string(),
                    div {
                        class: "cw-grid-2",
                        div {
                            class: "cw-stack-md",
                            div {
                                class: "cw-row",
                                style: "gap:16px;",
                                Avatar {
                                    name: "Sarah Lydia".to_string(),
                                    size_px: 44,
                                    status: Some(PresenceStatus::Online),
                                }
                                AvatarGroup {
                                    names: vec![
                                        "Sarah Lydia".into(),
                                        "Alex Morgan".into(),
                                        "Devon Park".into(),
                                        "Samira Khan".into(),
                                        "Chris Lee".into(),
                                    ],
                                    max: 3,
                                }
                            }
                            div {
                                class: "cw-card cw-row",
                                style: "border-radius:16px;padding:14px;gap:12px;",
                                Skeleton { circle: true, style: "width:36px;height:36px;flex-shrink:0;".to_string() }
                                div {
                                    class: "cw-stack-xs cw-flex-1",
                                    Skeleton { style: "height:13px;width:60%;".to_string() }
                                    Skeleton { style: "height:11px;width:40%;".to_string() }
                                }
                            }
                            EmptyState {
                                icon: Some(IconName::Inbox),
                                title: "No Queued Jobs".to_string(),
                                description: empty_desc,
                            }
                        }

                        FileDropzone {
                            hint: "Select any local file to dispatch a toast".to_string(),
                            on_file_selected: move |name: String| {
                                last_file.set(Some(name.clone()));
                                toast.push(
                                    "File Selected",
                                    Some(name),
                                    StatusSeverity::Informational,
                                );
                            },
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn ThemingPage() -> Element {
    let mut theme = use_connect_theme();
    let current_pref = (*theme.mode_preference.read()).as_str().to_string();
    let accent_hex = theme.accent_hex.read().clone();
    let is_auto_accent = *theme.auto_accent.read();
    let sys_accent = theme.system_accent_hex.read().clone();
    let palette = theme.palette();

    let auto_subtitle = match &sys_accent {
        Some(hex) => format!(
            "Automatically follow the OS accent color from Windows UISettings and Android Material You (Detected: {}).",
            hex.to_ascii_uppercase()
        ),
        None => "Automatically follow the OS accent color from Windows UISettings and Android Material You / AccentColor.".to_string(),
    };

    let tokens = [
        ("--cw-accent-primary", palette.primary.clone()),
        ("--cw-accent-light", palette.light.clone()),
        ("--cw-accent-soft", palette.soft.clone()),
        ("--cw-accent-dark", palette.dark.clone()),
        ("--cw-accent-border", palette.border.clone()),
    ];

    rsx! {
        div {
            class: "cw-stack-lg cw-w-full",
            SectionHeader {
                title: "Theming & Design Tokens".to_string(),
                subtitle: Some("Switch dark and light frosted glass modes, sync Windows & Android system accent colors, and inspect synthesized CSS custom properties.".to_string()),
            }

            GlassCard {
                style: "border-radius:26px;padding:26px 28px;".to_string(),
                div {
                    class: "cw-stack-lg",
                    div {
                        class: "cw-row-between",
                        div {
                            div { class: "cw-text-sm cw-text-fg", style: "font-weight:700;", "Surface Mode" }
                            p { class: "cw-text-xs cw-text-muted", style: "margin-top:2px;", "Every component and floating window adapts automatically via semantic CSS variables." }
                        }
                        SegmentedControl {
                            options: vec![
                                TabOption::new("dark", "Dark").with_icon(IconName::Moon),
                                TabOption::new("light", "Light").with_icon(IconName::Sun),
                                TabOption::new("auto", "Auto (System)").with_icon(IconName::Sparkles),
                            ],
                            value: current_pref,
                            on_change: move |m: String| {
                                theme.set_mode_preference(ThemePreference::from_id(&m));
                            },
                        }
                    }

                    div {
                        class: "cw-card",
                        style: "border-radius:16px;padding:14px 18px;",
                        ToggleSwitchRow {
                            title: "Reduced Motion".to_string(),
                            subtitle: Some("Disable spring entrance animations and sliding tab transitions across the theme scope.".to_string()),
                            checked: *theme.reduced_motion.read(),
                            on_toggle: move |next| theme.reduced_motion.set(next),
                        }
                    }

                    div {
                        class: "cw-card",
                        style: "border-radius:16px;padding:14px 18px;",
                        ToggleSwitchRow {
                            title: "Auto System Accent (Windows & Android)".to_string(),
                            subtitle: Some(auto_subtitle),
                            checked: is_auto_accent,
                            on_toggle: move |next| theme.set_auto_accent(next),
                        }
                    }

                    GlassCustomizerPanel {}

                    ColorSwatchPicker {
                        label: "Accent Color Palette".to_string(),
                        value: accent_hex.clone(),
                        auto_accent: Some(is_auto_accent),
                        system_accent_hex: sys_accent,
                        on_toggle_auto_accent: Some(EventHandler::new(move |next| {
                            theme.set_auto_accent(next);
                        })),
                        on_change: move |hex| theme.set_custom_accent(hex),
                    }

                    div {
                        class: "cw-grid-5",
                        for (name, hex) in tokens.iter() {
                            div {
                                key: "{name}",
                                class: "cw-card cw-stack-xs",
                                style: "border-radius:16px;padding:12px;",
                                div {
                                    style: "height:32px;border-radius:10px;background:{hex};border:1px solid rgba(0,0,0,0.18);",
                                }
                                div { class: "cw-mono cw-text-xs cw-text-fg cw-truncate", style: "font-weight:600;", "{name}" }
                                div { class: "cw-mono cw-text-xs cw-text-muted", style: "text-transform:uppercase;", "{hex}" }
                            }
                        }
                    }

                    CodeBlock {
                        language: "rust".to_string(),
                        code: format!(
                            "ConnectThemeProvider {{\n    default_mode: ThemeMode::{:?},\n    default_auto_accent: {},\n    default_accent_hex: \"{}\".to_string(),\n    App {}\n}}",
                            *theme.mode.read(),
                            is_auto_accent,
                            accent_hex,
                            "{}"
                        ),
                    }
                }
            }
        }
    }
}
