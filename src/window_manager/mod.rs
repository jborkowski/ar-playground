// Window management module for automated window placement and workspace presets
pub mod window_info;
pub mod window_control;
pub mod auto_move;

pub use window_info::{WindowInfo, enumerate_windows};
pub use window_control::{move_window, resize_window, check_accessibility_permissions};
pub use auto_move::{AppIdentifier, AutoMoveError, AutoMoveResult, auto_move_app_to_display, auto_move_app_to_glasses, auto_move_apps_to_display, auto_move_apps_to_glasses};
