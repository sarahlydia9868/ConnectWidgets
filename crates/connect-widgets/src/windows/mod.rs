pub mod drawer;
pub mod floating_window;
pub mod pip_player;
pub mod resizable_window;
pub mod window_shelf;

pub use drawer::{DrawerShell, DrawerTab};
pub use floating_window::{compute_floating_dodge_x, FloatingPosition, FloatingWindow};
pub use pip_player::{nearest_pip_corner, PipCorner, PipMiniPlayer};
pub use resizable_window::ResizableWindow;
pub use window_shelf::{
    compute_resized_rect, compute_snapped_rect, detect_window_snap_zone, MinimizedWindowShelf,
    ResizeDirection, ShelfWindowItem, WindowRect, WindowSnapZone,
};
