use connect_widgets::{
    ActivityHeatmap, AutoSuggestBox, CalendarView, CronScheduleBuilder, DatePicker,
    DateRangePicker, DateRangeValue, FloatingDateTimePicker, HeatmapDay, IconName, Kbd, NumberBox,
    PasswordBox, PinInput, PomodoroTimerCard, SectionHeader, SuggestionItem, TagInput, TextArea,
    TextBox, TimePicker, TimezoneWorldClockStrip, ToggleSwitch,
};
use dioxus::prelude::*;

use crate::sample_card::{ControlSampleCard, SampleGrid};

#[component]
pub fn TextFieldsPage() -> Element {
    let mut email = use_signal(|| "maintainer@example.dev".to_string());
    let mut secret = use_signal(|| "CorrectHorseBatteryStaple".to_string());
    let mut query = use_signal(String::new);
    let mut replicas = use_signal(|| 4.0_f64);
    let mut release_tags = use_signal(|| {
        vec![
            "dioxus-0.6".to_string(),
            "frosted-glass".to_string(),
            "wasm".to_string(),
        ]
    });
    let mut pin_code = use_signal(|| "4829".to_string());
    let mut pin_masked = use_signal(|| false);
    let mut notes = use_signal(|| {
        "Reusable cross-platform glassmorphic input controls with clean focus glow rings.".to_string()
    });

    rsx! {
        div {
            class: "cw-stack-lg cw-w-full",
            SectionHeader {
                title: "Text & Fields".to_string(),
                subtitle: Some("Text inputs, revealable password boxes, auto-suggest search, numeric steppers, text areas, and shortcut badges.".to_string()),
            }

            SampleGrid {
                ControlSampleCard {
                    title: "TextBox & PasswordBox".to_string(),
                    description: "Supports leading icons, one-click clear button, helper/validation states, and password visibility toggle.".to_string(),
                    code: "TextBox {\n    label: Some(\"Email\".into()),\n    clearable: true,\n    left_icon: Some(IconName::Mail),\n    value: email(),\n    on_change: move |v| email.set(v),\n}".to_string(),
                    div {
                        class: "cw-grid-2",
                        TextBox {
                            label: Some("Maintainer Email".to_string()),
                            clearable: true,
                            left_icon: Some(IconName::Mail),
                            helper_text: Some("Notifications route to this address.".to_string()),
                            value: email(),
                            on_change: move |v| email.set(v),
                        }
                        PasswordBox {
                            label: Some("API Signing Key".to_string()),
                            left_icon: Some(IconName::Lock),
                            helper_text: Some("Click the eye icon to inspect characters.".to_string()),
                            value: secret(),
                            on_change: move |v| secret.set(v),
                        }
                    }
                }

                ControlSampleCard {
                    title: "AutoSuggestBox & NumberBox".to_string(),
                    description: "Live filtered suggestion flyout and clamped numeric stepper.".to_string(),
                    code: "NumberBox {\n    label: Some(\"Worker Replicas\".into()),\n    value: replicas(),\n    min: 1.0,\n    max: 32.0,\n    on_change: move |v| replicas.set(v),\n}".to_string(),
                    div {
                        class: "cw-grid-2",
                        AutoSuggestBox {
                            label: Some("Search Component Catalog".to_string()),
                            placeholder: "Try ResizableWindow or DataTable...".to_string(),
                            value: query(),
                            on_change: move |v| query.set(v),
                            suggestions: vec![
                                SuggestionItem::new("1", "ResizableWindow").with_subtitle("8-way desktop glass window"),
                                SuggestionItem::new("2", "FloatingWindow").with_subtitle("Draggable utility window"),
                                SuggestionItem::new("3", "NavigationView").with_subtitle("Collapsible app shell"),
                                SuggestionItem::new("4", "DataTable").with_subtitle("Sortable & selectable table"),
                            ],
                        }
                        NumberBox {
                            label: Some("Worker Replicas".to_string()),
                            value: replicas(),
                            min: 1.0,
                            max: 32.0,
                            step: 1.0,
                            on_change: move |v| replicas.set(v),
                        }
                    }
                }

                ControlSampleCard {
                    title: "TagInput & PinInput".to_string(),
                    description: "Interactive multi-chip tag entry (Enter or comma to append, Backspace to pop) and segmented OTP/PIN verification cells.".to_string(),
                    code: "TagInput { label: Some(\"Targets\".into()), tags: tags(), max_tags: Some(6), on_change: move |t| tags.set(t) }\nPinInput { label: Some(\"Verification Code\".into()), length: 6, value: pin(), on_change: move |v| pin.set(v) }".to_string(),
                    div {
                        class: "cw-grid-2",
                        TagInput {
                            label: Some("Release Tags".to_string()),
                            tags: release_tags(),
                            max_tags: Some(6),
                            on_change: move |next| release_tags.set(next),
                        }
                        div {
                            class: "cw-stack-sm",
                            PinInput {
                                label: Some("2FA Verification Code".to_string()),
                                length: 6,
                                masked: pin_masked(),
                                value: pin_code(),
                                on_change: move |next| pin_code.set(next),
                            }
                            ToggleSwitch {
                                small: true,
                                checked: pin_masked(),
                                on_toggle: move |v| pin_masked.set(v),
                                on_label: Some("Masked digits".to_string()),
                                off_label: Some("Plain digits".to_string()),
                            }
                        }
                    }
                }

                ControlSampleCard {
                    full_span: true,
                    title: "TextArea & Kbd".to_string(),
                    description: "Multi-line text field with live character counter alongside tactile keyboard shortcut keycaps.".to_string(),
                    code: "TextArea {\n    label: Some(\"Release Notes\".into()),\n    max_length: Some(240),\n    show_count: true,\n    value: notes(),\n    on_change: move |v| notes.set(v),\n}".to_string(),
                    div {
                        class: "cw-stack-md cw-w-full",
                        TextArea {
                            label: Some("Release Notes".to_string()),
                            max_length: Some(240),
                            show_count: true,
                            value: notes(),
                            on_change: move |v| notes.set(v),
                        }
                        div {
                            class: "cw-row-wrap cw-text-xs cw-text-muted",
                            span { "Command Palette Shortcut:" }
                            Kbd { "Ctrl" }
                            span { "+" }
                            Kbd { "Shift" }
                            span { "+" }
                            Kbd { "P" }
                        }
                    }
                }

                crate::pages::text_studio_demo::TextStudioDemoSection {}

                crate::pages::terminal_env_demo::TerminalEnvDemoSection {}
            }
        }
    }
}

#[component]
pub fn DateTimePage() -> Element {
    let mut iso = use_signal(|| "2026-12-20T14:30:00Z".to_string());
    let mut date_range = use_signal(|| DateRangeValue::new("2026-12-08", "2026-12-19"));
    let mut cron_expr = use_signal(|| "*/15 9-17 * * 1-5".to_string());

    let heatmap_days: Vec<HeatmapDay> = (0..140)
        .map(|i| {
            let count = match (i * 7 + 3) % 11 {
                0 | 3 => 0,
                1 | 4 => 3,
                2 | 6 => 8,
                5 | 8 => 14,
                _ => 21,
            };
            HeatmapDay::new(format!("Day {}", i + 1), count)
        })
        .collect();

    rsx! {
        div {
            class: "cw-stack-lg cw-w-full",
            SectionHeader {
                title: "Date & Time".to_string(),
                subtitle: Some("Pure-Rust calendar grids, anchored date/time selectors, and combined datetime pickers.".to_string()),
            }

            SampleGrid {
                ControlSampleCard {
                    title: "DatePicker, TimePicker & FloatingDateTimePicker".to_string(),
                    description: "Anchored calendar and 12-hour scrollable time columns synchronized to ISO-8601 timestamps.".to_string(),
                    code: "DatePicker { label: Some(\"Release Date\".into()), value_iso: iso(), on_change_iso: move |v| iso.set(v) }\nTimePicker { label: Some(\"Window Start\".into()), value_iso: iso(), on_change_iso: move |v| iso.set(v) }".to_string(),
                    div {
                        class: "cw-grid-3",
                        DatePicker {
                            label: Some("Release Date".to_string()),
                            value_iso: iso(),
                            on_change_iso: move |v| iso.set(v),
                        }
                        TimePicker {
                            label: Some("Window Start".to_string()),
                            value_iso: iso(),
                            on_change_iso: move |v| iso.set(v),
                        }
                        div {
                            class: "cw-stack-xs",
                            span { class: "cw-field-label", "Combined Date & Time" }
                            FloatingDateTimePicker {
                                value_iso: iso(),
                                on_change_iso: move |v| iso.set(v),
                            }
                        }
                    }
                }

                ControlSampleCard {
                    title: "CalendarView".to_string(),
                    description: "Inline month and year calendar grid with quick Today jump.".to_string(),
                    code: "CalendarView {\n    value_iso: iso(),\n    on_change_iso: move |v| iso.set(v),\n}".to_string(),
                    CalendarView {
                        value_iso: iso(),
                        on_change_iso: move |v| iso.set(v),
                        done_label: "Reset".to_string(),
                    }
                }

                ControlSampleCard {
                    full_span: true,
                    title: "DateRangePicker & ActivityHeatmap".to_string(),
                    description: "Click start and end dates (or quick sprint presets) on DateRangePicker, and inspect 20-week accent-tinted contribution intensity on ActivityHeatmap.".to_string(),
                    code: "DateRangePicker { value: date_range(), on_change: move |r| date_range.set(r) }\nActivityHeatmap { title: \"Studio Commits\".into(), unit_label: \"commits\".into(), days }".to_string(),
                    div {
                        class: "cw-grid-2 cw-w-full",
                        DateRangePicker {
                            value: date_range(),
                            on_change: move |r| date_range.set(r),
                        }
                        ActivityHeatmap {
                            title: "Render & Commit Activity (20 Weeks)".to_string(),
                            unit_label: "commits".to_string(),
                            days: heatmap_days,
                        }
                    }
                }

                ControlSampleCard {
                    title: "PomodoroTimerCard (Circular SVG Focus & Sprint Timer)".to_string(),
                    description: "Radial SVG countdown ring with Focus 25m / Break 5m / Rest 15m presets, minute stepper, and session counter.".to_string(),
                    code: "PomodoroTimerCard { completed_sessions: 3 }".to_string(),
                    PomodoroTimerCard { completed_sessions: 3 }
                }

                ControlSampleCard {
                    title: "CronScheduleBuilder (5-Field Schedule Composer)".to_string(),
                    description: "Interactive 5-slot cron editor with presets and live plain-English schedule translation.".to_string(),
                    code: "CronScheduleBuilder { expression: cron(), on_change: Some(EventHandler::new(move |e| cron.set(e))) }".to_string(),
                    CronScheduleBuilder {
                        expression: cron_expr(),
                        on_change: Some(EventHandler::new(move |next| cron_expr.set(next))),
                    }
                }

                ControlSampleCard {
                    full_span: true,
                    title: "TimezoneWorldClockStrip (Synchronized to ISO-8601 Picker Above)".to_string(),
                    description: "Displays global studio hubs with day/night indicators and Prev/Same/Next Day wrap tracking.".to_string(),
                    code: "TimezoneWorldClockStrip { utc_iso: iso() }".to_string(),
                    TimezoneWorldClockStrip { utc_iso: iso() }
                }
            }
        }
    }
}
