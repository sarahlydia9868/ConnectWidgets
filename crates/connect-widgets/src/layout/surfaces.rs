use dioxus::prelude::*;

#[component]
pub fn GlassPanel(
    #[props(default)] class: String,
    #[props(default)] style: String,
    children: Element,
) -> Element {
    rsx! {
        div {
            class: "cw-panel {class}",
            style: "border-radius: 20px; {style}",
            {children}
        }
    }
}

#[component]
pub fn GlassCard(
    #[props(default = false)] active: bool,
    #[props(default = false)] interactive: bool,
    #[props(default)] class: String,
    #[props(default)] style: String,
    #[props(default)] onclick: Option<EventHandler<MouseEvent>>,
    children: Element,
) -> Element {
    let mut spot: Signal<Option<(f64, f64)>> = use_signal(|| None);
    let base = if active {
        "cw-card-active"
    } else if interactive {
        "cw-card cw-card-interactive"
    } else {
        "cw-card"
    };
    let cur_spot = spot();
    let has_spot = interactive && cur_spot.is_some();
    let spot_vars = match cur_spot {
        Some((sx, sy)) if interactive => format!("--cw-spot-x:{sx:.0}px;--cw-spot-y:{sy:.0}px;"),
        _ => String::new(),
    };

    rsx! {
        div {
            "data-spot": "{has_spot}",
            class: "{base} {class}",
            style: "border-radius: 20px; {spot_vars}{style}",
            onmousemove: move |evt| {
                if interactive {
                    let pt = evt.data().element_coordinates();
                    spot.set(Some((pt.x, pt.y)));
                }
            },
            onmouseleave: move |_| {
                if interactive {
                    spot.set(None);
                }
            },
            onclick: move |evt| {
                if let Some(handler) = &onclick {
                    handler.call(evt);
                }
            },
            {children}
        }
    }
}

#[component]
pub fn SectionHeader(
    title: String,
    #[props(default)] subtitle: Option<String>,
    #[props(default)] action: Option<Element>,
) -> Element {
    rsx! {
        div {
            class: "cw-row-between",
            style: "align-items: flex-start;",
            div {
                h2 {
                    class: "cw-text-fg",
                    style: "font-size: 20px; font-weight: 800; letter-spacing: -0.02em; margin: 0;",
                    "{title}"
                }
                if let Some(sub) = subtitle {
                    p {
                        class: "cw-text-sm cw-text-muted",
                        style: "margin-top: 4px;",
                        "{sub}"
                    }
                }
            }
            if let Some(act) = action {
                {act}
            }
        }
    }
}

#[component]
pub fn Divider(
    #[props(default)] label: Option<String>,
    #[props(default = false)] vertical: bool,
) -> Element {
    if vertical {
        return rsx! {
            div {
                role: "separator",
                style: "width:1px;align-self:stretch;background:var(--cw-border);",
            }
        };
    }

    if let Some(lbl) = label {
        rsx! {
            div {
                role: "separator",
                class: "cw-row cw-w-full",
                span { style: "height:1px;flex:1 1 0%;background:var(--cw-border);" }
                span { class: "cw-label-caps", "{lbl}" }
                span { style: "height:1px;flex:1 1 0%;background:var(--cw-border);" }
            }
        }
    } else {
        rsx! {
            div {
                role: "separator",
                style: "height:1px;width:100%;background:var(--cw-border);",
            }
        }
    }
}
