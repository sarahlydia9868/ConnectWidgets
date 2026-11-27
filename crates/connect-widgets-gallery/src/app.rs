use connect_widgets::{
    use_connect_theme, AutoSuggestBox, BadgeSeverity, BreadcrumbBar, BreadcrumbEntry, Button,
    ButtonVariant, CommandPalette, CommandPaletteItem, ConnectThemeProvider, ControlSize,
    GlassCustomizerPopover, IconButton, IconName, InfoBadge, Kbd, NavGroup, NavItem,
    NavigationView, NotificationCenterPopover, ShortcutBinding, ShortcutGroup, ShortcutSheetModal,
    SuggestionItem, ThemeMode, ToastProvider, ACCENT_PRESETS, CONNECT_WIDGETS_VERSION,
};
use dioxus::prelude::*;

use crate::pages::{
    basic_input::BasicInputPage,
    canvas_motion_page::CanvasMotionPage,
    collections_and_dialogs::{CollectionsPage, DialogsFlyoutsPage},
    home::{GalleryPageId, HomeOverviewPage, GALLERY_CATEGORIES},
    nav_and_layout::{LayoutPage, NavigationPage},
    status_and_theme::{StatusInfoPage, ThemingPage},
    text_and_date::{DateTimePage, TextFieldsPage},
    windows_page::WindowsPage,
};

#[component]
pub fn PlaygroundApp() -> Element {
    rsx! {
        ConnectThemeProvider {
            default_auto_mode: true,
            default_auto_accent: true,
            ToastProvider {
                GalleryShell {}
            }
        }
    }
}

#[component]
fn GalleryShell() -> Element {
    let mut theme = use_connect_theme();
    let mut active_page = use_signal(|| GalleryPageId::Home);
    let mut search_query = use_signal(String::new);
    let mut palette_open = use_signal(|| false);
    let mut shortcuts_open = use_signal(|| false);

    let shortcut_groups = vec![
        ShortcutGroup::new(
            "Global Shell",
            vec![
                ShortcutBinding::new(vec!["Ctrl", "K"], "Open Command Palette"),
                ShortcutBinding::new(vec!["Ctrl", "/"], "Open Keyboard Shortcuts"),
                ShortcutBinding::new(vec!["Esc"], "Dismiss Modal / Flyout / Radial Menu"),
            ],
        )
        .with_icon(IconName::Compass),
        ShortcutGroup::new(
            "2D Canvas & Gizmo",
            vec![
                ShortcutBinding::new(vec!["Shift", "Drag"], "Snap Rotation 15° / Skew 5° / Marquee"),
                ShortcutBinding::new(vec!["Alt", "Drag"], "Resize Symmetrically Around Pivot"),
                ShortcutBinding::new(vec!["Double-Click"], "Reset Pivot Stationary to (50%, 50%)"),
            ],
        )
        .with_icon(IconName::Sparkles),
        ShortcutGroup::new(
            "Timeline & Curve Editor",
            vec![
                ShortcutBinding::new(vec!["Double-Click"], "Insert / Toggle Keyframe on Curve"),
                ShortcutBinding::new(vec!["Shift", "Scrub"], "5× Coarse Numeric Scrubbing"),
                ShortcutBinding::new(vec!["Alt", "Scrub"], "0.1× Precision Numeric Scrubbing"),
            ],
        )
        .with_icon(IconName::Film),
        ShortcutGroup::new(
            "Windows & Overlays",
            vec![
                ShortcutBinding::new(vec!["Drag Edge"], "Aero-Snap Window Left / Right / Maximize"),
                ShortcutBinding::new(vec!["Right-Click"], "Open ContextMenuArea / RadialPieMenu"),
                ShortcutBinding::new(vec!["←", "→"], "Step BeforeAfterSlider Split Handle"),
            ],
        )
        .with_icon(IconName::AppWindow),
    ];

    let mut palette_items = vec![
        CommandPaletteItem::new("cmd:shortcuts", "Show Keyboard Shortcuts Cheat-Sheet")
            .with_group("Workspace")
            .with_icon(IconName::Terminal)
            .with_shortcut("Ctrl+/")
            .with_keywords(vec!["keys".into(), "help".into(), "hotkeys".into()]),
        CommandPaletteItem::new("cmd:toggle-mode", "Toggle Dark / Light Surface Mode")
            .with_group("Appearance")
            .with_icon(IconName::Palette)
            .with_keywords(vec!["theme".into(), "dark".into(), "light".into()]),
        CommandPaletteItem::new(
            "cmd:toggle-auto-accent",
            "Toggle Auto System Accent (Windows / Android)",
        )
        .with_group("Appearance")
        .with_icon(IconName::Sparkles)
        .with_keywords(vec![
            "accent".into(),
            "windows".into(),
            "android".into(),
            "system".into(),
        ]),
        CommandPaletteItem::new("cmd:toggle-motion", "Toggle Reduced Motion")
            .with_group("Appearance")
            .with_icon(IconName::Sparkles)
            .with_keywords(vec!["animation".into(), "accessibility".into()]),
        CommandPaletteItem::new("nav:home", "All Controls Overview")
            .with_group("Categories")
            .with_icon(IconName::Home),
    ];
    for cat in GALLERY_CATEGORIES.iter() {
        palette_items.push(
            CommandPaletteItem::new(format!("nav:{}", cat.id.as_id()), cat.title)
                .with_group("Categories")
                .with_subtitle(cat.controls.join(", "))
                .with_icon(cat.icon),
        );
    }

    let suggestions: Vec<SuggestionItem> = GALLERY_CATEGORIES
        .iter()
        .flat_map(|cat| {
            cat.controls.iter().map(move |ctrl| {
                SuggestionItem::new(format!("{}:{}", cat.id.as_id(), ctrl), *ctrl)
                    .with_subtitle(cat.title)
            })
        })
        .collect();

    let current = active_page();
    let active_cat = GALLERY_CATEGORIES.iter().find(|c| c.id == current);

    let crumbs = match active_cat {
        Some(cat) => vec![
            BreadcrumbEntry::new("home", "All Controls", true),
            BreadcrumbEntry::new(cat.id.as_id(), cat.title, false),
        ],
        None => vec![BreadcrumbEntry::new("home", "All Controls", false)],
    };

    let nav_items: Vec<NavItem> = GALLERY_CATEGORIES
        .iter()
        .take(GALLERY_CATEGORIES.len() - 1)
        .map(|cat| {
            NavItem::new(cat.id.as_id(), cat.title)
                .with_icon(cat.icon)
                .with_badge(cat.controls.len().to_string())
        })
        .collect();

    let is_dark = *theme.mode.read() == ThemeMode::Dark;
    let mode_lbl = if is_dark {
        "Switch to Light mode"
    } else {
        "Switch to Dark mode"
    };
    let active_hex = theme.accent_hex.read().to_ascii_lowercase();
    let is_auto_accent = *theme.auto_accent.read();

    rsx! {
        div {
            onkeydown: move |evt| {
                let m = evt.modifiers();
                if (m.ctrl() || m.meta())
                    && matches!(evt.key(), Key::Character(ref ch) if ch.eq_ignore_ascii_case("k"))
                {
                    evt.prevent_default();
                    palette_open.set(!palette_open());
                } else if (m.ctrl() || m.meta())
                    && matches!(evt.key(), Key::Character(ref ch) if ch == "/" || ch == "?")
                {
                    evt.prevent_default();
                    shortcuts_open.set(!shortcuts_open());
                }
            },
            NavigationView {
                brand_title: "ConnectWidgets".to_string(),
                search_slot: Some(rsx! {
                    AutoSuggestBox {
                        placeholder: "Find a control...".to_string(),
                        value: search_query(),
                        on_change: move |q| search_query.set(q),
                        suggestions: suggestions,
                        on_select_suggestion: Some(EventHandler::new(move |item: SuggestionItem| {
                            if let Some((page_str, _)) = item.id.split_once(':') {
                                active_page.set(GalleryPageId::from_id(page_str));
                            }
                            search_query.set(String::new());
                        })),
                    }
                }),
                groups: vec![
                    NavGroup::new(
                        "overview",
                        vec![NavItem::new("home", "All Controls").with_icon(IconName::Home)],
                    ),
                    NavGroup::new("controls", nav_items).with_title("Controls"),
                ],
                footer_items: vec![NavItem::new("theming", "Theming & Tokens").with_icon(IconName::Palette)],
                active_item_id: current.as_id().to_string(),
                on_select_item: move |id: String| active_page.set(GalleryPageId::from_id(&id)),
                top_bar_slot: Some(rsx! {
                    div {
                        class: "cw-row-between cw-flex-1",
                        BreadcrumbBar {
                            items: crumbs,
                            on_navigate: Some(EventHandler::new(move |_| active_page.set(GalleryPageId::Home))),
                        }

                        div {
                            class: "cw-row",
                            Button {
                                size: ControlSize::Sm,
                                variant: ButtonVariant::Standard,
                                left_icon: Some(IconName::Search),
                                onclick: move |_| palette_open.set(true),
                                span { class: "cw-row", style: "gap:6px;",
                                    span { "Quick Jump" }
                                    Kbd { "Ctrl+K" }
                                }
                            }

                            div {
                                class: "cw-accent-dots",
                                button {
                                    r#type: "button",
                                    title: "Auto system accent (Windows / Android)",
                                    aria_label: "Auto system accent",
                                    aria_pressed: "{is_auto_accent}",
                                    class: if is_auto_accent {
                                        "cw-btn-accent cw-mono"
                                    } else {
                                        "cw-btn-standard cw-mono"
                                    },
                                    style: "height:22px;padding:0 7px;border-radius:999px;font-size:10px;font-weight:700;cursor:pointer;",
                                    onclick: move |_| theme.set_auto_accent(!is_auto_accent),
                                    "Auto"
                                }
                                for preset in ACCENT_PRESETS.iter().take(8) {
                                    {
                                        let p_hex = preset.hex.to_string();
                                        let p_name = preset.name;
                                        let selected = !is_auto_accent && active_hex == p_hex.to_ascii_lowercase();
                                        let dot_style = if selected {
                                            format!(
                                                "width:16px;height:16px;border-radius:999px;background:{p_hex};\
                                                 box-shadow:0 0 0 2px var(--cw-bg-app),0 0 0 3.5px var(--cw-text-primary);\
                                                 transform:scale(1.18);cursor:pointer;"
                                            )
                                        } else {
                                            format!(
                                                "width:16px;height:16px;border-radius:999px;background:{p_hex};\
                                                 opacity:0.78;cursor:pointer;transition:transform 0.15s ease;"
                                            )
                                        };
                                        rsx! {
                                            button {
                                                key: "{preset.id}",
                                                r#type: "button",
                                                title: "{p_name}",
                                                aria_label: "Accent {p_name}",
                                                style: "{dot_style}",
                                                onclick: move |_| theme.set_custom_accent(p_hex.clone()),
                                            }
                                        }
                                    }
                                }
                            }

                            NotificationCenterPopover {}

                            GlassCustomizerPopover {}

                            Button {
                                size: ControlSize::Sm,
                                variant: ButtonVariant::Subtle,
                                onclick: move |_| shortcuts_open.set(true),
                                Kbd { "?" }
                            }

                            IconButton {
                                size: ControlSize::Sm,
                                label: mode_lbl.to_string(),
                                icon: if is_dark { IconName::Sun } else { IconName::Moon },
                                onclick: move |_| {
                                    let next = (*theme.mode.read()).toggle();
                                    theme.set_mode_preference(match next {
                                        ThemeMode::Dark => connect_widgets::ThemePreference::Dark,
                                        ThemeMode::Light => connect_widgets::ThemePreference::Light,
                                    });
                                },
                            }

                            InfoBadge {
                                value: format!("v{CONNECT_WIDGETS_VERSION}"),
                                severity: BadgeSeverity::Neutral,
                            }
                        }
                    }
                }),
                match current {
                    GalleryPageId::Home => rsx! {
                        HomeOverviewPage { on_navigate: move |p| active_page.set(p) }
                    },
                    GalleryPageId::Windows => rsx! { WindowsPage {} },
                    GalleryPageId::BasicInput => rsx! { BasicInputPage {} },
                    GalleryPageId::TextFields => rsx! { TextFieldsPage {} },
                    GalleryPageId::DateTime => rsx! { DateTimePage {} },
                    GalleryPageId::Navigation => rsx! { NavigationPage {} },
                    GalleryPageId::Layout => rsx! { LayoutPage {} },
                    GalleryPageId::Collections => rsx! { CollectionsPage {} },
                    GalleryPageId::DialogsFlyouts => rsx! { DialogsFlyoutsPage {} },
                    GalleryPageId::StatusInfo => rsx! { StatusInfoPage {} },
                    GalleryPageId::CanvasMotion => rsx! { CanvasMotionPage {} },
                    GalleryPageId::Theming => rsx! { ThemingPage {} },
                }
            }

            CommandPalette {
                is_open: palette_open(),
                on_close: move |_| palette_open.set(false),
                items: palette_items,
                on_select: move |cmd: String| {
                    if cmd == "cmd:shortcuts" {
                        shortcuts_open.set(true);
                    } else if cmd == "cmd:toggle-mode" {
                        let next = (*theme.mode.read()).toggle();
                        theme.mode.set(next);
                    } else if cmd == "cmd:toggle-auto-accent" {
                        let cur = *theme.auto_accent.read();
                        theme.set_auto_accent(!cur);
                    } else if cmd == "cmd:toggle-motion" {
                        let cur = *theme.reduced_motion.read();
                        theme.reduced_motion.set(!cur);
                    } else if let Some(page_id) = cmd.strip_prefix("nav:") {
                        active_page.set(GalleryPageId::from_id(page_id));
                    }
                },
            }

            ShortcutSheetModal {
                is_open: shortcuts_open(),
                on_close: move |_| shortcuts_open.set(false),
                groups: shortcut_groups,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::PlaygroundApp;
    use dioxus::prelude::*;

    #[test]
    fn renders_gallery_shell_with_categories() {
        let mut vdom = VirtualDom::new(PlaygroundApp);
        vdom.rebuild_in_place();
        let html = dioxus_ssr::render(&vdom);
        assert!(html.contains("Reusable UI Component Gallery"));
        assert!(html.contains("All Control Categories"));
        assert!(html.contains("Windows &amp; Shells") || html.contains("Windows & Shells"));
        assert!(html.contains("ResizableWindow"));
    }
}
