use connect_widgets::{
    use_toast, Avatar, AvatarGroup, BadgeSeverity, BeforeAfterSlider, Button, ButtonVariant,
    ControlSize, EmptyState, FileDropzone, IconName, InfoBadge, InfoBar, PresenceStatus,
    ProgressBar, ProgressRing, SectionHeader, Skeleton, Slider, StatusSeverity, Toaster,
};
use dioxus::prelude::*;

use crate::sample_card::{ControlSampleCard, SampleGrid};

#[component]
fn CenteredToasterDemoButton() -> Element {
    let mut toaster = use_toast();
    rsx! {
        Button {
            size: ControlSize::Sm,
            variant: ButtonVariant::Standard,
            onclick: move |_| {
                toaster.push("Centered compact toaster", None, StatusSeverity::Informational);
            },
            "Center Toaster"
        }
    }
}

#[component]
pub fn FeedbackPage() -> Element {
    let mut toast = use_toast();
    let mut progress = use_signal(|| 64.0_f64);
    let mut indeterminate = use_signal(|| false);
    let mut split_pct = use_signal(|| 52.0_f64);
    let mut last_file: Signal<Option<String>> = use_signal(|| None);

    let mode_lbl = if indeterminate() { "Determinate" } else { "Indeterminate" };
    let empty_desc = match last_file() {
        Some(f) => format!("Selected: {f}"),
        None => "No files queued.".to_string(),
    };

    rsx! {
        div {
            class: "cw-stack-lg cw-w-full",
            SectionHeader { title: "Feedback & Status".to_string() }

            SampleGrid {
                ControlSampleCard {
                    title: "InfoBar & ToastProvider".to_string(),
                    code: "let mut toast = use_toast();\ntoast.push_with_action(\"Saved\", Some(\"Synced.\".into()), StatusSeverity::Success, Some(\"Undo\".into()));".to_string(),
                    div {
                        class: "cw-stack-sm cw-w-full",
                        InfoBar {
                            severity: StatusSeverity::Informational,
                            title: "Update Ready".to_string(),
                            message: "Workspace checks completed.".to_string(),
                            action: Some(rsx! {
                                div {
                                    class: "cw-row",
                                    Button {
                                        size: ControlSize::Sm,
                                        variant: ButtonVariant::Accent,
                                        onclick: move |_| {
                                            toast.push_with_action(
                                                "Notification",
                                                Some("Actionable toast message.".into()),
                                                StatusSeverity::Success,
                                                Some("Dismiss".into()),
                                            );
                                        },
                                        "Push Toast"
                                    }
                                    Button {
                                        size: ControlSize::Sm,
                                        variant: ButtonVariant::Subtle,
                                        onclick: move |_| toast.clear_all(),
                                        "Clear"
                                    }
                                    Toaster {
                                        CenteredToasterDemoButton {}
                                    }
                                }
                            }),
                        }
                        InfoBar {
                            severity: StatusSeverity::Success,
                            title: "Build Passed".to_string(),
                            message: "All targets compiled cleanly.".to_string(),
                        }
                        InfoBar {
                            severity: StatusSeverity::Warning,
                            title: "Cache Notice".to_string(),
                            message: "82% of build cache utilized.".to_string(),
                        }
                        InfoBar {
                            severity: StatusSeverity::Error,
                            title: "Connection Lost".to_string(),
                            message: "Retrying stream.".to_string(),
                        }
                    }
                }

                ControlSampleCard {
                    title: "ProgressBar, ProgressRing & InfoBadge".to_string(),
                    options_slot: Some(rsx! {
                        div {
                            class: "cw-stack-sm",
                            Slider {
                                label: Some("Value".to_string()),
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
                        "ProgressBar {{ value: {:.0}, indeterminate: {}, show_value_label: true }}",
                        progress(),
                        indeterminate()
                    ),
                    div {
                        class: "cw-stack-md cw-w-full",
                        ProgressBar {
                            label: Some("Compilation".to_string()),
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
                            hint: "Select a file".to_string(),
                            on_file_selected: move |name: String| {
                                last_file.set(Some(name.clone()));
                                toast.push("File Selected", Some(name), StatusSeverity::Informational);
                            },
                        }
                    }
                }

                ControlSampleCard {
                    full_span: true,
                    title: "BeforeAfterSlider".to_string(),
                    code: "BeforeAfterSlider {\n    split_pct: split_pct(),\n    before_label: \"Wireframe\".into(),\n    after_label: \"Shaded\".into(),\n    before_slot: rsx! { Before {} },\n    after_slot: rsx! { After {} },\n}".to_string(),
                    BeforeAfterSlider {
                        split_pct: split_pct(),
                        height_px: 200.0,
                        before_label: "Wireframe".to_string(),
                        after_label: "Shaded".to_string(),
                        on_change: Some(EventHandler::new(move |p| split_pct.set(p))),
                        before_slot: rsx! {
                            div {
                                style: "width:100%;height:100%;background:repeating-linear-gradient(45deg,#1e293b 0px,#1e293b 12px,#0f172a 12px,#0f172a 24px);\
                                        display:flex;align-items:center;justify-content:center;padding:24px;",
                                div {
                                    style: "padding:14px 24px;border-radius:14px;border:1.5px dashed #64748b;background:#0f172a;color:#cbd5e1;font-weight:700;",
                                    "Pass A · Wireframe"
                                }
                            }
                        },
                        after_slot: rsx! {
                            div {
                                style: "width:100%;height:100%;background:radial-gradient(circle at 30% 35%,rgba(var(--cw-accent-rgb),0.45),transparent 58%),\
                                        radial-gradient(circle at 75% 68%,rgba(56,189,248,0.38),transparent 55%),var(--cw-bg-app);\
                                        display:flex;align-items:center;justify-content:center;padding:24px;",
                                div {
                                    class: "cw-flyout cw-stack-xs",
                                    style: "padding:14px 24px;border-radius:16px;align-items:center;",
                                    InfoBadge { value: "PASS B".to_string(), severity: BadgeSeverity::Accent }
                                    div { class: "cw-text-fg", style: "font-size:14px;font-weight:800;", "Shaded Output" }
                                }
                            }
                        },
                    }
                }
            }
        }
    }
}
