use std::rc::Rc;

use dioxus::prelude::*;

pub fn compute_relative_spot(client: (f64, f64), origin: (f64, f64)) -> (f64, f64) {
    (client.0 - origin.0, client.1 - origin.1)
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
            style: "border-radius: 20px; {style}",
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
    let mut card_el: Signal<Option<Rc<MountedData>>> = use_signal(|| None);
    let mut card_origin: Signal<Option<(f64, f64)>> = use_signal(|| None);
    let mut last_client: Signal<Option<(f64, f64)>> = use_signal(|| None);
    let mut refreshing = use_signal(|| false);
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
        Some((sx, sy)) if interactive => format!("--cw-spot-x:{sx:.1}px;--cw-spot-y:{sy:.1}px;"),
        _ => String::new(),
    };

    rsx! {
        div {
            "data-spot": "{has_spot}",
            class: "{base} {class}",
            style: "border-radius: 20px; {spot_vars}{style}",
            onmounted: move |evt| card_el.set(Some(evt.data())),
            onmouseenter: move |evt| {
                if !interactive {
                    return;
                }
                let c = evt.data().client_coordinates();
                last_client.set(Some((c.x, c.y)));
                spawn(async move {
                    if let Some(el) = card_el() {
                        if let Ok(r) = el.get_client_rect().await {
                            let origin = (r.origin.x, r.origin.y);
                            card_origin.set(Some(origin));
                            if let Some(latest) = last_client() {
                                spot.set(Some(compute_relative_spot(latest, origin)));
                            }
                        }
                    }
                });
            },
            onmousemove: move |evt| {
                if !interactive {
                    return;
                }
                let c = evt.data().client_coordinates();
                let client = (c.x, c.y);
                last_client.set(Some(client));
                if let Some(origin) = card_origin() {
                    spot.set(Some(compute_relative_spot(client, origin)));
                }
                if !refreshing() {
                    refreshing.set(true);
                    spawn(async move {
                        if let Some(el) = card_el() {
                            if let Ok(r) = el.get_client_rect().await {
                                let origin = (r.origin.x, r.origin.y);
                                if last_client().is_some() {
                                    card_origin.set(Some(origin));
                                }
                                if let Some(latest) = last_client() {
                                    spot.set(Some(compute_relative_spot(latest, origin)));
                                }
                            }
                        }
                        refreshing.set(false);
                    });
                }
            },
            onmouseleave: move |_| {
                if interactive {
                    last_client.set(None);
                    card_origin.set(None);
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
