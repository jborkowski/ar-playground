// Display configuration module for programmatic control of display settings
//
// This module provides functionality to enumerate available display modes,
// set display configurations, and control display properties like brightness.

use core_graphics::display::{CGDisplay, CGDisplayMode};
use std::error::Error;
use std::fmt;
use std::ptr;

/// Represents a single display mode with all its properties
#[derive(Debug, Clone, PartialEq)]
pub struct DisplayMode {
    pub width: u32,
    pub height: u32,
    pub refresh_rate: f64,
    pub pixel_encoding: String,
    pub io_flags: u32,
}

/// Error type for display configuration operations
#[derive(Debug)]
pub enum DisplayConfigError {
    /// Display not found or invalid ID
    InvalidDisplay(String),
    /// Failed to enumerate display modes
    EnumerationError(String),
    /// Failed to set display mode
    SetModeError(String),
}

impl fmt::Display for DisplayConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DisplayConfigError::InvalidDisplay(msg) => {
                write!(f, "Invalid display: {}", msg)
            }
            DisplayConfigError::EnumerationError(msg) => {
                write!(f, "Failed to enumerate display modes: {}", msg)
            }
            DisplayConfigError::SetModeError(msg) => {
                write!(f, "Failed to set display mode: {}", msg)
            }
        }
    }
}

impl Error for DisplayConfigError {}

/// Find the CGDirectDisplayID for a specific display
///
/// This function searches through all active displays to find one matching
/// the given criteria. For now, it returns the first external display found.
///
/// # Returns
/// - `Ok(Some(display_id))` if a matching display is found
/// - `Ok(None)` if no matching display is found
/// - `Err(DisplayConfigError)` if enumeration fails
pub fn find_glasses_display() -> Result<Option<u32>, DisplayConfigError> {
    // Get all active displays
    let displays = CGDisplay::active_displays()
        .map_err(|e| DisplayConfigError::EnumerationError(format!("Failed to get active displays: {:?}", e)))?;

    // Find the first external display (not the main display)
    for display_id in displays {
        let display = CGDisplay::new(display_id);

        // Skip the main display - glasses are usually secondary
        if !display.is_main() {
            return Ok(Some(display_id));
        }
    }

    Ok(None)
}

/// List all available display modes for a given display
///
/// # Arguments
/// - `display_id` - The CGDirectDisplayID to query
///
/// # Returns
/// - `Ok(Vec<DisplayMode>)` containing all available modes
/// - `Err(DisplayConfigError)` if the display is invalid or modes cannot be queried
pub fn list_display_modes(display_id: u32) -> Result<Vec<DisplayMode>, DisplayConfigError> {
    // Get all display modes using CGDisplayMode::all_display_modes
    // Pass NULL (ptr::null()) for options to get default modes
    let modes = CGDisplayMode::all_display_modes(display_id, ptr::null());

    if modes.is_none() {
        return Err(DisplayConfigError::InvalidDisplay(format!(
            "Display {} not found or has no available modes",
            display_id
        )));
    }

    let modes = modes.unwrap();
    let mut display_modes = Vec::new();

    for mode in modes {
        let width = mode.width() as u32;
        let height = mode.height() as u32;
        let refresh_rate = mode.refresh_rate();

        // Get pixel encoding as a string
        let pixel_encoding = mode.pixel_encoding().to_string();

        // Get IO flags (contains information about mode capabilities)
        let io_flags = mode.io_flags();

        display_modes.push(DisplayMode {
            width,
            height,
            refresh_rate,
            pixel_encoding,
            io_flags,
        });
    }

    Ok(display_modes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_display_mode_creation() {
        let mode = DisplayMode {
            width: 1920,
            height: 1080,
            refresh_rate: 60.0,
            pixel_encoding: "PPPP".to_string(),
            io_flags: 0,
        };
        assert_eq!(mode.width, 1920);
        assert_eq!(mode.height, 1080);
        assert_eq!(mode.refresh_rate, 60.0);
    }

    #[test]
    fn test_find_glasses_display() {
        // This test will only pass if external displays are connected
        // In CI/CD or headless environments, it should handle None gracefully
        let result = find_glasses_display();
        assert!(result.is_ok());
    }

    #[test]
    fn test_list_modes_invalid_display() {
        // Try to list modes for an invalid display ID
        let result = list_display_modes(999999);
        assert!(result.is_err());
    }
}
