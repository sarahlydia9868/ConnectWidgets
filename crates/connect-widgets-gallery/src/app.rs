use connect_widgets::{
    use_connect_theme, AppearancePopover, AutoSuggestBox, BadgeSeverity, BreadcrumbBar,
    BreadcrumbEntry, Button, ButtonVariant, CommandPalette, CommandPaletteItem,
    ConnectThemeProvider, ControlSize, IconButton, IconName, InfoBadge, Kbd, NavGroup, NavItem,
    NavigationView, NotificationCenterPopover, ShortcutBinding, ShortcutGroup, ShortcutSheetModal,
    SuggestionItem, ThemeMode, ToastProvider, CONNECT_WIDGETS_VERSION,
};
use dioxus::prelude::*;

use crate::pages::{
    appearance::AppearancePage,
    data::DataPage,
    feedback::FeedbackPage,
    home::{GalleryPageId, HomeOverviewPage, GALLERY_CATEGORIES},
    inputs::InputsPage,
    layout::LayoutPage,
    navigation::NavigationPage,
    overlays::OverlaysPage,
    studio::StudioPage,
    windows::WindowsPage,
};

#[component]
pub fn PlaygroundApp() -> Element {
    let storage_key = if cfg!(test) {
        None
    } else {
        Some(crate::window_chrome::GALLERY_STORAGE_KEY.to_string())
    };
    rsx! {
        ConnectThemeProvider {
            default_auto_mode: true,
            default_auto_accent: true,
            storage_key: storage_key,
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
    let win_maximized = use_signal(|| {
        if cfg!(test) {
            false
        } else {
            connect_widgets::load_window_state(crate::window_chrome::GALLERY_STORAGE_KEY)
                .map(|s| s.maximized)
                .unwrap_or(false)
        }
    });

    let shortcut_groups = use_hook(|| {
        vec![
            ShortcutGroup::new(
                "Global",
                vec![
                    ShortcutBinding::new(vec!["Ctrl", "K"], "Command Palette"),
                    ShortcutBinding::new(vec!["Ctrl", "/"], "Keyboard Shortcuts"),
                    ShortcutBinding::new(vec!["Esc"], "Dismiss Overlay"),
                ],
            )
            .with_icon(IconName::Compass),
            ShortcutGroup::new(
                "Canvas & Studio",
                vec![
                    ShortcutBinding::new(vec!["Shift", "Drag"], "Snap Rotation 15° / Skew 5°"),
                    ShortcutBinding::new(vec!["Alt", "Drag"], "Symmetric Resize"),
                    ShortcutBinding::new(vec!["Double-Click"], "Reset Pivot / Toggle Keyframe"),
                ],
            )
            .with_icon(IconName::Sparkles),
            ShortcutGroup::new(
                "Windows",
                vec![
                    ShortcutBinding::new(vec!["Drag Edge"], "Snap Left / Right / Maximize"),
                    ShortcutBinding::new(vec!["Right-Click"], "Context / Radial Menu"),
                ],
            )
            .with_icon(IconName::AppWindow),
        ]
    });

    let palette_items = use_hook(|| {
        let mut items = vec![
            CommandPaletteItem::new("cmd:shortcuts", "Keyboard Shortcuts")
                .with_group("Workspace")
                .with_icon(IconName::Terminal)
                .with_shortcut("Ctrl+/"),
            CommandPaletteItem::new("cmd:toggle-mode", "Toggle Dark / Light Mode")
                .with_group("Appearance")
                .with_icon(IconName::Palette),
            CommandPaletteItem::new("cmd:toggle-auto-accent", "Toggle Auto System Accent")
                .with_group("Appearance")
                .with_icon(IconName::Sparkles),
            CommandPaletteItem::new("cmd:toggle-motion", "Toggle Reduced Motion")
                .with_group("Appearance")
                .with_icon(IconName::Sparkles),
            CommandPaletteItem::new("nav:home", "Overview")
                .with_group("Categories")
                .with_icon(IconName::Home),
        ];
        for cat in GALLERY_CATEGORIES.iter() {
            items.push(
                CommandPaletteItem::new(format!("nav:{}", cat.id.as_id()), cat.title)
                    .with_group("Categories")
                    .with_subtitle(cat.controls.join(", "))
                    .with_icon(cat.icon),
            );
        }
        items
    });

    let suggestions: Vec<SuggestionItem> = use_hook(|| {
        GALLERY_CATEGORIES
            .iter()
            .flat_map(|cat| {
                cat.controls.iter().map(move |ctrl| {
                    SuggestionItem::new(format!("{}:{}", cat.id.as_id(), ctrl), *ctrl)
                        .with_subtitle(cat.title)
                })
            })
            .collect()
    });

    let current = active_page();
    let active_cat = GALLERY_CATEGORIES.iter().find(|c| c.id == current);

    let crumbs = match active_cat {
        Some(cat) => vec![
            BreadcrumbEntry::new("home", "Overview", true),
            BreadcrumbEntry::new(cat.id.as_id(), cat.title, false),
        ],
        None => vec![BreadcrumbEntry::new("home", "Overview", false)],
    };

    let nav_items: Vec<NavItem> = use_hook(|| {
        GALLERY_CATEGORIES
            .iter()
            .take(GALLERY_CATEGORIES.len() - 1)
            .map(|cat| {
                NavItem::new(cat.id.as_id(), cat.title)
                    .with_icon(cat.icon)
                    .with_badge(cat.controls.len().to_string())
            })
            .collect()
    });

    let is_dark = *theme.mode.read() == ThemeMode::Dark;
    let mode_lbl = if is_dark { "Light mode" } else { "Dark mode" };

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
                brand_icon: Some(rsx! {
                    img {
                        src: "{crate::icon_data::app_icon_data_uri()}",
                        alt: "ConnectWidgets icon",
                        style: "width:24px;height:24px;border-radius:7px;object-fit:cover;\
                                border:1px solid var(--cw-border);flex-shrink:0;pointer-events:none;",
                    }
                }),
                search_slot: Some(rsx! {
                    AutoSuggestBox {
                        placeholder: "Search controls...".to_string(),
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
                        vec![NavItem::new("home", "Overview").with_icon(IconName::Home)],
                    ),
                    NavGroup::new("controls", nav_items).with_title("Categories"),
                ],
                footer_items: vec![NavItem::new("appearance", "Appearance").with_icon(IconName::Palette)],
                active_item_id: current.as_id().to_string(),
                on_select_item: move |id: String| active_page.set(GalleryPageId::from_id(&id)),
                on_header_mousedown: Some(EventHandler::new(move |evt: MouseEvent| {
                    crate::window_chrome::start_header_drag(&evt, win_maximized);
                })),
                on_header_doubleclick: Some(EventHandler::new(move |_| {
                    crate::window_chrome::toggle_header_maximize(win_maximized);
                })),
                top_bar_slot: Some(rsx! {
                    div {
                        class: "cw-topbar-slot",
                        div {
                            class: "cw-topbar-left",
                            onmousedown: move |evt| evt.stop_propagation(),
                            ondoubleclick: move |evt| evt.stop_propagation(),
                            BreadcrumbBar {
                                items: crumbs,
                                on_navigate: Some(EventHandler::new(move |_| active_page.set(GalleryPageId::Home))),
                            }
                        }

                        div {
                            class: "cw-topbar-actions",
                            onmousedown: move |evt| evt.stop_propagation(),
                            ondoubleclick: move |evt| evt.stop_propagation(),
                            Button {
                                size: ControlSize::Sm,
                                variant: ButtonVariant::Standard,
                                class: "cw-topbar-search".to_string(),
                                left_icon: Some(IconName::Search),
                                onclick: move |_| palette_open.set(true),
                                span {
                                    class: "cw-row cw-topbar-search-text",
                                    style: "gap:8px;",
                                    span { "Search" }
                                    Kbd { "Ctrl+K" }
                                }
                            }

                            NotificationCenterPopover {}
                            AppearancePopover {}

                            span {
                                class: "cw-topbar-hide-xs",
                                style: "display:inline-flex;",
                                IconButton {
                                    size: ControlSize::Sm,
                                    label: "Keyboard shortcuts".to_string(),
                                    icon: IconName::HelpCircle,
                                    onclick: move |_| shortcuts_open.set(true),
                                }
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

                            span {
                                class: "cw-topbar-badge",
                                style: "display:inline-flex;",
                                InfoBadge {
                                    value: format!("v{CONNECT_WIDGETS_VERSION}"),
                                    severity: BadgeSeverity::Neutral,
                                }
                            }

                            crate::window_chrome::DesktopWindowControls {
                                is_maximized: win_maximized,
                            }
                        }
                    }
                }),
                match current {
                    GalleryPageId::Home => rsx! {
                        HomeOverviewPage { on_navigate: move |p| active_page.set(p) }
                    },
                    GalleryPageId::Inputs => rsx! { InputsPage {} },
                    GalleryPageId::Windows => rsx! { WindowsPage {} },
                    GalleryPageId::Overlays => rsx! { OverlaysPage {} },
                    GalleryPageId::Navigation => rsx! { NavigationPage {} },
                    GalleryPageId::Layout => rsx! { LayoutPage {} },
                    GalleryPageId::Data => rsx! { DataPage {} },
                    GalleryPageId::Feedback => rsx! { FeedbackPage {} },
                    GalleryPageId::Studio => rsx! { StudioPage {} },
                    GalleryPageId::Appearance => rsx! { AppearancePage {} },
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

            crate::window_chrome::DesktopResizeBorders {
                is_maximized: win_maximized,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[component]
    fn AllPagesSmokeHarness() -> Element {
        rsx! {
            ConnectThemeProvider {
                default_auto_mode: true,
                default_auto_accent: false,
                ToastProvider {
                    HomeOverviewPage { on_navigate: move |_| {} }
                    InputsPage {}
                    WindowsPage {}
                    OverlaysPage {}
                    NavigationPage {}
                    LayoutPage {}
                    DataPage {}
                    FeedbackPage {}
                    StudioPage {}
                    AppearancePage {}
                }
            }
        }
    }

    #[test]
    fn renders_gallery_shell_with_categories() {
        let mut vdom = VirtualDom::new(PlaygroundApp);
        vdom.rebuild_in_place();
        let html = dioxus_ssr::render(&vdom);
        assert!(html.contains("ConnectWidgets"));
        assert!(html.contains("Inputs &amp; Pickers") || html.contains("Inputs & Pickers"));
        assert!(html.contains("Windows &amp; Workspace") || html.contains("Windows & Workspace"));
        assert!(html.contains("ResizableWindow"));
        assert!(html.contains("Minimize window"));
        assert!(html.contains("Maximize window"));
        assert!(html.contains("Close window"));
        assert!(html.contains("cw-backdrop-stage"));
        assert!(html.contains("AnimatedBackdrop"));
    }

    #[test]
    fn renders_every_gallery_category_page_without_panics() {
        let mut vdom = VirtualDom::new(AllPagesSmokeHarness);
        vdom.rebuild_in_place();
        let html = dioxus_ssr::render(&vdom);
        for marker in [
            "Inputs &amp; Pickers",
            "Windows &amp; Workspace",
            "Overlays &amp; Menus",
            "Navigation",
            "Layout &amp; Surfaces",
            "Data &amp; Charts",
            "Feedback &amp; Status",
            "Code &amp; Studio",
            "Select Folder",
            "Select Files",
            "FloatingDock",
            "ToggleDock",
        ] {
            let plain = marker.replace("&amp;", "&");
            assert!(
                html.contains(marker) || html.contains(&plain),
                "missing page marker: {plain}"
            );
        }
    }
}
