#[cfg(feature = "code")]
pub mod code;
#[cfg(feature = "data")]
pub mod data;
pub mod datetime;
pub mod feedback;
pub mod icons;
pub mod inputs;
pub mod layout;
pub mod navigation;
pub mod overlays;
#[cfg(feature = "studio")]
pub mod studio;
pub mod theme;
pub mod windows;

pub const CONNECT_WIDGETS_VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(feature = "code")]
pub use code::*;
#[cfg(feature = "data")]
pub use data::*;
pub use datetime::*;
pub use feedback::*;
pub use icons::{Icon, IconName};
pub use inputs::*;
pub use layout::*;
pub use navigation::*;
pub use overlays::*;
#[cfg(feature = "studio")]
pub use studio::*;
pub use theme::*;
pub use windows::*;
