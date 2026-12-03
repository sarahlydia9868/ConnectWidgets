use dioxus::prelude::*;

pub fn compute_relative_spot(client: (f64, f64), origin: (f64, f64)) -> (f64, f64) {
    (client.0 - origin.0, client.1 - origin.1)
}

#[component]
pub fn DotBackdrop(
    #[props(default)] class: String,
    #[props(default)] style: String,
    children: Element,
) -> Element {
    rsx! {
        div {
            class: "cw-dot-surface {class}",
            style: "{style}",
            {children}
        }
    }
}

#[component]
pub fn Panel(
    #[props(default)] class: String,
    #[props(default)] style: String,
    children: Element,
) -> Element {
    rsx! {
        div {
            class: "cw-panel {class}",
            style: "border-radius: var(--cw-radius-lg, 20px); {style}",
            {children}
        }
    }
}

#[component]
pub fn Card(
    #[props(default = false)] active: bool,
    #[props(default = false)] interactive: bool,
    #[props(default)] class: String,
    #[props(default)] style: String,
    #[props(default)] onclick: Option<EventHandler<MouseEvent>>,
    children: Element,
) -> Element {
    let base = if active && (interactive || onclick.is_some()) {
        "cw-card-active cw-card-interactive"
    } else if active {
        "cw-card-active"
    } else if interactive || onclick.is_some() {
        "cw-card cw-card-interactive"
    } else {
        "cw-card"
    };

    if interactive || onclick.is_some() {
        rsx! {
            button {
                r#type: "button",
                "data-active": "{active}",
                class: "{base} {class}",
                style: "border-radius: var(--cw-radius-lg, 16px); {style}",
                onclick: move |evt| {
                    if let Some(handler) = &onclick {
                        handler.call(evt);
                    }
                },
                {children}
            }
        }
    } else {
        rsx! {
            div {
                class: "{base} {class}",
                style: "border-radius: var(--cw-radius-lg, 16px); {style}",
                {children}
            }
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
