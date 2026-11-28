use connect_widgets::{
    use_connect_theme, AppearancePanel, Card, CodeBlock, ColorSwatchPicker, IconName,
    SectionHeader, SegmentedControl, TabOption, ThemePreference, ToggleSwitchRow,
};
use dioxus::prelude::*;

#[component]
pub fn AppearancePage() -> Element {
    let mut theme = use_connect_theme();
    let current_pref = (*theme.mode_preference.read()).as_str().to_string();
    let accent_hex = theme.accent_hex.read().clone();
    let is_auto_accent = *theme.auto_accent.read();
    let sys_accent = theme.system_accent_hex.read().clone();
    let palette = theme.palette();

    let auto_subtitle = sys_accent
        .as_ref()
        .map(|hex| format!("Detected OS accent: {}", hex.to_ascii_uppercase()));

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
            SectionHeader { title: "Appearance".to_string() }

            Card {
                style: "border-radius:24px;padding:24px;".to_string(),
                div {
                    class: "cw-stack-lg",
                    div {
                        class: "cw-row-between",
                        span { class: "cw-text-sm cw-text-fg", style: "font-weight:700;", "Theme Mode" }
                        SegmentedControl {
                            options: vec![
                                TabOption::new("dark", "Dark").with_icon(IconName::Moon),
                                TabOption::new("light", "Light").with_icon(IconName::Sun),
                                TabOption::new("auto", "Auto").with_icon(IconName::Sparkles),
                            ],
                            value: current_pref,
                            on_change: move |m: String| {
                                theme.set_mode_preference(ThemePreference::from_id(&m));
                            },
                        }
                    }

                    div {
                        class: "cw-grid-2",
                        div {
                            class: "cw-card",
                            style: "border-radius:16px;padding:14px 18px;",
                            ToggleSwitchRow {
                                title: "Reduced Motion".to_string(),
                                checked: *theme.reduced_motion.read(),
                                on_toggle: move |next| theme.reduced_motion.set(next),
                            }
                        }
                        div {
                            class: "cw-card",
                            style: "border-radius:16px;padding:14px 18px;",
                            ToggleSwitchRow {
                                title: "Auto System Accent".to_string(),
                                subtitle: auto_subtitle,
                                checked: is_auto_accent,
                                on_toggle: move |next| theme.set_auto_accent(next),
                            }
                        }
                    }

                    AppearancePanel {}

                    ColorSwatchPicker {
                        label: "Accent Palette".to_string(),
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
                                style: "border-radius:14px;padding:12px;",
                                div {
                                    style: "height:28px;border-radius:8px;background:{hex};border:1px solid rgba(0,0,0,0.18);",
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
