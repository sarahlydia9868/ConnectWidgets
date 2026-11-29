use std::rc::Rc;

use dioxus::prelude::*;

use super::anchored_flyout::AnchoredFlyout;
use super::focus_trap::{boundary_enabled_menu_index, step_enabled_menu_index};
use crate::icons::{Icon, IconName};
use crate::inputs::{Button, ButtonVariant, ControlSize};

#[component]
pub fn Popover(
    label: String,
    #[props(default = ButtonVariant::Standard)] variant: ButtonVariant,
    #[props(default)] icon: Option<IconName>,
    #[props(default = false)] align_end: bool,
    children: Element,
) -> Element {
    let mut open = use_signal(|| false);
    let mut anchor_data: Signal<Option<Rc<MountedData>>> = use_signal(|| None);
    let is_open = open();

    rsx! {
        div {
            class: if is_open { "cw-anchor-wrap cw-flyout-open" } else { "cw-anchor-wrap" },
            onmounted: move |evt| anchor_data.set(Some(evt.data())),
            onkeydown: move |evt| {
                if is_open && evt.key() == Key::Escape {
                    evt.prevent_default();
                    open.set(false);
                }
            },
            Button {
                variant: variant,
                left_icon: icon,
                onclick: move |_| open.set(!is_open),
                "{label}"
            }
            AnchoredFlyout {
                open: is_open,
                anchor: anchor_data,
                align_end: align_end,
                min_width: 240.0,
                role: "dialog".to_string(),
                extra_style: "padding:16px;".to_string(),
                on_close: move |_| open.set(false),
                {children}
            }
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct FlyoutMenuItem {
    pub id: String,
    pub label: String,
    pub icon: Option<IconName>,
    pub shortcut: Option<String>,
    pub danger: bool,
    pub divider_before: bool,
    pub disabled: bool,
}

impl FlyoutMenuItem {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            shortcut: None,
            danger: false,
            divider_before: false,
            disabled: false,
        }
    }

    pub fn with_icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn with_shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    pub fn danger_with_divider(mut self) -> Self {
        self.danger = true;
        self.divider_before = true;
        self
    }
}

#[component]
pub fn MenuFlyout(
    label: String,
    #[props(default = ButtonVariant::Standard)] variant: ButtonVariant,
    #[props(default)] icon: Option<IconName>,
    #[props(default = false)] align_end: bool,
    items: Vec<FlyoutMenuItem>,
    on_select: EventHandler<String>,
) -> Element {
    let mut open = use_signal(|| false);
    let mut highlight_idx: Signal<Option<usize>> = use_signal(|| None);
    let mut anchor_data: Signal<Option<Rc<MountedData>>> = use_signal(|| None);
    let is_open = open();
    let cur_hi = highlight_idx();
    let enabled_flags: Vec<bool> = items.iter().map(|it| !it.disabled).collect();
    let items_for_key = items.clone();

    rsx! {
        div {
            class: if is_open { "cw-anchor-wrap cw-flyout-open" } else { "cw-anchor-wrap" },
            onmounted: move |evt| anchor_data.set(Some(evt.data())),
            onkeydown: move |evt| {
                match evt.key() {
                    Key::Escape if is_open => {
                        evt.prevent_default();
                        open.set(false);
                        highlight_idx.set(None);
                    }
                    Key::ArrowDown => {
                        evt.prevent_default();
                        if !is_open {
                            open.set(true);
                            highlight_idx.set(boundary_enabled_menu_index(&enabled_flags, false));
                        } else {
                            highlight_idx.set(step_enabled_menu_index(&enabled_flags, highlight_idx(), 1));
                        }
                    }
                    Key::ArrowUp => {
                        evt.prevent_default();
                        if !is_open {
                            open.set(true);
                            highlight_idx.set(boundary_enabled_menu_index(&enabled_flags, true));
                        } else {
                            highlight_idx.set(step_enabled_menu_index(&enabled_flags, highlight_idx(), -1));
                        }
                    }
                    Key::Home if is_open => {
                        evt.prevent_default();
                        highlight_idx.set(boundary_enabled_menu_index(&enabled_flags, false));
                    }
                    Key::End if is_open => {
                        evt.prevent_default();
                        highlight_idx.set(boundary_enabled_menu_index(&enabled_flags, true));
                    }
                    Key::Enter if is_open => {
                        if let Some(idx) = highlight_idx() {
                            if let Some(item) = items_for_key.get(idx) {
                                if !item.disabled {
                                    evt.prevent_default();
                                    open.set(false);
                                    highlight_idx.set(None);
                                    on_select.call(item.id.clone());
                                }
                            }
                        }
                    }
                    _ => {}
                }
            },
            Button {
                variant: variant,
                left_icon: icon,
                right_icon: Some(if is_open { IconName::ChevronUp } else { IconName::ChevronDown }),
                onclick: move |_| {
                    let next = !is_open;
                    open.set(next);
                    highlight_idx.set(None);
                },
                "{label}"
            }

            AnchoredFlyout {
                open: is_open,
                anchor: anchor_data,
                align_end: align_end,
                min_width: 210.0,
                on_close: move |_| {
                    open.set(false);
                    highlight_idx.set(None);
                },
                for (idx, item) in items.iter().enumerate() {
                    {
                        let id = item.id.clone();
                        let lbl = item.label.clone();
                        let ic = item.icon;
                        let sc = item.shortcut.clone();
                        let danger = item.danger;
                        let div_before = item.divider_before;
                        let disabled = item.disabled;
                        let is_hi = cur_hi == Some(idx);
                        rsx! {
                            div {
                                key: "{item.id}",
                                if div_before {
                                    div { style: "height:1px;background:var(--cw-border);margin:4px 0;" }
                                }
                                button {
                                    r#type: "button",
                                    role: "menuitem",
                                    disabled: disabled,
                                    "data-danger": "{danger}",
                                    "data-highlighted": "{is_hi}",
                                    class: "cw-menu-item",
                                    onmouseenter: move |_| {
                                        if !disabled {
                                            highlight_idx.set(Some(idx));
                                        }
                                    },
                                    onmouseleave: move |_| {
                                        if highlight_idx() == Some(idx) {
                                            highlight_idx.set(None);
                                        }
                                    },
                                    onclick: move |_| {
                                        if !disabled {
                                            open.set(false);
                                            highlight_idx.set(None);
                                            on_select.call(id.clone());
                                        }
                                    },
                                    span {
                                        class: "cw-row",
                                        if let Some(icon_name) = ic {
                                            Icon { name: icon_name, size: 14 }
                                        }
                                        span { "{lbl}" }
                                    }
                                    if let Some(shortcut) = sc {
                                        span { class: "cw-mono cw-text-xs cw-text-subtle", "{shortcut}" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn Tooltip(
    text: String,
    children: Element,
) -> Element {
    let mut visible = use_signal(|| false);
    let mut coords: Signal<(f64, f64, bool)> = use_signal(|| (0.0, 0.0, false));
    let mut anchor_data: Signal<Option<Rc<MountedData>>> = use_signal(|| None);
    let is_vis = visible();
    let (cx, cy, ready) = coords();
    let (tip_cls, tip_vis) = if ready {
        ("cw-flyout cw-anim-fade cw-text-xs", "opacity:1;")
    } else {
        ("cw-flyout cw-text-xs", "opacity:0;")
    };

    rsx! {
        span {
            class: if is_vis { "cw-anchor-wrap cw-flyout-open" } else { "cw-anchor-wrap" },
            onmounted: move |evt| anchor_data.set(Some(evt.data())),
            onmouseenter: move |_| {
                visible.set(true);
                spawn(async move {
                    if let Some(el) = anchor_data() {
                        if let Ok(r) = el.get_client_rect().await {
                            let center_x = r.origin.x + r.size.width / 2.0;
                            let top_y = (r.origin.y - 8.0).max(8.0);
                            coords.set((center_x, top_y, true));
                        }
                    }
                });
            },
            onmouseleave: move |_| {
                visible.set(false);
                coords.set((0.0, 0.0, false));
            },
            {children}
            if is_vis {
                span {
                    role: "tooltip",
                    class: "{tip_cls}",
                    style: "position:fixed;left:{cx:.1}px;top:{cy:.1}px;transform:translate(-50%,-100%);\
                            z-index:9300;padding:6px 11px;border-radius:10px;white-space:nowrap;pointer-events:none;font-weight:600;{tip_vis}",
                    "{text}"
                }
            }
        }
    }
}

#[component]
pub fn TeachingTip(
    is_open: bool,
    on_close: EventHandler<MouseEvent>,
    title: String,
    subtitle: String,
    #[props(default)] icon: Option<IconName>,
    #[props(default)] action_label: Option<String>,
    #[props(default)] on_action: Option<EventHandler<MouseEvent>>,
) -> Element {
    if !is_open {
        return rsx! {};
    }

    rsx! {
        div {
            role: "region",
            aria_label: "{title}",
            class: "cw-flyout cw-anim-pop cw-stack-sm",
            style: "border-radius:18px;padding:16px;max-width:400px;border-color:rgba(var(--cw-accent-border-rgb),0.5);",
            div {
                class: "cw-row-between",
                style: "align-items:flex-start;",
                div {
                    class: "cw-row",
                    style: "align-items:flex-start;",
                    if let Some(ic) = icon {
                        span {
                            style: "width:32px;height:32px;border-radius:10px;background:rgba(var(--cw-accent-rgb),0.2);\
                                    display:flex;align-items:center;justify-content:center;flex-shrink:0;",
                            Icon { name: ic, size: 16, class: "cw-text-accent".to_string() }
                        }
                    }
                    div {
                        class: "cw-stack-xs",
                        h4 { class: "cw-text-sm cw-text-fg", style: "font-weight:700;margin:0;", "{title}" }
                        p { class: "cw-text-xs cw-text-muted", "{subtitle}" }
                    }
                }
                button {
                    r#type: "button",
                    aria_label: "Dismiss tip",
                    class: "cw-text-subtle",
                    style: "cursor:pointer;display:flex;padding:2px;",
                    onclick: move |evt| on_close.call(evt),
                    Icon { name: IconName::X, size: 14 }
                }
            }
            if let Some(act_lbl) = action_label {
                div {
                    style: "display:flex;justify-content:flex-end;",
                    Button {
                        size: ControlSize::Sm,
                        variant: ButtonVariant::Accent,
                        onclick: move |evt: MouseEvent| {
                            if let Some(act) = &on_action {
                                act.call(evt.clone());
                            }
                            on_close.call(evt);
                        },
                        "{act_lbl}"
                    }
                }
            }
        }
    }
}
