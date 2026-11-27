use connect_widgets::{
    Accordion, AccordionItem, BreadcrumbBar, BreadcrumbEntry, CommandAction, CommandBar,
    ConnectThemeProvider, Divider, Expander, GlassCard, GlassPanel, IconName, NavGroup, NavItem,
    NavigationView, Pagination, PivotTabs, SectionHeader, SegmentedControl, SplitView, TabOption,
    TabView, TabViewItem,
};
use dioxus::prelude::*;

#[component]
fn NavLayoutProbe() -> Element {
    rsx! {
        ConnectThemeProvider {
            NavigationView {
                brand_title: "ConnectWidgets".to_string(),
                groups: vec![NavGroup::new(
                    "main",
                    vec![NavItem::new("home", "All Controls").with_icon(IconName::Home).with_badge("10")],
                )],
                active_item_id: "home".to_string(),
                on_select_item: move |_| {},
                top_bar_slot: Some(rsx! {
                    BreadcrumbBar {
                        items: vec![
                            BreadcrumbEntry::new("root", "Workspace", true),
                            BreadcrumbEntry::new("nav", "Navigation", false),
                        ],
                    }
                }),
                SectionHeader {
                    title: "Navigation & Layout".to_string(),
                    subtitle: Some("Shells and glass surfaces".to_string()),
                }
                SegmentedControl {
                    options: vec![TabOption::new("day", "Day"), TabOption::new("week", "Week")],
                    value: "week".to_string(),
                    on_change: move |_| {},
                }
                PivotTabs {
                    tabs: vec![TabOption::new("overview", "Overview")],
                    active_tab: "overview".to_string(),
                    on_change: move |_| {},
                }
                TabView {
                    tabs: vec![TabViewItem::new("t1", "main.rs").with_icon(IconName::FileCode)],
                    active_tab_id: "t1".to_string(),
                    on_select_tab: move |_| {},
                    span { "Buffer Ready" }
                }
                CommandBar {
                    primary_commands: vec![CommandAction::new("new", "New Item").with_icon(IconName::Plus)],
                    secondary_commands: vec![CommandAction::new("prefs", "Preferences")],
                    on_command: move |_| {},
                }
                Pagination { page: 3, total_pages: 10, on_page_change: move |_| {} }
                GlassPanel { "Elevated GlassPanel" }
                GlassCard { active: true, "Selected GlassCard" }
                Divider { label: Some("Section Break".to_string()) }
                Expander {
                    title: "Acrylic Surface Elevation".to_string(),
                    default_expanded: true,
                    "Expanded body"
                }
                Accordion {
                    items: vec![AccordionItem::new("sec", "Transport Security", "TLS 1.3 enabled")],
                    default_open_id: Some("sec".to_string()),
                }
                SplitView {
                    pane_open: true,
                    pane: rsx! { div { "Explorer Pane" } },
                    div { "Main Pane" }
                }
            }
        }
    }
}

#[test]
fn renders_navigation_and_layout_components() {
    let mut vdom = VirtualDom::new(NavLayoutProbe);
    vdom.rebuild_in_place();
    let html = dioxus_ssr::render(&vdom);
    assert!(html.contains("ConnectWidgets"));
    assert!(html.contains("All Controls"));
    assert!(html.contains("cw-seg-glider"));
    assert!(html.contains("cw-pivot-glider"));
    assert!(html.contains("Buffer Ready"));
    assert!(html.contains("Acrylic Surface Elevation"));
    assert!(html.contains("Explorer Pane"));
}
