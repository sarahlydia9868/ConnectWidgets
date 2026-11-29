use std::rc::Rc;

use dioxus::prelude::*;

use super::focus_trap::use_presence;
use crate::theme::use_connect_theme;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct FlyoutPlacement {
    pub left: f64,
    pub top: Option<f64>,
    pub bottom: Option<f64>,
    pub min_width: f64,
    pub max_height: f64,
    pub ready: bool,
}

impl Default for FlyoutPlacement {
    fn default() -> Self {
        Self {
            left: 0.0,
            top: Some(0.0),
            bottom: None,
            min_width: 180.0,
            max_height: 280.0,
            ready: false,
        }
    }
}

pub async fn measure_flyout_placement(
    anchor: &Option<Rc<MountedData>>,
    viewport_size: (f64, f64),
    align_end: bool,
    match_width: bool,
    min_width: f64,
    estimated_height: f64,
) -> FlyoutPlacement {
    let (vw, vh) = viewport_size;
    let margin = 12.0;
    let gap = 6.0;

    let Some(el) = anchor else {
        return FlyoutPlacement::default();
    };
    let Ok(rect) = el.get_client_rect().await else {
        return FlyoutPlacement::default();
    };

    let avail_w = (vw - margin * 2.0).max(140.0);
    let target_w = if match_width {
        rect.size.width.max(min_width)
    } else {
        min_width.max(rect.size.width)
    }
    .min(avail_w);

    let mut left = if align_end {
        rect.origin.x + rect.size.width - target_w
    } else {
        rect.origin.x
    };
    if left + target_w > vw - margin {
        left = (vw - target_w - margin).max(margin);
    }
    if left < margin {
        left = margin;
    }

    let anchor_bottom = rect.origin.y + rect.size.height;
    let space_below = (vh - anchor_bottom - margin).max(80.0);
    let space_above = (rect.origin.y - margin).max(80.0);

    let max_cap = estimated_height.max(360.0);
    if space_below < estimated_height && space_above > space_below {
        FlyoutPlacement {
            left,
            top: None,
            bottom: Some((vh - rect.origin.y + gap).max(margin)),
            min_width: target_w,
            max_height: (space_above - gap).clamp(120.0, max_cap),
            ready: true,
        }
    } else {
        FlyoutPlacement {
            left,
            top: Some((anchor_bottom + gap).max(margin)),
            bottom: None,
            min_width: target_w,
            max_height: (space_below - gap).clamp(120.0, max_cap),
            ready: true,
        }
    }
}

#[component]
pub fn AnchoredFlyout(
    open: bool,
    anchor: Signal<Option<Rc<MountedData>>>,
    on_close: EventHandler<MouseEvent>,
    #[props(default = false)] align_end: bool,
    #[props(default = false)] match_width: bool,
    #[props(default = 190.0)] min_width: f64,
    #[props(default = 240.0)] estimated_height: f64,
    #[props(default = "menu".to_string())] role: String,
    #[props(default)] extra_style: String,
    children: Element,
) -> Element {
    let theme = use_connect_theme();
    let mut placement = use_signal(FlyoutPlacement::default);
    let (mounted, closing) = use_presence(open, 145);

    use_effect(use_reactive!(|(open, mounted)| {
        if open {
            spawn(async move {
                let vp = theme.viewport_size().await;
                let anchor_rc = anchor();
                let measured = measure_flyout_placement(
                    &anchor_rc,
                    vp,
                    align_end,
                    match_width,
                    min_width,
                    estimated_height,
                )
                .await;
                placement.set(measured);
            });
        } else if !mounted {
            placement.set(FlyoutPlacement::default());
        }
    }));

    if !mounted {
        return rsx! {};
    }

    let p = placement();
    let vert_pos = match (p.top, p.bottom) {
        (Some(t), _) => format!("top:max({t:.1}px, calc(var(--cw-safe-top, 0px) + 8px));"),
        (None, Some(b)) => format!("bottom:max({b:.1}px, calc(var(--cw-safe-bottom, 0px) + 8px));"),
        _ => "top:0px;".to_string(),
    };
    let (panel_cls, vis) = if closing && p.ready {
        ("cw-flyout cw-flyout-out", "pointer-events:none;")
    } else if p.ready {
        ("cw-flyout cw-anim-flyout", "opacity:1;")
    } else {
        ("cw-flyout", "opacity:0;pointer-events:none;")
    };
    let panel_style = format!(
        "position:fixed;left:{:.1}px;{vert_pos}min-width:{:.1}px;max-width:calc(100vw - 24px);max-height:{:.1}px;\
         z-index:9200;overflow-y:auto;border-radius:16px;padding:6px;display:flex;\
         flex-direction:column;gap:3px;{vis}{extra_style}",
        p.left, p.min_width, p.max_height
    );

    rsx! {
        if !closing {
            div {
                class: "cw-backdrop-dismiss",
                style: "z-index:9100;",
                onclick: move |evt| on_close.call(evt),
            }
        }
        div {
            role: "{role}",
            class: "{panel_cls}",
            style: "{panel_style}",
            {children}
        }
    }
}
