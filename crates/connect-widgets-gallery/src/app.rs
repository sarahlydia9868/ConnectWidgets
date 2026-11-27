use connect_widgets::{
    use_connect_theme, AutoSuggestBox, BadgeSeverity, BreadcrumbBar, BreadcrumbEntry,
    ConnectThemeProvider, ControlSize, IconButton, IconName, InfoBadge, NavGroup, NavItem,
    NavigationView, SuggestionItem, ThemeMode, ToastProvider, ACCENT_PRESETS,
    CONNECT_WIDGETS_VERSION,
};
use dioxus::prelude::*;

use crate::pages::{
    basic_input::BasicInputPage,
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
        .take(9)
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

    rsx! {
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
                        div {
                            class: "cw-accent-dots",
                            for preset in ACCENT_PRESETS.iter().take(8) {
                                {
                                    let p_hex = preset.hex.to_string();
                                    let p_name = preset.name;
                                    let selected = active_hex == p_hex.to_ascii_lowercase();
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
                                            onclick: move |_| theme.accent_hex.set(p_hex.clone()),
                                        }
                                    }
                                }
                            }
                        }

                        IconButton {
                            size: ControlSize::Sm,
                            label: mode_lbl.to_string(),
                            icon: if is_dark { IconName::Sun } else { IconName::Moon },
                            onclick: move |_| {
                                let next = (*theme.mode.read()).toggle();
                                theme.mode.set(next);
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
                GalleryPageId::Theming => rsx! { ThemingPage {} },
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
