use connect_widgets::{
    use_connect_theme, AppearancePanel, BackdropPanel, Card, HsvColorPicker, HsvaColor, IconName,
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

    let auto_subtitle = sys_accent
        .as_ref()
        .map(|hex| format!("OS accent: {}", hex.to_ascii_uppercase()));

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
                        class: "cw-card",
                        style: "border-radius:16px;padding:14px 18px;",
                        ToggleSwitchRow {
                            title: "Reduced Motion".to_string(),
                            checked: *theme.reduced_motion.read(),
                            on_toggle: move |next| theme.reduced_motion.set(next),
                        }
                    }

                    AppearancePanel {}

                    BackdropPanel {}

                    div {
                        class: "cw-card cw-stack-md",
                        style: "border-radius:18px;padding:16px 18px;",
                        ToggleSwitchRow {
                            title: "Auto System Accent".to_string(),
                            subtitle: auto_subtitle,
                            checked: is_auto_accent,
                            on_toggle: move |next| theme.set_auto_accent(next),
                        }

                        HsvColorPicker {
                            value: HsvaColor::from_hex(&accent_hex, 1.0),
                            show_alpha: false,
                            show_recent: false,
                            on_change: Some(EventHandler::new(move |next: HsvaColor| {
                                theme.set_custom_accent(next.to_hex());
                            })),
                        }
                    }
                }
            }
        }
    }
}
