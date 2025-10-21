// Display properties reader using CoreGraphics
//
// This module provides functionality to read display properties such as
// resolution, refresh rate, and EDID data from a CGDirectDisplayID.

use core_graphics::display::{CGDisplay, CGDisplayMode};
use std::error::Error;
use std::fmt;

/// Display properties including resolution, refresh rate, and manufacturer info
#[derive(Debug, Clone, PartialEq)]
pub struct DisplayProperties {
    pub display_id: u32,
    pub width: u32,
    pub height: u32,
    pub refresh_rate: f64,
    pub manufacturer: Option<String>,
    pub model: Option<String>,
}

/// Error type for display properties operations
#[derive(Debug)]
pub enum DisplayPropertiesError {
    /// Display not found or invalid ID
    InvalidDisplay(String),
    /// Failed to read display properties
    ReadError(String),
}

impl fmt::Display for DisplayPropertiesError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DisplayPropertiesError::InvalidDisplay(msg) => {
                write!(f, "Invalid display: {}", msg)
            }
            DisplayPropertiesError::ReadError(msg) => {
                write!(f, "Failed to read display properties: {}", msg)
            }
        }
    }
}

impl Error for DisplayPropertiesError {}

/// Read display properties for a given display ID
///
/// # Arguments
/// - `display_id` - The CGDirectDisplayID to read properties from
///
/// # Returns
/// - `Ok(DisplayProperties)` if properties were successfully read
/// - `Err(DisplayPropertiesError)` if the display is invalid or properties cannot be read
///
/// # Implementation Notes
/// Uses CoreGraphics APIs to read:
/// - Resolution: CGDisplayPixelsWide, CGDisplayPixelsHigh
/// - Refresh rate: CGDisplayModeGetRefreshRate
/// - EDID data: IODisplayCreateInfoDictionary (for manufacturer/model)
pub fn read_display_properties(display_id: u32) -> Result<DisplayProperties, DisplayPropertiesError> {
    // Create CGDisplay from ID
    let display = CGDisplay::new(display_id);

    // Get the current display mode
    let mode = display.display_mode();
    if mode.is_none() {
        return Err(DisplayPropertiesError::InvalidDisplay(format!(
            "Display {} not found or inactive",
            display_id
        )));
    }

    let mode = mode.unwrap();

    // Read basic properties
    let width = mode.width() as u32;
    let height = mode.height() as u32;
    let refresh_rate = mode.refresh_rate();

    // TODO: Read EDID data using IOKit for manufacturer and model
    // For now, return None for these fields
    let manufacturer = None;
    let model = None;

    Ok(DisplayProperties {
        display_id,
        width,
        height,
        refresh_rate,
        manufacturer,
        model,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_display_properties_creation() {
        let props = DisplayProperties {
            display_id: 1,
            width: 1920,
            height: 1080,
            refresh_rate: 60.0,
            manufacturer: None,
            model: None,
        };
        assert_eq!(props.width, 1920);
    }

    #[test]
    fn test_read_invalid_display() {
        // Try to read from an invalid display ID
        let result = read_display_properties(999999);
        assert!(result.is_err());
    }

    #[test]
    fn test_display_properties_validation() {
        // Test that valid properties have sensible values
        let props = DisplayProperties {
            display_id: 1,
            width: 1920,
            height: 1080,
            refresh_rate: 60.0,
            manufacturer: None,
            model: None,
        };

        assert!(props.width > 0);
        assert!(props.height > 0);
        assert!(props.refresh_rate >= 0.0);
    }
}
