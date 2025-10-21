use crate::display::service::DisplayService;
use crate::window_manager::{enumerate_windows, move_window, WindowInfo};
use core_graphics::display::CGDisplay;
use std::error::Error;
use std::fmt;

#[derive(Debug, Clone)]
pub struct AppIdentifier {
    pub bundle_id: String,
    pub app_name: Option<String>,
}

impl AppIdentifier {
    pub fn new(bundle_id: impl Into<String>) -> Self {
        Self {
            bundle_id: bundle_id.into(),
            app_name: None,
        }
    }

    pub fn with_name(bundle_id: impl Into<String>, app_name: impl Into<String>) -> Self {
        Self {
            bundle_id: bundle_id.into(),
            app_name: Some(app_name.into()),
        }
    }

    pub fn matches(&self, window: &WindowInfo) -> bool {
        if let Some(ref window_bundle_id) = window.bundle_id {
            if window_bundle_id == &self.bundle_id {
                return true;
            }
        }

        if let Some(ref expected_name) = self.app_name {
            if window.title.contains(expected_name) {
                return true;
            }
        }

        false
    }
}

#[derive(Debug)]
pub enum AutoMoveError {
    WindowEnumerationFailed(String),
    NoMatchingWindows,
    DisplayNotFound,
    DisplayPropertiesError(String),
    WindowMoveError(String),
    ServiceError(String),
}

impl fmt::Display for AutoMoveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AutoMoveError::WindowEnumerationFailed(e) => write!(f, "Failed to enumerate windows: {}", e),
            AutoMoveError::NoMatchingWindows => write!(f, "No windows found matching the app identifier"),
            AutoMoveError::DisplayNotFound => write!(f, "Target display not found"),
            AutoMoveError::DisplayPropertiesError(e) => write!(f, "Failed to read display properties: {}", e),
            AutoMoveError::WindowMoveError(e) => write!(f, "Failed to move window: {}", e),
            AutoMoveError::ServiceError(e) => write!(f, "Display service error: {}", e),
        }
    }
}

impl Error for AutoMoveError {}

pub struct AutoMoveResult {
    pub windows_moved: usize,
    pub windows_failed: usize,
}

pub fn auto_move_app_to_display(
    app_id: &AppIdentifier,
    target_display_id: u32,
) -> Result<AutoMoveResult, AutoMoveError> {
    let windows = enumerate_windows()
        .map_err(|e| AutoMoveError::WindowEnumerationFailed(e))?;

    let matching_windows: Vec<&WindowInfo> = windows
        .iter()
        .filter(|w| app_id.matches(w))
        .collect();

    if matching_windows.is_empty() {
        return Err(AutoMoveError::NoMatchingWindows);
    }

    let display = CGDisplay::new(target_display_id);
    let bounds = display.bounds();

    let target_x = bounds.origin.x;
    let target_y = bounds.origin.y;

    let mut windows_moved = 0;
    let mut windows_failed = 0;

    for window in matching_windows {
        match move_window(window.pid, target_x, target_y) {
            Ok(()) => {
                windows_moved += 1;
            }
            Err(_e) => {
                windows_failed += 1;
            }
        }
    }

    Ok(AutoMoveResult {
        windows_moved,
        windows_failed,
    })
}

pub fn auto_move_app_to_glasses(
    app_id: &AppIdentifier,
    display_service: &DisplayService,
) -> Result<AutoMoveResult, AutoMoveError> {
    let glasses_display_id = display_service
        .get_glasses_display()
        .ok_or(AutoMoveError::DisplayNotFound)?;

    auto_move_app_to_display(app_id, glasses_display_id)
}

pub fn auto_move_apps_to_display(
    app_ids: &[AppIdentifier],
    target_display_id: u32,
) -> Vec<(String, Result<AutoMoveResult, AutoMoveError>)> {
    let mut results = Vec::new();

    for app_id in app_ids {
        let app_name = app_id.bundle_id.clone();
        let result = auto_move_app_to_display(app_id, target_display_id);
        results.push((app_name, result));
    }

    results
}

pub fn auto_move_apps_to_glasses(
    app_ids: &[AppIdentifier],
    display_service: &DisplayService,
) -> Result<Vec<(String, Result<AutoMoveResult, AutoMoveError>)>, AutoMoveError> {
    let glasses_display_id = display_service
        .get_glasses_display()
        .ok_or(AutoMoveError::DisplayNotFound)?;

    Ok(auto_move_apps_to_display(app_ids, glasses_display_id))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_app_identifier_creation() {
        let app_id = AppIdentifier::new("com.example.app");
        assert_eq!(app_id.bundle_id, "com.example.app");
        assert!(app_id.app_name.is_none());
    }

    #[test]
    fn test_app_identifier_with_name() {
        let app_id = AppIdentifier::with_name("com.example.app", "Example App");
        assert_eq!(app_id.bundle_id, "com.example.app");
        assert_eq!(app_id.app_name, Some("Example App".to_string()));
    }

    #[test]
    fn test_app_identifier_matches_bundle_id() {
        let app_id = AppIdentifier::new("com.example.app");
        let window = WindowInfo {
            id: 1,
            pid: 1234,
            title: "Test Window".to_string(),
            bundle_id: Some("com.example.app".to_string()),
            bounds: core_graphics::display::CGRect::new(
                &core_graphics::geometry::CGPoint::new(0.0, 0.0),
                &core_graphics::geometry::CGSize::new(100.0, 100.0),
            ),
        };

        assert!(app_id.matches(&window));
    }

    #[test]
    fn test_app_identifier_matches_name() {
        let app_id = AppIdentifier::with_name("com.example.app", "Example");
        let window = WindowInfo {
            id: 1,
            pid: 1234,
            title: "Example App Window".to_string(),
            bundle_id: Some("com.different.app".to_string()),
            bounds: core_graphics::display::CGRect::new(
                &core_graphics::geometry::CGPoint::new(0.0, 0.0),
                &core_graphics::geometry::CGSize::new(100.0, 100.0),
            ),
        };

        assert!(app_id.matches(&window));
    }

    #[test]
    fn test_app_identifier_no_match() {
        let app_id = AppIdentifier::new("com.example.app");
        let window = WindowInfo {
            id: 1,
            pid: 1234,
            title: "Different Window".to_string(),
            bundle_id: Some("com.different.app".to_string()),
            bounds: core_graphics::display::CGRect::new(
                &core_graphics::geometry::CGPoint::new(0.0, 0.0),
                &core_graphics::geometry::CGSize::new(100.0, 100.0),
            ),
        };

        assert!(!app_id.matches(&window));
    }
}
