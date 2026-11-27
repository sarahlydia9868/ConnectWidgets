use dioxus::prelude::*;

use super::surfaces::GlassCard;
use crate::feedback::{BadgeSeverity, InfoBadge};
use crate::icons::{Icon, IconName};

#[component]
pub fn BentoGrid(children: Element) -> Element {
    rsx! {
        div {
            class: "cw-bento-grid",
            {children}
        }
    }
}

#[component]
pub fn BentoTile(
    title: String,
    #[props(default)] subtitle: Option<String>,
    #[props(default)] icon: Option<IconName>,
    #[props(default)] badge: Option<String>,
    #[props(default = 1)] col_span: u8,
    #[props(default = 1)] row_span: u8,
    #[props(default)] children: Element,
) -> Element {
    let cs = col_span.clamp(1, 2);
    let rs = row_span.clamp(1, 2);

    rsx! {
        GlassCard {
            interactive: true,
            class: "cw-bento-tile".to_string(),
            style: if cs == 2 && rs == 2 {
                "grid-column:span 2;grid-row:span 2;".to_string()
            } else if cs == 2 {
                "grid-column:span 2;".to_string()
            } else if rs == 2 {
                "grid-row:span 2;".to_string()
            } else {
                String::new()
            },
            div {
                "data-col-span": "{cs}",
                "data-row-span": "{rs}",
                class: "cw-stack-xs",
                div {
                    class: "cw-row-between",
                    div {
                        class: "cw-row",
                        style: "gap:8px;",
                        if let Some(ic) = icon {
                            span {
                                style: "width:30px;height:30px;border-radius:10px;background:rgba(var(--cw-accent-rgb),0.16);\
                                        border:1px solid rgba(var(--cw-accent-border-rgb),0.36);display:flex;align-items:center;justify-content:center;",
                                Icon { name: ic, size: 15, class: "cw-text-accent".to_string() }
                            }
                        }
                        span { class: "cw-text-sm cw-text-fg", style: "font-weight:800;", "{title}" }
                    }
                    if let Some(b) = badge {
                        InfoBadge { value: b, severity: BadgeSeverity::Accent }
                    }
                }
                if let Some(sub) = subtitle {
                    p { class: "cw-text-xs cw-text-muted", style: "margin:0;line-height:1.45;", "{sub}" }
                }
            }
            div {
                {children}
            }
        }
    }
}
