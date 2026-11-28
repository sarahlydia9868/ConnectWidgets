use dioxus::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum IconName {
    Home,
    AppWindow,
    MousePointer,
    Type,
    Calendar,
    Clock,
    Compass,
    Layers,
    FolderTree,
    Folder,
    FileCode,
    MessageSquare,
    Bell,
    Palette,
    Sun,
    Moon,
    Search,
    Check,
    X,
    Plus,
    Minus,
    ChevronDown,
    ChevronUp,
    ChevronLeft,
    ChevronRight,
    PanelLeft,
    Send,
    Trash,
    Download,
    Rocket,
    Bookmark,
    Star,
    RotateCcw,
    Eye,
    EyeOff,
    Lock,
    Unlock,
    Diamond,
    Mail,
    Code,
    Copy,
    Sparkles,
    Shield,
    Sliders,
    Lightbulb,
    Edit,
    Upload,
    Inbox,
    Terminal,
    Maximize,
    Minimize,
    ExternalLink,
    MoreHorizontal,
    Info,
    HelpCircle,
    AlertTriangle,
    CheckCircle,
    Play,
    Pause,
    SkipBack,
    SkipForward,
    Scissors,
    Film,
    Volume,
    GripVertical,
}

#[component]
pub fn Icon(
    name: IconName,
    #[props(default = 16)] size: u32,
    #[props(default)] class: String,
) -> Element {
    let s = format!("{size}");
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            width: "{s}",
            height: "{s}",
            view_box: "0 0 24 24",
            fill: if (matches!(name, IconName::Star) && class.contains("cw-star-filled"))
                || matches!(name, IconName::Play)
            {
                "currentColor"
            } else {
                "none"
            },
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            class: "cw-shrink-0 {class}",
            match name {
                IconName::Home => rsx! {
                    path { d: "M3 10.5 12 3l9 7.5" }
                    path { d: "M5 9.5V20a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1V9.5" }
                },
                IconName::AppWindow => rsx! {
                    rect { x: "2", y: "4", width: "20", height: "16", rx: "3" }
                    path { d: "M2 9h20" }
                    path { d: "M6 6.5h.01" }
                    path { d: "M10 6.5h.01" }
                },
                IconName::MousePointer => rsx! {
                    path { d: "m4 4 7.07 17 2.51-7.39L21 11.07z" }
                },
                IconName::Type => rsx! {
                    polyline { points: "4 7 4 4 20 4 20 7" }
                    line { x1: "9", y1: "20", x2: "15", y2: "20" }
                    line { x1: "12", y1: "4", x2: "12", y2: "20" }
                },
                IconName::Calendar => rsx! {
                    rect { x: "3", y: "4", width: "18", height: "18", rx: "2.5" }
                    line { x1: "16", y1: "2", x2: "16", y2: "6" }
                    line { x1: "8", y1: "2", x2: "8", y2: "6" }
                    line { x1: "3", y1: "10", x2: "21", y2: "10" }
                },
                IconName::Clock => rsx! {
                    circle { cx: "12", cy: "12", r: "9" }
                    polyline { points: "12 7 12 12 15.5 14" }
                },
                IconName::Compass => rsx! {
                    circle { cx: "12", cy: "12", r: "9" }
                    polygon { points: "16.24 7.76 14.12 14.12 7.76 16.24 9.88 9.88 16.24 7.76" }
                },
                IconName::Layers => rsx! {
                    polygon { points: "12 2 2 7 12 12 22 7 12 2" }
                    polyline { points: "2 17 12 22 22 17" }
                    polyline { points: "2 12 12 17 22 12" }
                },
                IconName::FolderTree | IconName::Folder => rsx! {
                    path { d: "M3 6.5A2.5 2.5 0 0 1 5.5 4h3.2l2 2.2H18.5A2.5 2.5 0 0 1 21 8.7v8.8a2.5 2.5 0 0 1-2.5 2.5h-13A2.5 2.5 0 0 1 3 17.5z" }
                },
                IconName::FileCode => rsx! {
                    path { d: "M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z" }
                    polyline { points: "14 2 14 8 20 8" }
                    path { d: "m10 13-2 2 2 2" }
                    path { d: "m14 17 2-2-2-2" }
                },
                IconName::MessageSquare => rsx! {
                    path { d: "M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2z" }
                },
                IconName::Bell => rsx! {
                    path { d: "M6 8a6 6 0 0 1 12 0c0 7 3 9 3 9H3s3-2 3-9" }
                    path { d: "M10.3 21a1.94 1.94 0 0 0 3.4 0" }
                },
                IconName::Palette => rsx! {
                    circle { cx: "13.5", cy: "6.5", r: ".8" }
                    circle { cx: "17.5", cy: "10.5", r: ".8" }
                    circle { cx: "8.5", cy: "7.5", r: ".8" }
                    circle { cx: "6.5", cy: "12.5", r: ".8" }
                    path { d: "M12 2a10 10 0 1 0 0 20 2.5 2.5 0 0 0 2.5-2.5c0-.6-.2-1.1-.6-1.5-.4-.4-.6-.9-.6-1.5a2.5 2.5 0 0 1 2.5-2.5H17a5 5 0 0 0 5-5c0-3.9-4.5-7-10-7z" }
                },
                IconName::Sun => rsx! {
                    circle { cx: "12", cy: "12", r: "4" }
                    path { d: "M12 2v2M12 20v2m-7.07-14.93 1.41 1.41m11.32 11.32 1.41 1.41M2 12h2m16 0h2M6.34 17.66l-1.41 1.41M19.07 4.93l-1.41 1.41" }
                },
                IconName::Moon => rsx! {
                    path { d: "M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z" }
                },
                IconName::Search => rsx! {
                    circle { cx: "11", cy: "11", r: "7" }
                    path { d: "m20 20-3.5-3.5" }
                },
                IconName::Check => rsx! { polyline { points: "20 6 9 17 4 12" } },
                IconName::X => rsx! {
                    path { d: "M18 6 6 18" }
                    path { d: "m6 6 12 12" }
                },
                IconName::Plus => rsx! {
                    path { d: "M12 5v14" }
                    path { d: "M5 12h14" }
                },
                IconName::Minus => rsx! { path { d: "M5 12h14" } },
                IconName::ChevronDown => rsx! { path { d: "m6 9 6 6 6-6" } },
                IconName::ChevronUp => rsx! { path { d: "m18 15-6-6-6 6" } },
                IconName::ChevronLeft => rsx! { path { d: "m15 18-6-6 6-6" } },
                IconName::ChevronRight => rsx! { path { d: "m9 18 6-6-6-6" } },
                IconName::PanelLeft => rsx! {
                    rect { x: "3", y: "3", width: "18", height: "18", rx: "2.5" }
                    path { d: "M9 3v18" }
                },
                IconName::Send => rsx! {
                    path { d: "m22 2-7 20-4-9-9-4Z" }
                    path { d: "M22 2 11 13" }
                },
                IconName::Trash => rsx! {
                    path { d: "M3 6h18" }
                    path { d: "M8 6V4a1 1 0 0 1 1-1h6a1 1 0 0 1 1 1v2" }
                    path { d: "M19 6v13a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6" }
                },
                IconName::Download => rsx! {
                    path { d: "M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4" }
                    polyline { points: "7 10 12 15 17 10" }
                    line { x1: "12", y1: "15", x2: "12", y2: "3" }
                },
                IconName::Rocket => rsx! {
                    path { d: "M4.5 16.5c-1.5 1.26-2 5-2 5s3.74-.5 5-2c.71-.84.7-2.13-.09-2.91a2.18 2.18 0 0 0-2.91-.09z" }
                    path { d: "m12 15-3-3a22 22 0 0 1 2-3.95A12.88 12.88 0 0 1 22 2c0 2.72-.78 7.5-6 11a22.35 22.35 0 0 1-4 2z" }
                },
                IconName::Bookmark => rsx! {
                    path { d: "m19 21-7-4-7 4V5a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2v16z" }
                },
                IconName::Star => rsx! {
                    polygon { points: "12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2" }
                },
                IconName::RotateCcw => rsx! {
                    path { d: "M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8" }
                    path { d: "M3 3v5h5" }
                },
                IconName::Eye => rsx! {
                    path { d: "M2 12s3.5-7 10-7 10 7 10 7-3.5 7-10 7-10-7-10-7Z" }
                    circle { cx: "12", cy: "12", r: "3" }
                },
                IconName::EyeOff => rsx! {
                    path { d: "M9.88 9.88a3 3 0 1 0 4.24 4.24" }
                    path { d: "M10.73 5.08A10.43 10.43 0 0 1 12 5c6.5 0 10 7 10 7a13.16 13.16 0 0 1-1.67 2.68" }
                    path { d: "M6.61 6.61A13.52 13.52 0 0 0 2 12s3.5 7 10 7a9.74 9.74 0 0 0 5.39-1.61" }
                    line { x1: "2", y1: "2", x2: "22", y2: "22" }
                },
                IconName::Lock => rsx! {
                    rect { x: "3", y: "11", width: "18", height: "11", rx: "2" }
                    path { d: "M7 11V7a5 5 0 0 1 10 0v4" }
                },
                IconName::Unlock => rsx! {
                    rect { x: "3", y: "11", width: "18", height: "11", rx: "2" }
                    path { d: "M7 11V7a5 5 0 0 1 9.9-1" }
                },
                IconName::Diamond => rsx! {
                    polygon { points: "12 3 21 12 12 21 3 12 12 3" }
                },
                IconName::Mail => rsx! {
                    rect { x: "2", y: "4", width: "20", height: "16", rx: "2" }
                    path { d: "m22 7-8.97 5.7a1.94 1.94 0 0 1-2.06 0L2 7" }
                },
                IconName::Code => rsx! {
                    polyline { points: "16 18 22 12 16 6" }
                    polyline { points: "8 6 2 12 8 18" }
                },
                IconName::Copy => rsx! {
                    rect { x: "9", y: "9", width: "13", height: "13", rx: "2" }
                    path { d: "M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1" }
                },
                IconName::Sparkles => rsx! {
                    path { d: "m12 3-1.9 5.8a2 2 0 0 1-1.3 1.3L3 12l5.8 1.9a2 2 0 0 1 1.3 1.3L12 21l1.9-5.8a2 2 0 0 1 1.3-1.3L21 12l-5.8-1.9a2 2 0 0 1-1.3-1.3Z" }
                },
                IconName::Shield => rsx! {
                    path { d: "M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z" }
                },
                IconName::Sliders => rsx! {
                    line { x1: "4", y1: "21", x2: "4", y2: "14" }
                    line { x1: "4", y1: "10", x2: "4", y2: "3" }
                    line { x1: "12", y1: "21", x2: "12", y2: "12" }
                    line { x1: "12", y1: "8", x2: "12", y2: "3" }
                    line { x1: "20", y1: "21", x2: "20", y2: "16" }
                    line { x1: "20", y1: "12", x2: "20", y2: "3" }
                    line { x1: "2", y1: "14", x2: "6", y2: "14" }
                    line { x1: "10", y1: "8", x2: "14", y2: "8" }
                    line { x1: "18", y1: "16", x2: "22", y2: "16" }
                },
                IconName::Lightbulb => rsx! {
                    path { d: "M15 14c.2-1 .7-1.7 1.5-2.5 1-.9 1.5-2.2 1.5-3.5A6 6 0 0 0 6 8c0 1 .2 2.2 1.5 3.5.7.7 1.3 1.5 1.5 2.5" }
                    path { d: "M9 18h6" }
                    path { d: "M10 22h4" }
                },
                IconName::Edit => rsx! {
                    path { d: "M12 20h9" }
                    path { d: "M16.5 3.5a2.12 2.12 0 0 1 3 3L7 19l-4 1 1-4Z" }
                },
                IconName::Upload => rsx! {
                    path { d: "M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4" }
                    polyline { points: "17 8 12 3 7 8" }
                    line { x1: "12", y1: "3", x2: "12", y2: "15" }
                },
                IconName::Inbox => rsx! {
                    polyline { points: "22 12 16 12 14 15 10 15 8 12 2 12" }
                    path { d: "M5.45 5.11 2 12v6a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-6l-3.45-6.89A2 2 0 0 0 16.76 4H7.24a2 2 0 0 0-1.79 1.11z" }
                },
                IconName::Terminal => rsx! {
                    polyline { points: "4 17 10 11 4 5" }
                    line { x1: "12", y1: "19", x2: "20", y2: "19" }
                },
                IconName::Maximize => rsx! {
                    polyline { points: "15 3 21 3 21 9" }
                    polyline { points: "9 21 3 21 3 15" }
                    line { x1: "21", y1: "3", x2: "14", y2: "10" }
                    line { x1: "3", y1: "21", x2: "10", y2: "14" }
                },
                IconName::Minimize => rsx! {
                    polyline { points: "4 14 10 14 10 20" }
                    polyline { points: "20 10 14 10 14 4" }
                    line { x1: "14", y1: "10", x2: "21", y2: "3" }
                    line { x1: "3", y1: "21", x2: "10", y2: "14" }
                },
                IconName::ExternalLink => rsx! {
                    path { d: "M15 3h6v6" }
                    path { d: "M10 14 21 3" }
                    path { d: "M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6" }
                },
                IconName::MoreHorizontal => rsx! {
                    circle { cx: "12", cy: "12", r: "1" }
                    circle { cx: "19", cy: "12", r: "1" }
                    circle { cx: "5", cy: "12", r: "1" }
                },
                IconName::Info => rsx! {
                    circle { cx: "12", cy: "12", r: "10" }
                    path { d: "M12 16v-4" }
                    path { d: "M12 8h.01" }
                },
                IconName::HelpCircle => rsx! {
                    circle { cx: "12", cy: "12", r: "10" }
                    path { d: "M9.1 9a3 3 0 0 1 5.8 1c0 2-3 3-3 3" }
                    path { d: "M12 17h.01" }
                },
                IconName::AlertTriangle => rsx! {
                    path { d: "m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3Z" }
                    path { d: "M12 9v4" }
                    path { d: "M12 17h.01" }
                },
                IconName::CheckCircle => rsx! {
                    path { d: "M22 11.08V12a10 10 0 1 1-5.93-9.14" }
                    polyline { points: "22 4 12 14.01 9 11.01" }
                },
                IconName::Play => rsx! {
                    polygon { points: "6 4 20 12 6 20 6 4" }
                },
                IconName::Pause => rsx! {
                    rect { x: "6", y: "4", width: "4", height: "16", rx: "1" }
                    rect { x: "14", y: "4", width: "4", height: "16", rx: "1" }
                },
                IconName::SkipBack => rsx! {
                    polygon { points: "19 20 9 12 19 4 19 20" }
                    line { x1: "5", y1: "19", x2: "5", y2: "5" }
                },
                IconName::SkipForward => rsx! {
                    polygon { points: "5 4 15 12 5 20 5 4" }
                    line { x1: "19", y1: "5", x2: "19", y2: "19" }
                },
                IconName::Scissors => rsx! {
                    circle { cx: "6", cy: "6", r: "3" }
                    circle { cx: "6", cy: "18", r: "3" }
                    line { x1: "20", y1: "4", x2: "8.12", y2: "15.88" }
                    line { x1: "14.47", y1: "14.48", x2: "20", y2: "20" }
                    line { x1: "8.12", y1: "8.12", x2: "12", y2: "12" }
                },
                IconName::Film => rsx! {
                    rect { x: "2", y: "3", width: "20", height: "18", rx: "2.5" }
                    line { x1: "7", y1: "3", x2: "7", y2: "21" }
                    line { x1: "17", y1: "3", x2: "17", y2: "21" }
                    line { x1: "2", y1: "12", x2: "22", y2: "12" }
                },
                IconName::Volume => rsx! {
                    polygon { points: "11 5 6 9 2 9 2 15 6 15 11 19 11 5" }
                    path { d: "M15.54 8.46a5 5 0 0 1 0 7.07" }
                    path { d: "M19.07 4.93a10 10 0 0 1 0 14.14" }
                },
                IconName::GripVertical => rsx! {
                    circle { cx: "9", cy: "5", r: "1" }
                    circle { cx: "9", cy: "12", r: "1" }
                    circle { cx: "9", cy: "19", r: "1" }
                    circle { cx: "15", cy: "5", r: "1" }
                    circle { cx: "15", cy: "12", r: "1" }
                    circle { cx: "15", cy: "19", r: "1" }
                },
            }
        }
    }
}
