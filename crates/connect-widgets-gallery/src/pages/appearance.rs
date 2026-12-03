use connect_widgets::{
    use_connect_theme, BackdropPanel, Card, ColorSwatchPopover, IconName, SectionHeader,
    SegmentedControl, TabOption, ThemePreference, ToggleSwitchRow,
};
use dioxus::prelude::*;

#[component]
pub fn AppearancePage() -> Element {
    let mut theme = use_connect_theme();
    let current_pref = (*theme.mode_preference.read()).as_str().to_string();
    let accent_hex = theme.accent_hex.read().clone();
    let accent_upper = accent_hex.to_ascii_uppercase();
    let is_auto_accent = *theme.auto_accent.read();
    let sys_accent = theme.system_accent_hex.read().clone();

    let auto_subtitle = sys_accent
        .as_ref()
        .map(|hex| format!("OS accent: {}", hex.to_ascii_uppercase()));

    rsx! {
        div {
            class: "cw-stack-lg cw-w-full",
            SectionHeader { title: "Appearance".to_string() }

            Card {
                style: "border-radius:var(--cw-radius-lg, 16px);padding:20px 22px;".to_string(),
                div {
                    class: "cw-stack-md",
                    div {
                        class: "cw-row-between",
                        span { class: "cw-text-sm cw-text-fg", style: "font-weight:700;", "Theme Mode" }
                        SegmentedControl {
                            options: vec![
                                TabOption::new("dark", "Dark").with_icon(IconName::Moon),
                                TabOption::new("light", "Light").with_icon(IconName::Sun),
                                TabOption::new("auto", "Auto").with_icon(IconName::Sliders),
                            ],
                            value: current_pref,
                            on_change: move |m: String| {
                                theme.set_mode_preference(ThemePreference::from_id(&m));
                            },
                        }
                    }

                    div {
                        class: "cw-card",
                        style: "border-radius:var(--cw-radius-lg, 16px);padding:14px 18px;",
                        ToggleSwitchRow {
                            title: "Reduced Motion".to_string(),
                            checked: *theme.reduced_motion.read(),
                            on_toggle: move |next| theme.reduced_motion.set(next),
                        }
                    }

                    BackdropPanel {}

                    div {
                        class: "cw-card cw-stack-md",
                        style: "border-radius:var(--cw-radius-lg, 16px);padding:16px 18px;",
                        ToggleSwitchRow {
                            title: "Auto System Accent".to_string(),
                            subtitle: auto_subtitle,
                            checked: is_auto_accent,
                            on_toggle: move |next| theme.set_auto_accent(next),
                        }

                        div {
                            class: "cw-row-between",
                            style: "padding-top:10px;border-top:1px solid var(--cw-border);",
                            span { class: "cw-text-sm cw-text-fg", style: "font-weight:600;", "Accent Color" }
                            div {
                                class: "cw-row",
                                style: "gap:10px;",
                                span { class: "cw-mono cw-text-xs cw-text-muted", "{accent_upper}" }
                                ColorSwatchPopover {
                                    value_hex: accent_hex,
                                    label: "Choose accent color".to_string(),
                                    size_px: 30,
                                    on_change: move |hex: String| theme.set_custom_accent(hex),
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
