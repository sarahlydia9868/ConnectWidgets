use dioxus::prelude::*;

use super::tabs::TabOption;
use crate::icons::Icon;

/// Visual presentation for [`PillTabs`].
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum PillNavVariant {
    /// Full-width panel / inspector text tabs separated by a bottom hairline.
    #[default]
    Bar,
    /// Shrink-wrapped inline pill switcher inside tool rows and sidebars.
    Compact,
    /// Frosted floating canvas pill switcher with a solid accent active chip.
    Frosted,
}

impl PillNavVariant {
    fn class_name(self) -> &'static str {
        match self {
            Self::Bar => "cw-pill-nav cw-pill-nav--bar",
            Self::Compact => "cw-pill-nav cw-pill-nav--compact",
            Self::Frosted => "cw-pill-nav cw-pill-nav--frosted",
        }
    }
}

/// Lightweight instant-switching pill text navigation with zero glider layout lag.
#[component]
pub fn PillTabs(
    tabs: Vec<TabOption>,
    active_tab: String,
    on_change: EventHandler<String>,
    #[props(default)] variant: PillNavVariant,
    /// Removes the outer frosted pill chrome when nested inside a composite floating toolbar.
    #[props(default)]
    embedded: bool,
    #[props(default)] class: String,
    #[props(default)] aria_label: Option<String>,
) -> Element {
    let mut cls = String::from(variant.class_name());
    if embedded {
        cls.push_str(" is-embedded");
    }
    if !class.trim().is_empty() {
        cls.push(' ');
        cls.push_str(class.trim());
    }
    let icon_size = match variant {
        PillNavVariant::Bar => 13,
        PillNavVariant::Compact | PillNavVariant::Frosted => 12,
    };

    rsx! {
        div {
            role: "tablist",
            aria_label: aria_label,
            class: "{cls}",
            for tab in tabs.iter() {
                {
                    let active = tab.id == active_tab;
                    let tab_id = tab.id.clone();
                    let tab_lbl = tab.label.clone();
                    let tab_icon = tab.icon;
                    rsx! {
                        button {
                            key: "{tab.id}",
                            r#type: "button",
                            role: "tab",
                            aria_selected: "{active}",
                            class: "cw-pill-nav-tab",
                            onclick: move |_| on_change.call(tab_id.clone()),
                            if let Some(ic) = tab_icon {
                                Icon { name: ic, size: icon_size }
                            }
                            span { "{tab_lbl}" }
                        }
                    }
                }
            }
        }
    }
}
