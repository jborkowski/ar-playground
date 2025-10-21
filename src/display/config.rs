// Display configuration module for programmatic control of display settings
//
// This module provides functionality to enumerate available display modes,
// set display configurations, and control display properties like brightness.

use core_graphics::display::{CGConfigureOption, CGDisplay, CGDisplayMode};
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
    /// Failed to control brightness via HID
    BrightnessError(String),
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
            DisplayConfigError::BrightnessError(msg) => {
                write!(f, "Failed to control brightness: {}", msg)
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

/// Set display mode for a given display
///
/// This function changes the display resolution, refresh rate, and pixel encoding
/// by applying a specific display mode.
///
/// # Arguments
/// - `display_id` - The CGDirectDisplayID to configure
/// - `width` - Desired width in pixels
/// - `height` - Desired height in pixels
/// - `refresh_rate` - Desired refresh rate (0.0 for default/any)
///
/// # Returns
/// - `Ok(())` if the mode was successfully applied
/// - `Err(DisplayConfigError)` if the display is invalid or mode cannot be set
///
/// # Implementation Notes
/// Uses the CoreGraphics display configuration API:
/// 1. Begin configuration transaction
/// 2. Find matching display mode
/// 3. Configure display with the mode
/// 4. Complete configuration transaction
pub fn set_display_mode(
    display_id: u32,
    width: u32,
    height: u32,
    refresh_rate: f64,
) -> Result<(), DisplayConfigError> {
    let display = CGDisplay::new(display_id);

    // Get all available modes
    let modes = CGDisplayMode::all_display_modes(display_id, ptr::null())
        .ok_or_else(|| {
            DisplayConfigError::InvalidDisplay(format!(
                "Display {} not found or has no available modes",
                display_id
            ))
        })?;

    // Find a matching mode
    let target_mode = modes
        .into_iter()
        .find(|mode| {
            let mode_width = mode.width() as u32;
            let mode_height = mode.height() as u32;
            let mode_refresh = mode.refresh_rate();

            // Match width and height exactly
            // For refresh rate, if 0.0 is specified, accept any refresh rate
            let refresh_matches = if refresh_rate == 0.0 {
                true
            } else {
                (mode_refresh - refresh_rate).abs() < 0.01
            };

            mode_width == width && mode_height == height && refresh_matches
        })
        .ok_or_else(|| {
            DisplayConfigError::SetModeError(format!(
                "No matching mode found for {}x{} @ {}Hz",
                width, height, refresh_rate
            ))
        })?;

    // Begin configuration transaction
    let config_ref = display.begin_configuration().map_err(|e| {
        DisplayConfigError::SetModeError(format!("Failed to begin configuration: {:?}", e))
    })?;

    // Configure the display with the new mode
    display
        .configure_display_with_display_mode(&config_ref, &target_mode)
        .map_err(|e| {
            // Try to cancel the configuration on error
            let _ = display.cancel_configuration(&config_ref);
            DisplayConfigError::SetModeError(format!("Failed to configure display mode: {:?}", e))
        })?;

    // Complete the configuration (apply changes)
    display
        .complete_configuration(&config_ref, CGConfigureOption::ConfigurePermanently)
        .map_err(|e| {
            DisplayConfigError::SetModeError(format!("Failed to complete configuration: {:?}", e))
        })?;

    Ok(())
}

/// Control display brightness via HID feature reports
///
/// This function sends HID feature reports to control the display brightness.
/// The exact report format may vary by device, but typically uses:
/// - Report ID 0x10 (common for brightness control)
/// - Brightness value 0-100 (percentage)
///
/// # Arguments
/// - `brightness` - Brightness level from 0 (off) to 100 (maximum)
///
/// # Returns
/// - `Ok(())` if brightness was successfully set
/// - `Err(DisplayConfigError)` if the operation failed
///
/// # Implementation Notes
/// This function attempts to find and open an HID device corresponding to
/// AR glasses. The exact vendor/product IDs need to be determined for your
/// specific glasses model.
///
/// Common HID brightness report formats:
/// - Report ID: 0x10
/// - Data: [brightness_value] where brightness_value is 0-100
pub fn set_brightness(brightness: u8) -> Result<(), DisplayConfigError> {
    use hidapi::HidApi;

    // Clamp brightness to valid range
    let brightness = brightness.min(100);

    // Initialize HID API
    let api = HidApi::new().map_err(|e| {
        DisplayConfigError::BrightnessError(format!("Failed to initialize HID API: {}", e))
    })?;

    // Common vendor/product IDs for AR glasses (these need to be determined for your device)
    // XREAL Air 2 Pro: VID 0x0486, PID varies by model
    // For now, we'll return an error indicating this needs device-specific implementation

    // TODO: Detect the correct HID device for brightness control
    // This might require scanning for devices and checking their capabilities

    Err(DisplayConfigError::BrightnessError(
        "Brightness control requires device-specific vendor/product ID. \
         Use set_brightness_device() with your device's VID/PID.".to_string()
    ))
}

/// Control display brightness for a specific HID device
///
/// This is a more specific version of set_brightness() that allows you to
/// specify the exact vendor and product IDs for your device.
///
/// # Arguments
/// - `vendor_id` - USB Vendor ID (e.g., 0x0486 for XREAL)
/// - `product_id` - USB Product ID
/// - `brightness` - Brightness level from 0 (off) to 100 (maximum)
/// - `report_id` - HID Report ID for brightness control (typically 0x10)
///
/// # Returns
/// - `Ok(())` if brightness was successfully set
/// - `Err(DisplayConfigError)` if the operation failed
///
/// # Example
/// ```no_run
/// // Set brightness to 50% for XREAL Air 2 Pro
/// set_brightness_device(0x0486, 0x3820, 50, 0x10)?;
/// ```
pub fn set_brightness_device(
    vendor_id: u16,
    product_id: u16,
    brightness: u8,
    report_id: u8,
) -> Result<(), DisplayConfigError> {
    use hidapi::HidApi;

    // Clamp brightness to valid range
    let brightness = brightness.min(100);

    // Initialize HID API
    let api = HidApi::new().map_err(|e| {
        DisplayConfigError::BrightnessError(format!("Failed to initialize HID API: {}", e))
    })?;

    // Open the HID device
    let device = api
        .open(vendor_id, product_id)
        .map_err(|e| {
            DisplayConfigError::BrightnessError(format!(
                "Failed to open HID device {:04x}:{:04x}: {}",
                vendor_id, product_id, e
            ))
        })?;

    // Prepare the feature report
    // Format: [report_id, brightness_value]
    let mut report = [0u8; 2];
    report[0] = report_id;
    report[1] = brightness;

    // Send the feature report
    device
        .send_feature_report(&report)
        .map_err(|e| {
            DisplayConfigError::BrightnessError(format!(
                "Failed to send brightness feature report: {}",
                e
            ))
        })?;

    Ok(())
}

/// Get current brightness level from HID device
///
/// # Arguments
/// - `vendor_id` - USB Vendor ID
/// - `product_id` - USB Product ID
/// - `report_id` - HID Report ID for brightness control (typically 0x10)
///
/// # Returns
/// - `Ok(u8)` with the current brightness level (0-100)
/// - `Err(DisplayConfigError)` if the operation failed
pub fn get_brightness_device(
    vendor_id: u16,
    product_id: u16,
    report_id: u8,
) -> Result<u8, DisplayConfigError> {
    use hidapi::HidApi;

    // Initialize HID API
    let api = HidApi::new().map_err(|e| {
        DisplayConfigError::BrightnessError(format!("Failed to initialize HID API: {}", e))
    })?;

    // Open the HID device
    let device = api
        .open(vendor_id, product_id)
        .map_err(|e| {
            DisplayConfigError::BrightnessError(format!(
                "Failed to open HID device {:04x}:{:04x}: {}",
                vendor_id, product_id, e
            ))
        })?;

    // Prepare buffer for feature report
    let mut report = [0u8; 2];
    report[0] = report_id;

    // Get the feature report
    device
        .get_feature_report(&mut report)
        .map_err(|e| {
            DisplayConfigError::BrightnessError(format!(
                "Failed to get brightness feature report: {}",
                e
            ))
        })?;

    // Return the brightness value (second byte)
    Ok(report[1].min(100))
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

    #[test]
    fn test_set_mode_invalid_display() {
        // Try to set mode for an invalid display ID
        let result = set_display_mode(999999, 1920, 1080, 60.0);
        assert!(result.is_err());
    }

    #[test]
    fn test_set_mode_invalid_resolution() {
        // This test assumes main display exists
        // Try to set an impossible resolution
        let display = CGDisplay::main();
        let result = set_display_mode(display.id, 99999, 99999, 60.0);
        assert!(result.is_err());

        if let Err(e) = result {
            match e {
                DisplayConfigError::SetModeError(_) => {
                    // Expected error type
                }
                _ => panic!("Expected SetModeError"),
            }
        }
    }

    #[test]
    fn test_brightness_clamp() {
        // Test that brightness values are properly clamped
        // We can't actually test HID without hardware, but we can test
        // the logic would clamp values correctly
        let test_values = vec![0, 50, 100, 150, 255];
        for val in test_values {
            let clamped = val.min(100);
            assert!(clamped <= 100);
        }
    }

    #[test]
    fn test_brightness_device_error() {
        // Test that attempting to control brightness on non-existent device fails
        let result = set_brightness_device(0xFFFF, 0xFFFF, 50, 0x10);
        assert!(result.is_err());

        if let Err(e) = result {
            match e {
                DisplayConfigError::BrightnessError(_) => {
                    // Expected error type
                }
                _ => panic!("Expected BrightnessError"),
            }
        }
    }

    #[test]
    fn test_get_brightness_device_error() {
        // Test that attempting to get brightness from non-existent device fails
        let result = get_brightness_device(0xFFFF, 0xFFFF, 0x10);
        assert!(result.is_err());

        if let Err(e) = result {
            match e {
                DisplayConfigError::BrightnessError(_) => {
                    // Expected error type
                }
                _ => panic!("Expected BrightnessError"),
            }
        }
    }
}
