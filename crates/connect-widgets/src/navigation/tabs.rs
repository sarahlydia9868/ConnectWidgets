use std::rc::Rc;

use dioxus::prelude::*;

use crate::icons::{Icon, IconName};

#[derive(Clone, Copy, PartialEq, Default)]
struct IndicatorGeometry {
    left: f64,
    top: f64,
    width: f64,
    height: f64,
    ready: bool,
    animated: bool,
}

fn use_tab_glider(
    options: &[TabOption],
    active_id: &str,
    border_inset: f64,
) -> (
    Signal<Option<Rc<MountedData>>>,
    Signal<Vec<(String, Rc<MountedData>)>>,
    Signal<u32>,
    IndicatorGeometry,
) {
    let bar_el: Signal<Option<Rc<MountedData>>> = use_signal(|| None);
    let btn_els: Signal<Vec<(String, Rc<MountedData>)>> = use_signal(Vec::new);
    let layout_tick = use_signal(|| 0_u32);
    let mut geometry = use_signal(IndicatorGeometry::default);
    let mut tracked_key = use_signal(String::new);

    let next_key = format!(
        "{active_id}\x1e{}",
        options
            .iter()
            .map(|o| format!("{}:{}", o.id, o.label))
            .collect::<Vec<_>>()
            .join("\x1f")
    );
    if *tracked_key.peek() != next_key {
        tracked_key.set(next_key);
    }

    use_effect(move || {
        let key = tracked_key();
        let _tick = layout_tick();
        let target_id = key.split('\x1e').next().unwrap_or_default().to_string();
        let bar_opt = bar_el();
        let btn_opt = btn_els
            .read()
            .iter()
            .find(|(id, _)| id == &target_id)
            .map(|(_, rc)| rc.clone());

        if let (Some(bar_rc), Some(btn_rc)) = (bar_opt, btn_opt) {
            spawn(async move {
                if let (Ok(bar_r), Ok(btn_r)) =
                    (bar_rc.get_client_rect().await, btn_rc.get_client_rect().await)
                {
                    if btn_r.size.width > 0.5 {
                        let prev = *geometry.peek();
                        let next = IndicatorGeometry {
                            left: (btn_r.origin.x - bar_r.origin.x - border_inset).max(0.0),
                            top: (btn_r.origin.y - bar_r.origin.y - border_inset).max(0.0),
                            width: btn_r.size.width,
                            height: btn_r.size.height,
                            ready: true,
                            animated: prev.ready,
                        };
                        if prev != next {
                            geometry.set(next);
                        }
                    }
                }
            });
        }
    });

    (bar_el, btn_els, layout_tick, geometry())
}

fn register_tab_mount(
    mut btn_els: Signal<Vec<(String, Rc<MountedData>)>>,
    id: String,
    data: Rc<MountedData>,
) {
    let mut list = btn_els.write();
    if let Some(slot) = list.iter_mut().find(|(existing, _)| existing == &id) {
        slot.1 = data;
    } else {
        list.push((id, data));
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct TabOption {
    pub id: String,
    pub label: String,
    pub icon: Option<IconName>,
}

impl TabOption {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
        }
    }

    pub fn with_icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }
}

#[component]
pub fn SegmentedControl(
    options: Vec<TabOption>,
    value: String,
    on_change: EventHandler<String>,
) -> Element {
    let (mut bar_el, btn_els, mut layout_tick, geo) = use_tab_glider(&options, &value, 1.0);
    let glider_vis = if geo.ready { "opacity:1;" } else { "opacity:0;" };
    let glider_style = format!(
        "width:{:.1}px;transform:translate3d({:.1}px,0,0);{glider_vis}",
        geo.width, geo.left
    );

    rsx! {
        div {
            role: "tablist",
            class: "cw-pill-bar",
            style: "display:inline-flex;align-items:center;padding:4px;border-radius:14px;gap:4px;",
            onmounted: move |evt| bar_el.set(Some(evt.data())),
            onresize: move |_| layout_tick.set(layout_tick() + 1),
            span {
                aria_hidden: "true",
                "data-animated": "{geo.animated}",
                class: "cw-pill-indicator cw-seg-glider",
                style: "{glider_style}",
            }
            for opt in options.iter() {
                {
                    let active = opt.id == value;
                    let opt_id = opt.id.clone();
                    let mount_id = opt.id.clone();
                    let opt_lbl = opt.label.clone();
                    let opt_icon = opt.icon;
                    let item_cls = if active && !geo.ready {
                        "cw-seg-tab cw-pill-indicator cw-row cw-text-xs"
                    } else {
                        "cw-seg-tab cw-row cw-text-xs"
                    };
                    rsx! {
                        button {
                            key: "{opt.id}",
                            r#type: "button",
                            role: "tab",
                            aria_selected: "{active}",
                            class: "{item_cls}",
                            onmounted: move |evt| register_tab_mount(btn_els, mount_id.clone(), evt.data()),
                            onclick: move |_| on_change.call(opt_id.clone()),
                            if let Some(ic) = opt_icon {
                                Icon { name: ic, size: 14 }
                            }
                            span { "{opt_lbl}" }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn PivotTabs(
    tabs: Vec<TabOption>,
    active_tab: String,
    on_change: EventHandler<String>,
) -> Element {
    let (mut bar_el, btn_els, mut layout_tick, geo) = use_tab_glider(&tabs, &active_tab, 0.0);
    let glider_vis = if geo.ready { "opacity:1;" } else { "opacity:0;" };
    let glider_y = (geo.top + geo.height - 2.5).max(0.0);
    let glider_style = format!(
        "width:{:.1}px;transform:translate3d({:.1}px,{:.1}px,0);{glider_vis}",
        geo.width, geo.left, glider_y
    );

    rsx! {
        div {
            role: "tablist",
            class: "cw-row-wrap",
            style: "position:relative;column-gap:18px;row-gap:4px;border-bottom:1px solid var(--cw-border);",
            onmounted: move |evt| bar_el.set(Some(evt.data())),
            onresize: move |_| layout_tick.set(layout_tick() + 1),
            span {
                aria_hidden: "true",
                "data-animated": "{geo.animated}",
                class: "cw-pivot-glider",
                style: "{glider_style}",
            }
            for tab in tabs.iter() {
                {
                    let active = tab.id == active_tab;
                    let tab_id = tab.id.clone();
                    let mount_id = tab.id.clone();
                    let tab_lbl = tab.label.clone();
                    let tab_icon = tab.icon;
                    let text_cls = if active {
                        "cw-row cw-text-sm cw-text-fg"
                    } else {
                        "cw-row cw-text-sm cw-text-muted"
                    };
                    rsx! {
                        button {
                            key: "{tab.id}",
                            r#type: "button",
                            role: "tab",
                            aria_selected: "{active}",
                            class: "{text_cls}",
                            style: "position:relative;padding:9px 6px 11px;font-weight:700;cursor:pointer;gap:6px;transition:color 0.2s ease;",
                            onmounted: move |evt| register_tab_mount(btn_els, mount_id.clone(), evt.data()),
                            onclick: move |_| on_change.call(tab_id.clone()),
                            if let Some(ic) = tab_icon {
                                Icon { name: ic, size: 15 }
                            }
                            span { "{tab_lbl}" }
                            if active && !geo.ready {
                                span {
                                    style: "position:absolute;left:0;right:0;bottom:-1px;height:2.5px;border-radius:999px;background:var(--cw-accent-primary);",
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct TabViewItem {
    pub id: String,
    pub title: String,
    pub icon: Option<IconName>,
}

impl TabViewItem {
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            icon: None,
        }
    }

    pub fn with_icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }
}

#[component]
pub fn TabView(
    tabs: Vec<TabViewItem>,
    active_tab_id: String,
    on_select_tab: EventHandler<String>,
    #[props(default)] on_close_tab: Option<EventHandler<String>>,
    #[props(default)] on_add_tab: Option<EventHandler<MouseEvent>>,
    children: Element,
) -> Element {
    let has_close = on_close_tab.is_some();
    let item_pad = if has_close {
        "padding:0 10px 0 14px;"
    } else {
        "padding:0 15px;"
    };

    let glider_opts: Vec<TabOption> = tabs
        .iter()
        .map(|t| TabOption::new(t.id.clone(), t.title.clone()))
        .collect();
    let (mut bar_el, btn_els, mut layout_tick, geo) = use_tab_glider(&glider_opts, &active_tab_id, 0.0);
    let glider_vis = if geo.ready { "opacity:1;" } else { "opacity:0;" };
    let glider_style = format!(
        "width:{:.1}px;transform:translate3d({:.1}px,0,0);{glider_vis}",
        geo.width, geo.left
    );

    let mut prev_tab_id = use_signal(|| active_tab_id.clone());
    let mut tab_dir = use_signal(|| "right");
    if *prev_tab_id.peek() != active_tab_id {
        let prev = prev_tab_id.peek().clone();
        let old_i = tabs.iter().position(|t| t.id == prev).unwrap_or(0);
        let new_i = tabs.iter().position(|t| t.id == active_tab_id).unwrap_or(0);
        tab_dir.set(if new_i < old_i { "left" } else { "right" });
        prev_tab_id.set(active_tab_id.clone());
    }
    let cur_tab_dir = *tab_dir.peek();

    rsx! {
        div {
            class: "cw-card cw-w-full",
            style: "border-radius:18px;overflow:hidden;",
            div {
                role: "tablist",
                class: "cw-tabview-strip cw-no-scrollbar",
                onmounted: move |evt| bar_el.set(Some(evt.data())),
                onresize: move |_| layout_tick.set(layout_tick() + 1),
                span {
                    aria_hidden: "true",
                    "data-animated": "{geo.animated}",
                    class: "cw-tabview-glider",
                    style: "{glider_style}",
                }
                for tab in tabs.iter() {
                    {
                        let active = tab.id == active_tab_id;
                        let tab_id = tab.id.clone();
                        let mount_id = tab.id.clone();
                        let close_id = tab.id.clone();
                        let tab_title = tab.title.clone();
                        let tab_icon = tab.icon;
                        rsx! {
                            div {
                                key: "{tab.id}",
                                role: "tab",
                                aria_selected: "{active}",
                                "data-active": "{active}",
                                class: "cw-tab-chip",
                                style: "{item_pad}",
                                onmounted: move |evt| register_tab_mount(btn_els, mount_id.clone(), evt.data()),
                                onclick: move |_| on_select_tab.call(tab_id.clone()),
                                if let Some(ic) = tab_icon {
                                    span {
                                        class: "cw-tab-chip-icon cw-row",
                                        Icon { name: ic, size: 14, class: "cw-text-accent".to_string() }
                                    }
                                }
                                span { class: "cw-text-xs", "{tab_title}" }
                                if active && !geo.ready {
                                    span {
                                        style: "position:absolute;left:8px;right:8px;bottom:0;height:2.5px;border-radius:999px;background:var(--cw-accent-primary);",
                                    }
                                }
                                if let Some(close_fn) = &on_close_tab {
                                    {
                                        let close_handler = *close_fn;
                                        rsx! {
                                            button {
                                                r#type: "button",
                                                aria_label: "Close {tab_title}",
                                                class: "cw-btn-subtle cw-text-subtle",
                                                style: "width:20px;height:20px;display:inline-flex;align-items:center;justify-content:center;border-radius:6px;cursor:pointer;",
                                                onclick: move |evt| {
                                                    evt.stop_propagation();
                                                    close_handler.call(close_id.clone());
                                                },
                                                Icon { name: IconName::X, size: 12 }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                if let Some(add_fn) = &on_add_tab {
                    {
                        let add_handler = *add_fn;
                        rsx! {
                            button {
                                r#type: "button",
                                aria_label: "Add tab",
                                class: "cw-btn-subtle",
                                style: "width:30px;height:30px;border-radius:9px;display:inline-flex;align-items:center;justify-content:center;cursor:pointer;margin:0 2px 3px;flex-shrink:0;",
                                onclick: move |evt| add_handler.call(evt),
                                Icon { name: IconName::Plus, size: 14 }
                            }
                        }
                    }
                }
            }
            div {
                key: "{active_tab_id}",
                "data-tab-dir": "{cur_tab_dir}",
                class: "cw-tab-stage",
                style: "padding:16px 18px;",
                {children}
            }
        }
    }
}
