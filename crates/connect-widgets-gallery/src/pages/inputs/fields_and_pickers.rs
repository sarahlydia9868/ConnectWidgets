use connect_widgets::{
    validate_field, ActivityHeatmap, AutoSuggestBox, Button, ButtonVariant, CalendarView,
    ComboBox, ControlSize, DatePicker, DateRangePicker, DateRangeValue, FloatingDateTimePicker,
    Form, FormField, HeatmapDay, IconName, Kbd, NumberBox, PasswordBox, PinInput, SelectOption,
    SuggestionItem, TagInput, TextArea, TextBox, TimePicker, ToggleSwitch, ValidationRule,
};
use dioxus::prelude::*;

use crate::sample_card::{ControlSampleCard, SampleGrid};

#[component]
pub fn FieldsAndPickersSection() -> Element {
    let mut email = use_signal(|| "maintainer@example.dev".to_string());
    let mut secret = use_signal(|| "CorrectHorseBatteryStaple".to_string());
    let mut query = use_signal(String::new);
    let mut replicas = use_signal(|| 4.0_f64);
    let mut release_tags = use_signal(|| {
        vec![
            "dioxus-0.6".to_string(),
            "desktop".to_string(),
            "wasm".to_string(),
        ]
    });
    let mut pin_code = use_signal(|| "4829".to_string());
    let mut pin_masked = use_signal(|| false);
    let mut notes = use_signal(|| "Cross-platform input controls with keyboard focus rings.".to_string());

    let mut iso = use_signal(|| "2026-12-20T14:30:00Z".to_string());
    let mut date_range = use_signal(|| DateRangeValue::new("2026-12-08", "2026-12-19"));
    let mut form_name = use_signal(|| "ConnectApp".to_string());
    let mut form_email = use_signal(|| "team@connect.dev".to_string());
    let mut form_channel = use_signal(|| "stable".to_string());
    let mut form_submitted = use_signal(|| false);
    let mut form_status = use_signal(String::new);

    let name_rules = [ValidationRule::required(), ValidationRule::min_len(3)];
    let email_rules = [ValidationRule::required(), ValidationRule::email()];
    let name_err = if form_submitted() {
        validate_field(&form_name(), &name_rules)
    } else {
        None
    };
    let email_err = if form_submitted() {
        validate_field(&form_email(), &email_rules)
    } else {
        None
    };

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
        SampleGrid {
            ControlSampleCard {
                full_span: true,
                title: "Form & FormField".to_string(),
                code: "Form {\n    on_submit: move |_| submit_form(),\n    FormField { label: \"Project\".into(), required: true, error: name_err, TextBox { value: name(), on_change: ... } }\n}".to_string(),
                Form {
                    on_submit: move |_| {
                        form_submitted.set(true);
                        let e1 = validate_field(&form_name(), &[ValidationRule::required(), ValidationRule::min_len(3)]);
                        let e2 = validate_field(&form_email(), &[ValidationRule::required(), ValidationRule::email()]);
                        if e1.is_none() && e2.is_none() {
                            form_status.set(format!("Saved {} ({})", form_name(), form_channel()));
                        } else {
                            form_status.set(String::new());
                        }
                    },
                    footer: Some(rsx! {
                        if !form_status().is_empty() {
                            span { class: "cw-mono cw-text-xs cw-text-accent", "{form_status}" }
                        }
                        Button {
                            size: ControlSize::Sm,
                            variant: ButtonVariant::Standard,
                            onclick: move |_| {
                                form_name.set(String::new());
                                form_email.set("invalid".to_string());
                                form_submitted.set(true);
                                form_status.set(String::new());
                            },
                            "Test Errors"
                        }
                        Button {
                            size: ControlSize::Sm,
                            variant: ButtonVariant::Accent,
                            submit: true,
                            "Save"
                        }
                    }),
                    div {
                        class: "cw-grid-3",
                        FormField {
                            label: "Project Name".to_string(),
                            required: true,
                            error: name_err,
                            TextBox {
                                placeholder: "Min 3 chars...".to_string(),
                                value: form_name(),
                                on_change: move |v| form_name.set(v),
                            }
                        }
                        FormField {
                            label: "Contact Email".to_string(),
                            required: true,
                            error: email_err,
                            TextBox {
                                left_icon: Some(IconName::Mail),
                                value: form_email(),
                                on_change: move |v| form_email.set(v),
                            }
                        }
                        FormField {
                            label: "Release Channel".to_string(),
                            ComboBox {
                                options: vec![
                                    SelectOption::new("stable", "Stable"),
                                    SelectOption::new("beta", "Beta"),
                                ],
                                value: form_channel(),
                                on_change: move |v| form_channel.set(v),
                            }
                        }
                    }
                }
            }

            ControlSampleCard {
                title: "TextBox & PasswordBox".to_string(),
                code: "TextBox {\n    label: Some(\"Email\".into()),\n    clearable: true,\n    left_icon: Some(IconName::Mail),\n    value: email(),\n    on_change: move |v| email.set(v),\n}".to_string(),
                div {
                    class: "cw-grid-2",
                    TextBox {
                        label: Some("Email".to_string()),
                        clearable: true,
                        left_icon: Some(IconName::Mail),
                        value: email(),
                        on_change: move |v| email.set(v),
                    }
                    PasswordBox {
                        label: Some("API Key".to_string()),
                        left_icon: Some(IconName::Lock),
                        value: secret(),
                        on_change: move |v| secret.set(v),
                    }
                }
            }

            ControlSampleCard {
                title: "AutoSuggestBox & NumberBox".to_string(),
                code: "NumberBox {\n    label: Some(\"Replicas\".into()),\n    value: replicas(),\n    min: 1.0,\n    max: 32.0,\n    on_change: move |v| replicas.set(v),\n}".to_string(),
                div {
                    class: "cw-grid-2",
                    AutoSuggestBox {
                        label: Some("Search Components".to_string()),
                        placeholder: "Filter components...".to_string(),
                        value: query(),
                        on_change: move |v| query.set(v),
                        suggestions: vec![
                            SuggestionItem::new("1", "ResizableWindow").with_subtitle("Desktop window"),
                            SuggestionItem::new("2", "FloatingWindow").with_subtitle("Utility window"),
                            SuggestionItem::new("3", "NavigationView").with_subtitle("App shell"),
                            SuggestionItem::new("4", "DataTable").with_subtitle("Sortable table"),
                        ],
                    }
                    NumberBox {
                        label: Some("Replicas".to_string()),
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
                code: "TagInput { label: Some(\"Tags\".into()), tags: tags(), max_tags: Some(6), on_change: move |t| tags.set(t) }\nPinInput { label: Some(\"Code\".into()), length: 6, value: pin(), on_change: move |v| pin.set(v) }".to_string(),
                div {
                    class: "cw-grid-2",
                    TagInput {
                        label: Some("Tags".to_string()),
                        tags: release_tags(),
                        max_tags: Some(6),
                        on_change: move |next| release_tags.set(next),
                    }
                    div {
                        class: "cw-stack-sm",
                        PinInput {
                            label: Some("Verification Code".to_string()),
                            length: 6,
                            masked: pin_masked(),
                            value: pin_code(),
                            on_change: move |next| pin_code.set(next),
                        }
                        ToggleSwitch {
                            small: true,
                            checked: pin_masked(),
                            on_toggle: move |v| pin_masked.set(v),
                            on_label: Some("Masked".to_string()),
                            off_label: Some("Plain".to_string()),
                        }
                    }
                }
            }

            ControlSampleCard {
                title: "TextArea & Kbd".to_string(),
                code: "TextArea {\n    label: Some(\"Notes\".into()),\n    max_length: Some(240),\n    show_count: true,\n    value: notes(),\n    on_change: move |v| notes.set(v),\n}".to_string(),
                div {
                    class: "cw-stack-md cw-w-full",
                    TextArea {
                        label: Some("Notes".to_string()),
                        max_length: Some(240),
                        show_count: true,
                        value: notes(),
                        on_change: move |v| notes.set(v),
                    }
                    div {
                        class: "cw-row-wrap cw-text-xs cw-text-muted",
                        span { "Shortcut:" }
                        Kbd { "Ctrl" }
                        span { "+" }
                        Kbd { "Shift" }
                        span { "+" }
                        Kbd { "P" }
                    }
                }
            }

            ControlSampleCard {
                title: "DatePicker, TimePicker & FloatingDateTimePicker".to_string(),
                code: "DatePicker { label: Some(\"Date\".into()), value_iso: iso(), on_change_iso: move |v| iso.set(v) }\nTimePicker { label: Some(\"Time\".into()), value_iso: iso(), on_change_iso: move |v| iso.set(v) }".to_string(),
                div {
                    class: "cw-grid-3",
                    DatePicker {
                        label: Some("Date".to_string()),
                        value_iso: iso(),
                        on_change_iso: move |v| iso.set(v),
                    }
                    TimePicker {
                        label: Some("Time".to_string()),
                        value_iso: iso(),
                        on_change_iso: move |v| iso.set(v),
                    }
                    div {
                        class: "cw-stack-xs",
                        span { class: "cw-field-label", "Date & Time" }
                        FloatingDateTimePicker {
                            value_iso: iso(),
                            on_change_iso: move |v| iso.set(v),
                        }
                    }
                }
            }

            ControlSampleCard {
                title: "CalendarView".to_string(),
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
                code: "DateRangePicker { value: date_range(), on_change: move |r| date_range.set(r) }\nActivityHeatmap { title: \"Activity\".into(), unit_label: \"commits\".into(), days }".to_string(),
                div {
                    class: "cw-grid-2 cw-w-full",
                    DateRangePicker {
                        value: date_range(),
                        on_change: move |r| date_range.set(r),
                    }
                    ActivityHeatmap {
                        title: "Commit Activity (20 Weeks)".to_string(),
                        unit_label: "commits".to_string(),
                        days: heatmap_days,
                    }
                }
            }
        }
    }
}
