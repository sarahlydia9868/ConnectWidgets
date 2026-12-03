use std::rc::Rc;

use dioxus::prelude::*;

use crate::icons::{Icon, IconName};
use crate::overlays::AnchoredFlyout;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ButtonVariant {
    Accent,
    #[default]
    Standard,
    Subtle,
    Outline,
    Danger,
}

impl ButtonVariant {
    pub const fn css_class(self) -> &'static str {
        match self {
            Self::Accent => "cw-btn-accent",
            Self::Standard => "cw-btn-standard",
            Self::Subtle => "cw-btn-subtle",
            Self::Outline => "cw-btn-outline",
            Self::Danger => "cw-btn-danger",
        }
    }

    pub const fn as_label(self) -> &'static str {
        match self {
            Self::Accent => "accent",
            Self::Standard => "standard",
            Self::Subtle => "subtle",
            Self::Outline => "outline",
            Self::Danger => "danger",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ControlSize {
    Sm,
    #[default]
    Md,
    Lg,
}

impl ControlSize {
    pub const fn btn_class(self) -> &'static str {
        match self {
            Self::Sm => "cw-btn-sm",
            Self::Md => "cw-btn-md",
            Self::Lg => "cw-btn-lg",
        }
    }

    pub const fn icon_btn_class(self) -> &'static str {
        match self {
            Self::Sm => "cw-icon-btn-sm",
            Self::Md => "cw-icon-btn-md",
            Self::Lg => "cw-icon-btn-lg",
        }
    }

    pub const fn as_label(self) -> &'static str {
        match self {
            Self::Sm => "sm",
            Self::Md => "md",
            Self::Lg => "lg",
        }
    }
}

#[component]
pub fn Button(
    #[props(default)] variant: ButtonVariant,
    #[props(default)] size: ControlSize,
    #[props(default = false)] loading: bool,
    #[props(default)] left_icon: Option<IconName>,
    #[props(default)] right_icon: Option<IconName>,
    #[props(default = false)] full_width: bool,
    #[props(default = false)] disabled: bool,
    #[props(default = false)] submit: bool,
    #[props(default)] class: String,
    #[props(default)] onclick: Option<EventHandler<MouseEvent>>,
    children: Element,
) -> Element {
    let is_disabled = disabled || loading;
    let width_cls = if full_width { "cw-w-full" } else { "" };
    let btn_type = if submit { "submit" } else { "button" };

    rsx! {
        button {
            r#type: "{btn_type}",
            disabled: is_disabled,
            class: "cw-btn {size.btn_class()} {variant.css_class()} {width_cls} {class}",
            onclick: move |evt| {
                if !is_disabled {
                    if let Some(handler) = &onclick {
                        handler.call(evt);
                    }
                }
            },
            if loading {
                Icon { name: IconName::RotateCcw, size: 15, class: "cw-spin".to_string() }
            } else if let Some(ic) = left_icon {
                Icon { name: ic, size: 15 }
            }
            span { {children} }
            if !loading {
                if let Some(ic) = right_icon {
                    Icon { name: ic, size: 15 }
                }
            }
        }
    }
}

#[component]
pub fn IconButton(
    #[props(default)] variant: ButtonVariant,
    #[props(default)] size: ControlSize,
    #[props(default = false)] active: bool,
    label: String,
    icon: IconName,
    #[props(default = false)] disabled: bool,
    #[props(default)] class: String,
    #[props(default)] onclick: Option<EventHandler<MouseEvent>>,
) -> Element {
    let effective = if active { ButtonVariant::Accent } else { variant };
    let icon_px = match size {
        ControlSize::Sm => 15,
        ControlSize::Md => 16,
        ControlSize::Lg => 18,
    };

    rsx! {
        button {
            r#type: "button",
            aria_label: "{label}",
            title: "{label}",
            disabled: disabled,
            class: "cw-icon-btn {size.icon_btn_class()} {effective.css_class()} {class}",
            onclick: move |evt| {
                if !disabled {
                    if let Some(handler) = &onclick {
                        handler.call(evt);
                    }
                }
            },
            Icon { name: icon, size: icon_px }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum FloatingButtonMode {
    #[default]
    Action,
    Toggle,
}

#[component]
pub fn FloatingButton(
    label: String,
    icon: IconName,
    #[props(default)] mode: FloatingButtonMode,
    #[props(default)] size: ControlSize,
    #[props(default = false)] active: bool,
    #[props(default = false)] disabled: bool,
    #[props(default)] class: String,
    #[props(default)] on_toggle: Option<EventHandler<bool>>,
    #[props(default)] onclick: Option<EventHandler<MouseEvent>>,
) -> Element {
    let (size_cls, icon_px) = match size {
        ControlSize::Sm => ("cw-floating-btn-sm", 16),
        ControlSize::Md => ("cw-floating-btn-md", 18),
        ControlSize::Lg => ("cw-floating-btn-lg", 20),
    };
    let is_toggle = mode == FloatingButtonMode::Toggle;
    let is_active = is_toggle && active;
    let mode_str = if is_toggle { "toggle" } else { "action" };

    rsx! {
        button {
            r#type: "button",
            aria_label: "{label}",
            aria_pressed: if is_toggle { Some(if active { "true" } else { "false" }) } else { None },
            title: "{label}",
            "data-mode": "{mode_str}",
            "data-active": "{is_active}",
            disabled: disabled,
            class: "cw-floating-btn {size_cls} {class}",
            onclick: move |evt| {
                if !disabled {
                    if is_toggle {
                        if let Some(cb) = &on_toggle {
                            cb.call(!active);
                        }
                    }
                    if let Some(handler) = &onclick {
                        handler.call(evt);
                    }
                }
            },
            Icon { name: icon, size: icon_px }
        }
    }
}

#[component]
pub fn ToggleButton(
    pressed: bool,
    on_toggle: EventHandler<bool>,
    #[props(default)] size: ControlSize,
    #[props(default)] left_icon: Option<IconName>,
    #[props(default = false)] disabled: bool,
    children: Element,
) -> Element {
    let variant = if pressed {
        ButtonVariant::Accent
    } else {
        ButtonVariant::Standard
    };

    rsx! {
        Button {
            variant: variant,
            size: size,
            left_icon: left_icon,
            disabled: disabled,
            onclick: move |_| on_toggle.call(!pressed),
            {children}
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct MenuActionItem {
    pub id: String,
    pub label: String,
    pub icon: Option<IconName>,
}

impl MenuActionItem {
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
pub fn SplitButton(
    label: String,
    #[props(default)] icon: Option<IconName>,
    #[props(default = ButtonVariant::Accent)] variant: ButtonVariant,
    #[props(default)] size: ControlSize,
    #[props(default = false)] disabled: bool,
    items: Vec<MenuActionItem>,
    on_primary_click: EventHandler<MouseEvent>,
    on_select_item: EventHandler<String>,
) -> Element {
    let mut open = use_signal(|| false);
    let mut anchor_data: Signal<Option<Rc<MountedData>>> = use_signal(|| None);
    let is_open = open();

    rsx! {
        div {
            class: if is_open { "cw-anchor-wrap cw-flyout-open" } else { "cw-anchor-wrap" },
            onmounted: move |evt| anchor_data.set(Some(evt.data())),
            div {
                class: "cw-split-group",
                button {
                    r#type: "button",
                    disabled: disabled,
                    class: "cw-btn {size.btn_class()} {variant.css_class()} cw-split-primary",
                    onclick: move |evt| on_primary_click.call(evt),
                    if let Some(ic) = icon {
                        Icon { name: ic, size: 15 }
                    }
                    span { "{label}" }
                }
                button {
                    r#type: "button",
                    disabled: disabled,
                    aria_label: "More {label} options",
                    aria_expanded: "{is_open}",
                    class: "cw-btn {size.btn_class()} {variant.css_class()} cw-split-caret",
                    onclick: move |_| {
                        if !disabled {
                            open.set(!is_open);
                        }
                    },
                    Icon {
                        name: if is_open { IconName::ChevronUp } else { IconName::ChevronDown },
                        size: 14,
                    }
                }
            }

            AnchoredFlyout {
                open: is_open,
                anchor: anchor_data,
                align_end: true,
                min_width: 190.0,
                on_close: move |_| open.set(false),
                for item in items.iter() {
                    {
                        let (item_id, key_id) = (item.id.clone(), item.id.clone());
                        let item_label = item.label.clone();
                        let item_icon = item.icon;
                        rsx! {
                            button {
                                key: "{key_id}",
                                r#type: "button",
                                role: "menuitem",
                                class: "cw-menu-item",
                                onclick: move |_| {
                                    open.set(false);
                                    on_select_item.call(item_id.clone());
                                },
                                span {
                                    class: "cw-row",
                                    if let Some(ic) = item_icon {
                                        Icon { name: ic, size: 15, class: "cw-text-muted".to_string() }
                                    }
                                    span { "{item_label}" }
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
pub fn DropDownButton(
    label: String,
    #[props(default)] icon: Option<IconName>,
    #[props(default = ButtonVariant::Standard)] variant: ButtonVariant,
    #[props(default)] size: ControlSize,
    #[props(default = false)] disabled: bool,
    items: Vec<MenuActionItem>,
    on_select_item: EventHandler<String>,
) -> Element {
    let mut open = use_signal(|| false);
    let mut anchor_data: Signal<Option<Rc<MountedData>>> = use_signal(|| None);
    let is_open = open();

    rsx! {
        div {
            class: if is_open { "cw-anchor-wrap cw-flyout-open" } else { "cw-anchor-wrap" },
            onmounted: move |evt| anchor_data.set(Some(evt.data())),
            button {
                r#type: "button",
                disabled: disabled,
                aria_expanded: "{is_open}",
                aria_haspopup: "menu",
                class: "cw-btn {size.btn_class()} {variant.css_class()}",
                onclick: move |_| {
                    if !disabled {
                        open.set(!is_open);
                    }
                },
                if let Some(ic) = icon {
                    Icon { name: ic, size: 15 }
                }
                span { "{label}" }
                Icon {
                    name: if is_open { IconName::ChevronUp } else { IconName::ChevronDown },
                    size: 14,
                }
            }

            AnchoredFlyout {
                open: is_open,
                anchor: anchor_data,
                min_width: 195.0,
                on_close: move |_| open.set(false),
                for item in items.iter() {
                    {
                        let (item_id, key_id) = (item.id.clone(), item.id.clone());
                        let item_label = item.label.clone();
                        let item_icon = item.icon;
                        rsx! {
                            button {
                                key: "{key_id}",
                                r#type: "button",
                                role: "menuitem",
                                class: "cw-menu-item",
                                onclick: move |_| {
                                    open.set(false);
                                    on_select_item.call(item_id.clone());
                                },
                                span {
                                    class: "cw-row",
                                    if let Some(ic) = item_icon {
                                        Icon { name: ic, size: 15, class: "cw-text-muted".to_string() }
                                    }
                                    span { "{item_label}" }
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
pub fn HyperlinkButton(
    #[props(default = "#".to_string())] href: String,
    #[props(default = false)] external: bool,
    #[props(default)] onclick: Option<EventHandler<MouseEvent>>,
    children: Element,
) -> Element {
    rsx! {
        a {
            href: "{href}",
            target: if external { "_blank" } else { "_self" },
            rel: if external { "noopener noreferrer" } else { "" },
            class: "cw-hyperlink",
            onclick: move |evt| {
                if let Some(handler) = &onclick {
                    evt.prevent_default();
                    handler.call(evt);
                }
            },
            span { {children} }
            if external {
                Icon { name: IconName::ExternalLink, size: 14 }
            }
        }
    }
}
