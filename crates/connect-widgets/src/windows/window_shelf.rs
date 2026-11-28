use dioxus::prelude::*;

use crate::icons::{Icon, IconName};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ResizeDirection {
    N,
    S,
    E,
    W,
    Ne,
    Nw,
    Se,
    Sw,
}

impl ResizeDirection {
    pub const ALL: [Self; 8] = [
        Self::N,
        Self::S,
        Self::W,
        Self::E,
        Self::Nw,
        Self::Ne,
        Self::Sw,
        Self::Se,
    ];

    pub const INLINE: [Self; 3] = [Self::E, Self::S, Self::Se];

    pub const fn handle_class(self) -> &'static str {
        match self {
            Self::N => "cw-resize-handle cw-rh-n",
            Self::S => "cw-resize-handle cw-rh-s",
            Self::W => "cw-resize-handle cw-rh-w",
            Self::E => "cw-resize-handle cw-rh-e",
            Self::Nw => "cw-resize-handle cw-rh-nw",
            Self::Ne => "cw-resize-handle cw-rh-ne",
            Self::Sw => "cw-resize-handle cw-rh-sw",
            Self::Se => "cw-resize-handle cw-rh-se",
        }
    }

    pub const fn cursor(self) -> &'static str {
        match self {
            Self::N | Self::S => "ns-resize",
            Self::E | Self::W => "ew-resize",
            Self::Nw | Self::Se => "nwse-resize",
            Self::Ne | Self::Sw => "nesw-resize",
        }
    }

    pub const fn aria_label(self) -> &'static str {
        match self {
            Self::N => "Resize north",
            Self::S => "Resize south",
            Self::W => "Resize west",
            Self::E => "Resize east",
            Self::Nw => "Resize northwest",
            Self::Ne => "Resize northeast",
            Self::Sw => "Resize southwest",
            Self::Se => "Resize southeast",
        }
    }

    pub(crate) const fn has_east(self) -> bool {
        matches!(self, Self::E | Self::Ne | Self::Se)
    }

    pub(crate) const fn has_west(self) -> bool {
        matches!(self, Self::W | Self::Nw | Self::Sw)
    }

    pub(crate) const fn has_south(self) -> bool {
        matches!(self, Self::S | Self::Se | Self::Sw)
    }

    pub(crate) const fn has_north(self) -> bool {
        matches!(self, Self::N | Self::Ne | Self::Nw)
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct WindowRect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Default for WindowRect {
    fn default() -> Self {
        Self {
            x: 160.0,
            y: 110.0,
            width: 500.0,
            height: 360.0,
        }
    }
}

pub fn compute_resized_rect(
    origin: WindowRect,
    dir: ResizeDirection,
    dx: f64,
    dy: f64,
    min_width: f64,
    min_height: f64,
    max_width: f64,
    max_height: f64,
) -> WindowRect {
    compute_resized_rect_bounded(
        origin, dir, dx, dy, min_width, min_height, max_width, max_height, 12.0, 12.0,
    )
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn compute_resized_rect_bounded(
    origin: WindowRect,
    dir: ResizeDirection,
    dx: f64,
    dy: f64,
    min_width: f64,
    min_height: f64,
    max_width: f64,
    max_height: f64,
    min_x: f64,
    min_y: f64,
) -> WindowRect {
    let mut rect = origin;

    if dir.has_east() {
        rect.width = (origin.width + dx).clamp(min_width, max_width);
    }
    if dir.has_south() {
        rect.height = (origin.height + dy).clamp(min_height, max_height);
    }
    if dir.has_west() {
        let right_edge = origin.x + origin.width;
        let max_left_w = max_width.min((right_edge - min_x).max(min_width));
        rect.width = (origin.width - dx).clamp(min_width, max_left_w);
        rect.x = right_edge - rect.width;
    }
    if dir.has_north() {
        let bottom_edge = origin.y + origin.height;
        let max_top_h = max_height.min((bottom_edge - min_y).max(min_height));
        rect.height = (origin.height - dy).clamp(min_height, max_top_h);
        rect.y = bottom_edge - rect.height;
    }

    rect
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WindowSnapZone {
    LeftHalf,
    RightHalf,
    Maximize,
}

pub fn detect_window_snap_zone(cx: f64, cy: f64, viewport_w: f64) -> Option<WindowSnapZone> {
    if cy <= 16.0 {
        Some(WindowSnapZone::Maximize)
    } else if cx <= 20.0 {
        Some(WindowSnapZone::LeftHalf)
    } else if viewport_w > 120.0 && cx >= viewport_w - 20.0 {
        Some(WindowSnapZone::RightHalf)
    } else {
        None
    }
}

pub fn compute_snapped_rect(zone: WindowSnapZone, viewport_w: f64, viewport_h: f64) -> WindowRect {
    let vw = viewport_w.max(640.0);
    let vh = viewport_h.max(440.0);
    let pad = 16.0;
    match zone {
        WindowSnapZone::LeftHalf => WindowRect {
            x: pad,
            y: pad,
            width: ((vw - pad * 3.0) * 0.5).max(280.0),
            height: (vh - pad * 2.0).max(220.0),
        },
        WindowSnapZone::RightHalf => {
            let hw = ((vw - pad * 3.0) * 0.5).max(280.0);
            WindowRect {
                x: vw - pad - hw,
                y: pad,
                width: hw,
                height: (vh - pad * 2.0).max(220.0),
            }
        }
        WindowSnapZone::Maximize => WindowRect {
            x: pad,
            y: pad,
            width: (vw - pad * 2.0).max(320.0),
            height: (vh - pad * 2.0).max(240.0),
        },
    }
}

#[component]
pub(crate) fn WindowSnapPreview(zone: WindowSnapZone) -> Element {
    let style = match zone {
        WindowSnapZone::LeftHalf => "left:14px;top:14px;bottom:14px;width:calc(50vw - 20px);",
        WindowSnapZone::RightHalf => "right:14px;top:14px;bottom:14px;width:calc(50vw - 20px);",
        WindowSnapZone::Maximize => "inset:14px;",
    };
    rsx! {
        div {
            aria_hidden: "true",
            class: "cw-snap-preview",
            style: "{style}",
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ShelfWindowItem {
    pub id: String,
    pub title: String,
    pub icon: Option<IconName>,
}

impl ShelfWindowItem {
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
fn ShelfPillButton(item: ShelfWindowItem, on_restore: EventHandler<String>) -> Element {
    let rid = item.id.clone();
    rsx! {
        button {
            r#type: "button",
            title: "Restore {item.title}",
            class: "cw-shelf-pill",
            onclick: move |_| on_restore.call(rid.clone()),
            if let Some(ic) = item.icon {
                Icon { name: ic, size: 13, class: "cw-text-accent".to_string() }
            }
            span {
                class: "cw-text-xs cw-text-fg cw-truncate",
                style: "max-width:140px;font-weight:600;",
                "{item.title}"
            }
        }
    }
}

#[component]
pub fn MinimizedWindowShelf(
    items: Vec<ShelfWindowItem>,
    on_restore: EventHandler<String>,
) -> Element {
    if items.is_empty() {
        return rsx! {};
    }

    rsx! {
        div {
            role: "toolbar",
            aria_label: "Minimized windows dock",
            class: "cw-window-shelf cw-flyout cw-anim-slide-up",
            span { class: "cw-label-caps", style: "padding:0 6px;", "Minimized" }
            for item in items {
                ShelfPillButton {
                    key: "{item.id}",
                    item: item.clone(),
                    on_restore,
                }
            }
        }
    }
}
