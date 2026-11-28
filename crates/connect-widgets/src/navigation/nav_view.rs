use dioxus::prelude::*;

use crate::icons::{Icon, IconName};
use crate::layout::AnimatedBackdrop;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct NavItem {
    pub id: String,
    pub label: String,
    pub icon: Option<IconName>,
    pub badge: Option<String>,
}

impl NavItem {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            badge: None,
        }
    }

    pub fn with_icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn with_badge(mut self, badge: impl Into<String>) -> Self {
        self.badge = Some(badge.into());
        self
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct NavGroup {
    pub id: String,
    pub title: Option<String>,
    pub items: Vec<NavItem>,
}

impl NavGroup {
    pub fn new(id: impl Into<String>, items: Vec<NavItem>) -> Self {
        Self {
            id: id.into(),
            title: None,
            items,
        }
    }

    pub fn with_title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }
}

fn render_nav_button(
    item: &NavItem,
    active_id: &str,
    compact: bool,
    on_pick: EventHandler<String>,
) -> Element {
    let active = item.id == active_id;
    let (item_id, key_id) = (item.id.clone(), item.id.clone());
    let item_label = item.label.clone();
    let item_icon = item.icon;
    let item_badge = item.badge.clone();
    let title_attr = if compact { item_label.clone() } else { String::new() };
    let btn_style = if compact { "justify-content:center;" } else { "" };
    let inner_pad = if !compact && active { "padding-left:4px;" } else { "" };
    let icon_cls = if active { "cw-text-accent" } else { "cw-text-muted" };
    let badge_style = if active {
        "padding:2px 7px;border-radius:999px;font-size:10px;font-weight:700;\
         background:rgba(var(--cw-accent-rgb),0.28);border:1px solid rgba(var(--cw-accent-border-rgb),0.42);"
    } else {
        "padding:2px 7px;border-radius:999px;font-size:10px;font-weight:700;\
         background:var(--cw-bg-subtle);border:1px solid var(--cw-border);color:var(--cw-text-secondary);"
    };

    rsx! {
        button {
            key: "{key_id}",
            r#type: "button",
            title: "{title_attr}",
            "data-active": "{active}",
            class: "cw-nav-item",
            style: "{btn_style}",
            onclick: move |_| on_pick.call(item_id.clone()),
            if active && !compact {
                span { class: "cw-nav-pill" }
            }
            span {
                class: "cw-row cw-truncate",
                style: "{inner_pad}",
                if let Some(ic) = item_icon {
                    Icon { name: ic, size: 16, class: icon_cls.to_string() }
                }
                if !compact {
                    span { class: "cw-truncate", "{item_label}" }
                }
            }
            if !compact {
                if let Some(b) = item_badge {
                    span { class: "cw-tabular", style: "{badge_style}", "{b}" }
                }
            }
        }
    }
}

#[component]
pub fn NavigationView(
    brand_title: String,
    #[props(default)] brand_icon: Option<Element>,
    #[props(default)] search_slot: Option<Element>,
    groups: Vec<NavGroup>,
    #[props(default)] footer_items: Vec<NavItem>,
    active_item_id: String,
    on_select_item: EventHandler<String>,
    #[props(default = false)] default_collapsed: bool,
    #[props(default)] top_bar_slot: Option<Element>,
    #[props(default)] on_header_mousedown: Option<EventHandler<MouseEvent>>,
    #[props(default)] on_header_doubleclick: Option<EventHandler<MouseEvent>>,
    children: Element,
) -> Element {
    let mut collapsed = use_signal(|| default_collapsed);
    let mut mobile_open = use_signal(|| false);
    let mut prev_item_id = use_signal(|| active_item_id.clone());
    let mut nav_dir = use_signal(|| "down");

    if *prev_item_id.peek() != active_item_id {
        let prev = prev_item_id.peek().clone();
        let ordered: Vec<&str> = groups
            .iter()
            .flat_map(|g| g.items.iter().map(|i| i.id.as_str()))
            .chain(footer_items.iter().map(|i| i.id.as_str()))
            .collect();
        let old_i = ordered.iter().position(|id| *id == prev.as_str()).unwrap_or(0);
        let new_i = ordered
            .iter()
            .position(|id| *id == active_item_id.as_str())
            .unwrap_or(0);
        nav_dir.set(if new_i < old_i { "up" } else { "down" });
        prev_item_id.set(active_item_id.clone());
    }
    let cur_nav_dir = *nav_dir.peek();

    let is_collapsed = collapsed();
    let header_style = if is_collapsed {
        "height:56px;padding:0 12px;border-bottom:1px solid var(--cw-border);display:flex;align-items:center;justify-content:center;flex-shrink:0;"
    } else {
        "height:56px;padding:0 14px;border-bottom:1px solid var(--cw-border);display:flex;align-items:center;justify-content:space-between;gap:8px;flex-shrink:0;"
    };
    let collapse_aria = if is_collapsed {
        "Expand navigation"
    } else {
        "Collapse navigation"
    };

    let search_clone = search_slot.clone();
    let brand_icon_mobile = brand_icon.clone();
    let drag_sidebar = on_header_mousedown;
    let dbl_sidebar = on_header_doubleclick;

    rsx! {
        div {
            class: "cw-shell",
            AnimatedBackdrop {}
            aside {
                "data-collapsed": "{is_collapsed}",
                class: "cw-panel cw-sidebar",
                div {
                    style: "{header_style}",
                    onmousedown: move |evt| {
                        if let Some(cb) = &drag_sidebar {
                            cb.call(evt);
                        }
                    },
                    ondoubleclick: move |evt| {
                        if let Some(cb) = &dbl_sidebar {
                            cb.call(evt);
                        }
                    },
                    if !is_collapsed {
                        div {
                            class: "cw-row cw-truncate",
                            if let Some(icon_el) = brand_icon {
                                {icon_el}
                            } else {
                                span {
                                    style: "width:10px;height:10px;border-radius:999px;background:var(--cw-accent-primary);\
                                            box-shadow:0 0 10px var(--cw-accent-glow);flex-shrink:0;",
                                }
                            }
                            span {
                                class: "cw-truncate",
                                style: "font-size:14px;font-weight:800;letter-spacing:-0.02em;user-select:none;",
                                "{brand_title}"
                            }
                        }
                    }
                    button {
                        r#type: "button",
                        aria_label: "{collapse_aria}",
                        class: "cw-btn-subtle",
                        style: "width:32px;height:32px;border-radius:10px;display:flex;align-items:center;justify-content:center;cursor:pointer;flex-shrink:0;",
                        onmousedown: move |evt| evt.stop_propagation(),
                        onclick: move |_| collapsed.set(!is_collapsed),
                        Icon { name: IconName::PanelLeft, size: 16, class: "cw-text-muted".to_string() }
                    }
                }

                if !is_collapsed {
                    if let Some(slot) = search_slot {
                        div { style: "padding:12px 12px 6px;flex-shrink:0;", {slot} }
                    }
                }

                nav {
                    style: "flex:1 1 0%;min-height:0;overflow-y:auto;padding:10px;display:flex;flex-direction:column;gap:16px;",
                    for group in groups.iter() {
                        div {
                            key: "{group.id}",
                            style: "display:flex;flex-direction:column;gap:4px;",
                            if !is_collapsed {
                                if let Some(title) = &group.title {
                                    div {
                                        class: "cw-label-caps",
                                        style: "padding:4px 10px;",
                                        "{title}"
                                    }
                                }
                            }
                            for item in group.items.iter() {
                                {render_nav_button(item, &active_item_id, is_collapsed, EventHandler::new(move |id| on_select_item.call(id)))}
                            }
                        }
                    }
                }

                if !footer_items.is_empty() {
                    div {
                        style: "padding:10px;border-top:1px solid var(--cw-border);display:flex;flex-direction:column;gap:4px;flex-shrink:0;",
                        for item in footer_items.iter() {
                            {render_nav_button(item, &active_item_id, is_collapsed, EventHandler::new(move |id| on_select_item.call(id)))}
                        }
                    }
                }
            }

            if mobile_open() {
                div {
                    class: "cw-mobile-drawer-backdrop",
                    onclick: move |_| mobile_open.set(false),
                    aside {
                        class: "cw-panel cw-mobile-sidebar cw-anim-slide-left",
                        onclick: move |evt| evt.stop_propagation(),
                        div {
                            style: "height:56px;padding:0 14px;border-bottom:1px solid var(--cw-border);display:flex;align-items:center;justify-content:space-between;",
                            div {
                                class: "cw-row",
                                if let Some(icon_el) = brand_icon_mobile {
                                    {icon_el}
                                } else {
                                    span { style: "width:10px;height:10px;border-radius:999px;background:var(--cw-accent-primary);" }
                                }
                                span { style: "font-size:14px;font-weight:800;", "{brand_title}" }
                            }
                            button {
                                r#type: "button",
                                aria_label: "Close navigation menu",
                                class: "cw-dock-btn",
                                style: "width:32px;height:32px;border-radius:999px;display:flex;align-items:center;justify-content:center;cursor:pointer;",
                                onclick: move |_| mobile_open.set(false),
                                Icon { name: IconName::X, size: 15 }
                            }
                        }
                        if let Some(slot) = search_clone {
                            div { style: "padding:12px 12px 6px;", {slot} }
                        }
                        nav {
                            style: "flex:1 1 0%;min-height:0;overflow-y:auto;padding:10px;display:flex;flex-direction:column;gap:14px;",
                            for group in groups.iter() {
                                div {
                                    key: "m-{group.id}",
                                    style: "display:flex;flex-direction:column;gap:4px;",
                                    if let Some(title) = &group.title {
                                        div { class: "cw-label-caps", style: "padding:4px 10px;", "{title}" }
                                    }
                                    for item in group.items.iter() {
                                        {render_nav_button(item, &active_item_id, false, EventHandler::new(move |id| {
                                            mobile_open.set(false);
                                            on_select_item.call(id);
                                        }))}
                                    }
                                }
                            }
                        }
                        if !footer_items.is_empty() {
                            div {
                                style: "padding:10px;border-top:1px solid var(--cw-border);display:flex;flex-direction:column;gap:4px;flex-shrink:0;",
                                for item in footer_items.iter() {
                                    {render_nav_button(item, &active_item_id, false, EventHandler::new(move |id| {
                                        mobile_open.set(false);
                                        on_select_item.call(id);
                                    }))}
                                }
                            }
                        }
                    }
                }
            }

            div {
                class: "cw-main-col",
                header {
                    class: "cw-topbar",
                    onmousedown: move |evt| {
                        if let Some(cb) = &on_header_mousedown {
                            cb.call(evt);
                        }
                    },
                    ondoubleclick: move |evt| {
                        if let Some(cb) = &on_header_doubleclick {
                            cb.call(evt);
                        }
                    },
                    div {
                        class: "cw-topbar-inner",
                        button {
                            r#type: "button",
                            aria_label: "Open navigation menu",
                            class: "cw-dock-btn cw-mobile-menu-btn cw-shrink-0",
                            style: "width:34px;height:34px;border-radius:10px;align-items:center;justify-content:center;cursor:pointer;",
                            onmousedown: move |evt| evt.stop_propagation(),
                            onclick: move |_| mobile_open.set(true),
                            Icon { name: IconName::PanelLeft, size: 16 }
                        }
                        if let Some(top) = top_bar_slot {
                            {top}
                        }
                    }
                }
                main {
                    class: "cw-main-scroll",
                    div {
                        key: "{active_item_id}",
                        "data-nav-dir": "{cur_nav_dir}",
                        class: "cw-view-stage cw-w-full",
                        {children}
                    }
                }
            }
        }
    }
}
