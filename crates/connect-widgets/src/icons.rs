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
    AlertCircle,
    CheckCircle,
    Play,
    Pause,
    SkipBack,
    SkipForward,
    Scissors,
    Film,
    Volume,
    GripVertical,
    FileOpen,
    Save,
    SelectBox,
    Hand,
    ResizeBox,
    Eraser,
    Screenshot,
    ClearAll,
    Settings,
    Mountain,
    Cloud,
    KidStar,
    History,
    Widgets,
    Handyman,
}

fn material_symbol_path(name: IconName) -> Option<&'static str> {
    Some(match name {
        IconName::FileOpen => "M240-80q-33 0-56.5-23.5T160-160v-640q0-33 23.5-56.5T240-880h320l240 240v240h-80v-200H520v-200H240v640h360v80H240Zm638 15L760-183v89h-80v-226h226v80h-90l118 118-56 57Zm-638-95v-640 640Z",
        IconName::Save => "M840-680v480q0 33-23.5 56.5T760-120H200q-33 0-56.5-23.5T120-200v-560q0-33 23.5-56.5T200-840h480l160 160Zm-80 34L646-760H200v560h560v-446ZM565-275q35-35 35-85t-35-85q-35-35-85-35t-85 35q-35 35-35 85t35 85q35 35 85 35t85-35ZM240-560h360v-160H240v160Zm-40-86v446-560 114Z",
        IconName::SelectBox => "M40-480v-80h80v80H40Zm800 0v-80h80v80h-80ZM40-640v-80h80v80H40Zm800 0v-80h80v80h-80ZM40-800v-80h80v80H40Zm160 320v-80h80v80h-80Zm480 0v-80h80v80h-80Zm160-320v-80h80v80h-80Zm-640 0v-80h80v80h-80Zm160 0v-80h80v80h-80Zm160 0v-80h80v80h-80Zm160 0v-80h80v80h-80ZM473-40q-24 0-46-9t-39-26L184-280l33-34q14-14 34-19t40 0l69 20v-327q0-17 11.5-28.5T400-680q17 0 28.5 11.5T440-640v433l-98-28 103 103q6 6 13 9t15 3h167q33 0 56.5-23.5T720-200v-160q0-17 11.5-28.5T760-400q17 0 28.5 11.5T800-360v160q0 66-47 113T640-40H473Zm7-280v-160q0-17 11.5-28.5T520-520q17 0 28.5 11.5T560-480v160h-80Zm120 0v-120q0-17 11.5-28.5T640-480q17 0 28.5 11.5T680-440v120h-80Zm40 200H445h195Z",
        IconName::Eraser => "M690-240h190v80H610l80-80Zm-500 80-85-85q-23-23-23.5-57t22.5-58l440-456q23-24 56.5-24t56.5 23l199 199q23 23 23 57t-23 57L520-160H190Zm296-80 314-322-198-198-442 456 64 64h262Zm-6-240Z",
        IconName::Hand => "M402-40q-30 0-56-13.5T303-92L48-465l24-23q19-19 45-22t47 12l116 81v-383q0-17 11.5-28.5T320-840q17 0 28.5 11.5T360-800v537L212-367l157 229q5 8 14 13t19 5h278q33 0 56.5-23.5T760-200v-560q0-17 11.5-28.5T800-800q17 0 28.5 11.5T840-760v560q0 66-47 113T680-40H402Zm38-440v-400q0-17 11.5-28.5T480-920q17 0 28.5 11.5T520-880v400h-80Zm160 0v-360q0-17 11.5-28.5T640-880q17 0 28.5 11.5T680-840v360h-80ZM486-300Z",
        IconName::ResizeBox => "M760-600v-160H600v-80h240v240h-80ZM120-120v-240h80v160h160v80H120Zm0-320v-80h80v80h-80Zm0-160v-80h80v80h-80Zm0-160v-80h80v80h-80Zm160 0v-80h80v80h-80Zm160 640v-80h80v80h-80Zm0-640v-80h80v80h-80Zm160 640v-80h80v80h-80Zm160 0v-80h80v80h-80Zm0-160v-80h80v80h-80Zm0-160v-80h80v80h-80Z",
        IconName::Screenshot => "M640-360h-80v120H440v80h200v-200ZM280-40q-33 0-56.5-23.5T200-120v-720q0-33 23.5-56.5T280-920h400q33 0 56.5 23.5T760-840v124q18 7 29 22t11 34v80q0 19-11 34t-29 22v404q0 33-23.5 56.5T680-40H280Zm0-80h400v-720H280v720Zm0 0v-720 720Zm40-480h80v-120h120v-80H320v200Z",
        IconName::ClearAll => "M120-280v-80h560v80H120Zm80-160v-80h560v80H200Zm80-160v-80h560v80H280Z",
        IconName::Settings => "m370-80-16-128q-13-5-24.5-12T307-235l-119 50L78-375l103-78q-1-7-1-13.5v-27q0-6.5 1-13.5L78-585l110-190 119 50q11-8 23-15t24-12l16-128h220l16 128q13 5 24.5 12t22.5 15l119-50 110 190-103 78q1 7 1 13.5v27q0 6.5-2 13.5l103 78-110 190-118-50q-11 8-23 15t-24 12L590-80H370Zm70-80h79l14-106q31-8 57.5-23.5T639-327l99 41 39-68-86-65q5-14 7-29.5t2-31.5q0-16-2-31.5t-7-29.5l86-65-39-68-99 42q-22-23-48.5-38.5T533-694l-13-106h-79l-14 106q-31 8-57.5 23.5T321-633l-99-41-39 68 86 64q-5 15-7 30t-2 32q0 16 2 31t7 30l-86 65 39 68 99-42q22 23 48.5 38.5T427-266l13 106Zm42-180q58 0 99-41t41-99q0-58-41-99t-99-41q-59 0-99.5 41T342-480q0 58 40.5 99t99.5 41Zm-2-140Z",
        IconName::HelpCircle => "M513.5-254.5Q528-269 528-290t-14.5-35.5Q499-340 478-340t-35.5 14.5Q428-311 428-290t14.5 35.5Q457-240 478-240t35.5-14.5ZM442-394h74q0-33 7.5-52t42.5-52q26-26 41-49.5t15-56.5q0-56-41-86t-97-30q-57 0-92.5 30T342-618l66 26q5-18 22.5-39t53.5-21q32 0 48 17.5t16 38.5q0 20-12 37.5T506-526q-44 39-54 59t-10 73Zm38 314q-83 0-156-31.5T197-197q-54-54-85.5-127T80-480q0-83 31.5-156T197-763q54-54 127-85.5T480-880q83 0 156 31.5T763-763q54 54 85.5 127T880-480q0 83-31.5 156T763-197q-54 54-127 85.5T480-80Zm0-80q134 0 227-93t93-227q0-134-93-227t-227-93q-134 0-227 93t-93 227q0 134 93 227t227 93Zm0-320Z",
        IconName::Mountain => "m40-240 240-320 180 240h300L560-586 460-454l-50-66 150-200 360 480H40Zm521-80Zm-361 0h160l-80-107-80 107Zm0 0h160-160Z",
        IconName::Cloud => "M260-160q-92 0-156-64T40-380q0-78 48.5-137.5T210-594q25-90 99-148t171-58q119 0 199.5 82.5T760-520q75 8 117.5 62T920-341q0 75-52.5 128T740-160H260Zm0-80h480q42 0 71-29t29-71q0-42-29-71t-71-29h-60v-80q0-83-58.5-141.5T480-720q-63 0-112 34.5T296-597q78 13 131 73.5T480-380h-80q0-58-41-99t-99-41q-58 0-99 41t-41 99q0 58 41 99t99 41Z",
        IconName::KidStar => "m305-704 112-145q12-16 28.5-23.5T480-880q18 0 34.5 7.5T543-849l112 145 170 57q26 8 41 29.5t15 47.5q0 12-3.5 24T866-523L756-367l4 164q1 35-23 59t-56 24q-2 0-22-3l-179-50-179 50q-5 2-11 2.5t-11 .5q-32 0-56-24t-23-59l4-165L95-523q-8-11-11.5-23T80-570q0-25 14.5-46.5T135-647l170-57Zm49 69-194 64 124 179-4 191 200-55 200 56-4-192 124-177-194-66-126-165-126 165Zm126 135Z",
        IconName::Layers => "M480-118 120-398l66-50 294 228 294-228 66 50-360 280Zm0-202L120-600l360-280 360 280-360 280Zm0-280Zm0 178 230-178-230-178-230 178 230 178Z",
        IconName::History => "M480-120q-138 0-240.5-91.5T122-440h82q14 104 92.5 172T480-200q117 0 198.5-81.5T760-480q0-117-81.5-198.5T480-760q-69 0-129 32t-101 88h110v80H120v-240h80v94q51-64 124.5-99T480-840q75 0 140.5 28.5t114 77q48.5 48.5 77 114T840-480q0 75-28.5 140.5t-77 114q-48.5 48.5-114 77T480-120Zm112-192L440-464v-216h80v184l128 128-56 56Z",
        IconName::Widgets => "M666-440 440-666l226-226 226 226-226 226Zm-546-80v-320h320v320H120Zm400 400v-320h320v320H520Zm-400 0v-320h320v320H120Zm80-480h160v-160H200v160Zm467 48 113-113-113-113-113 113 113 113Zm-67 352h160v-160H600v160Zm-400 0h160v-160H200v160Zm160-400Zm194-65ZM360-360Zm240 0Z",
        IconName::Palette => "M480-80q-82 0-155-31.5t-127.5-86Q143-252 111.5-325T80-480q0-83 32.5-156t88-127Q256-817 330-848.5T488-880q80 0 151 27.5t124.5 76q53.5 48.5 85 115T880-518q0 115-70 176.5T640-280h-74q-9 0-12.5 5t-3.5 11q0 12 15 34.5t15 51.5q0 50-27.5 74T480-80Zm0-400Zm-177 23q17-17 17-43t-17-43q-17-17-43-17t-43 17q-17 17-17 43t17 43q17 17 43 17t43-17Zm120-160q17-17 17-43t-17-43q-17-17-43-17t-43 17q-17 17-17 43t17 43q17 17 43 17t43-17Zm200 0q17-17 17-43t-17-43q-17-17-43-17t-43 17q-17 17-17 43t17 43q17 17 43 17t43-17Zm120 160q17-17 17-43t-17-43q-17-17-43-17t-43 17q-17 17-17 43t17 43q17 17 43 17t43-17ZM480-160q9 0 14.5-5t5.5-13q0-14-15-33t-15-57q0-42 29-67t71-25h70q66 0 113-38.5T800-518q0-121-92.5-201.5T488-800q-136 0-232 93t-96 227q0 133 93.5 226.5T480-160Z",
        IconName::AlertCircle => "M508.5-291.5Q520-303 520-320t-11.5-28.5Q497-360 480-360t-28.5 11.5Q440-337 440-320t11.5 28.5Q463-280 480-280t28.5-11.5ZM440-440h80v-240h-80v240Zm40 360q-83 0-156-31.5T197-197q-54-54-85.5-127T80-480q0-83 31.5-156T197-763q54-54 127-85.5T480-880q83 0 156 31.5T763-763q54 54 85.5 127T880-480q0 83-31.5 156T763-197q-54 54-127 85.5T480-80Zm0-80q134 0 227-93t93-227q0-134-93-227t-227-93q-134 0-227 93t-93 227q0 134 93 227t227 93Zm0-320Z",
        IconName::Handyman => "M739-83.5q-7-2.5-13-8.5L522-296q-6-6-8.5-13t-2.5-15q0-8 2.5-15t8.5-13l85-85q6-6 13-8.5t15-2.5q8 0 15 2.5t13 8.5l204 204q6 6 8.5 13t2.5 15q0 8-2.5 15t-8.5 13l-85 85q-6 6-13 8.5T754-81q-8 0-15-2.5Zm15-92.5 29-29-147-147-29 29 147 147ZM189.5-83q-7.5-3-13.5-9l-84-84q-6-6-9-13.5T80-205q0-8 3-15t9-13l212-212h85l34-34-165-165h-57L80-765l113-113 121 121v57l165 165 116-116-43-43 56-56H495l-28-28 142-142 28 28v113l56-56 142 142q17 17 26 38.5t9 45.5q0 24-9 46t-26 39l-85-85-56 56-42-42-207 207v84L233-92q-6 6-13 9t-15 3q-8 0-15.5-3Zm15.5-93 170-170v-29h-29L176-205l29 29Zm0 0-29-29 15 14 14 15Zm549 0 29-29-29 29Z",
        _ => return None,
    })
}

#[component]
pub fn Icon(
    name: IconName,
    #[props(default = 16)] size: u32,
    #[props(default)] class: String,
) -> Element {
    let s = format!("{size}");
    if let Some(d) = material_symbol_path(name) {
        return rsx! {
            svg {
                xmlns: "http://www.w3.org/2000/svg",
                width: "{s}",
                height: "{s}",
                view_box: "0 -960 960 960",
                fill: "currentColor",
                stroke: "none",
                class: "cw-shrink-0 {class}",
                path { d: "{d}" }
            }
        };
    }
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
                IconName::FileOpen
                | IconName::Save
                | IconName::SelectBox
                | IconName::Hand
                | IconName::ResizeBox
                | IconName::Eraser
                | IconName::Screenshot
                | IconName::ClearAll
                | IconName::Settings
                | IconName::HelpCircle
                | IconName::Mountain
                | IconName::Cloud
                | IconName::KidStar
                | IconName::Layers
                | IconName::History
                | IconName::Widgets
                | IconName::Palette
                | IconName::AlertCircle
                | IconName::Handyman => rsx! {},
            }
        }
    }
}
