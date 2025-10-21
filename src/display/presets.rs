// Display preset management for saving and loading configurations
//
// This module provides functionality to save and load display configurations
// as named presets to a JSON file in the user's config directory.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::error::Error;
use std::fmt;
use std::fs;
use std::path::PathBuf;

/// Represents a saved display configuration preset
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DisplayPreset {
    /// Display resolution width in pixels
    pub width: u32,
    /// Display resolution height in pixels
    pub height: u32,
    /// Refresh rate in Hz
    pub refresh_rate: f64,
    /// Brightness level (0-100)
    pub brightness: u8,
    /// Optional color profile name
    pub color_profile: Option<String>,
}

/// Collection of named display presets
#[derive(Debug, Clone, Serialize, Deserialize)]
struct PresetCollection {
    presets: HashMap<String, DisplayPreset>,
}

impl PresetCollection {
    fn new() -> Self {
        PresetCollection {
            presets: HashMap::new(),
        }
    }
}

/// Error type for preset management operations
#[derive(Debug)]
pub enum PresetError {
    /// Preset not found
    NotFound(String),
    /// Failed to read/write preset file
    IoError(String),
    /// Failed to serialize/deserialize preset
    SerializationError(String),
    /// Invalid preset data
    InvalidPreset(String),
}

impl fmt::Display for PresetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PresetError::NotFound(msg) => write!(f, "Preset not found: {}", msg),
            PresetError::IoError(msg) => write!(f, "I/O error: {}", msg),
            PresetError::SerializationError(msg) => write!(f, "Serialization error: {}", msg),
            PresetError::InvalidPreset(msg) => write!(f, "Invalid preset: {}", msg),
        }
    }
}

impl Error for PresetError {}

/// Get the path to the presets configuration file
///
/// Creates the directory if it doesn't exist.
/// Uses `~/.config/ar-playground/presets.json` on Unix-like systems.
fn get_presets_path() -> Result<PathBuf, PresetError> {
    let config_dir = dirs::config_dir()
        .ok_or_else(|| PresetError::IoError("Could not determine config directory".to_string()))?;

    let app_config_dir = config_dir.join("ar-playground");

    // Create directory if it doesn't exist
    fs::create_dir_all(&app_config_dir).map_err(|e| {
        PresetError::IoError(format!("Failed to create config directory: {}", e))
    })?;

    Ok(app_config_dir.join("presets.json"))
}

/// Load all presets from the configuration file
fn load_presets() -> Result<PresetCollection, PresetError> {
    let path = get_presets_path()?;

    // If file doesn't exist, return empty collection
    if !path.exists() {
        return Ok(PresetCollection::new());
    }

    let contents = fs::read_to_string(&path)
        .map_err(|e| PresetError::IoError(format!("Failed to read presets file: {}", e)))?;

    let collection: PresetCollection = serde_json::from_str(&contents).map_err(|e| {
        PresetError::SerializationError(format!("Failed to parse presets file: {}", e))
    })?;

    Ok(collection)
}

/// Save all presets to the configuration file
fn save_presets(collection: &PresetCollection) -> Result<(), PresetError> {
    let path = get_presets_path()?;

    let contents = serde_json::to_string_pretty(collection).map_err(|e| {
        PresetError::SerializationError(format!("Failed to serialize presets: {}", e))
    })?;

    fs::write(&path, contents)
        .map_err(|e| PresetError::IoError(format!("Failed to write presets file: {}", e)))?;

    Ok(())
}

/// Save a display configuration as a named preset
///
/// # Arguments
/// - `name` - Name for the preset
/// - `preset` - The display configuration to save
///
/// # Returns
/// - `Ok(())` if the preset was saved successfully
/// - `Err(PresetError)` if the operation failed
///
/// # Example
/// ```no_run
/// let preset = DisplayPreset {
///     width: 1920,
///     height: 1080,
///     refresh_rate: 60.0,
///     brightness: 50,
///     color_profile: None,
/// };
/// save_preset("my_preset", &preset)?;
/// ```
pub fn save_preset(name: &str, preset: &DisplayPreset) -> Result<(), PresetError> {
    // Validate preset
    if preset.brightness > 100 {
        return Err(PresetError::InvalidPreset(
            "Brightness must be between 0 and 100".to_string(),
        ));
    }

    if name.trim().is_empty() {
        return Err(PresetError::InvalidPreset(
            "Preset name cannot be empty".to_string(),
        ));
    }

    // Load existing presets
    let mut collection = load_presets()?;

    // Add or update preset
    collection.presets.insert(name.to_string(), preset.clone());

    // Save back to file
    save_presets(&collection)?;

    Ok(())
}

/// Load a named display preset
///
/// # Arguments
/// - `name` - Name of the preset to load
///
/// # Returns
/// - `Ok(DisplayPreset)` if the preset was found
/// - `Err(PresetError)` if the preset was not found or couldn't be loaded
///
/// # Example
/// ```no_run
/// let preset = load_preset("my_preset")?;
/// println!("Resolution: {}x{}", preset.width, preset.height);
/// ```
pub fn load_preset(name: &str) -> Result<DisplayPreset, PresetError> {
    let collection = load_presets()?;

    collection
        .presets
        .get(name)
        .cloned()
        .ok_or_else(|| PresetError::NotFound(format!("Preset '{}' not found", name)))
}

/// List all available preset names
///
/// # Returns
/// - `Ok(Vec<String>)` with all preset names
/// - `Err(PresetError)` if the presets file couldn't be read
pub fn list_presets() -> Result<Vec<String>, PresetError> {
    let collection = load_presets()?;
    let mut names: Vec<String> = collection.presets.keys().cloned().collect();
    names.sort();
    Ok(names)
}

/// Delete a named preset
///
/// # Arguments
/// - `name` - Name of the preset to delete
///
/// # Returns
/// - `Ok(())` if the preset was deleted successfully
/// - `Err(PresetError)` if the preset was not found or couldn't be deleted
pub fn delete_preset(name: &str) -> Result<(), PresetError> {
    let mut collection = load_presets()?;

    if collection.presets.remove(name).is_none() {
        return Err(PresetError::NotFound(format!("Preset '{}' not found", name)));
    }

    save_presets(&collection)?;
    Ok(())
}

/// Apply a preset to the display
///
/// This is a convenience function that loads a preset and applies its settings
/// using the functions from the config module.
///
/// # Arguments
/// - `name` - Name of the preset to apply
/// - `display_id` - The CGDirectDisplayID to configure
/// - `vendor_id` - USB Vendor ID for brightness control (optional)
/// - `product_id` - USB Product ID for brightness control (optional)
/// - `brightness_report_id` - HID Report ID for brightness (optional)
///
/// # Returns
/// - `Ok(())` if the preset was applied successfully
/// - `Err` if the preset couldn't be loaded or applied
pub fn apply_preset(
    name: &str,
    display_id: u32,
    vendor_id: Option<u16>,
    product_id: Option<u16>,
    brightness_report_id: Option<u8>,
) -> Result<(), Box<dyn Error>> {
    use super::config::{set_brightness_device, set_display_mode};

    let preset = load_preset(name)?;

    // Apply display mode
    set_display_mode(display_id, preset.width, preset.height, preset.refresh_rate)?;

    // Apply brightness if HID device info is provided
    if let (Some(vid), Some(pid), Some(report_id)) =
        (vendor_id, product_id, brightness_report_id)
    {
        set_brightness_device(vid, pid, preset.brightness, report_id)?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_preset_creation() {
        let preset = DisplayPreset {
            width: 1920,
            height: 1080,
            refresh_rate: 60.0,
            brightness: 50,
            color_profile: None,
        };

        assert_eq!(preset.width, 1920);
        assert_eq!(preset.height, 1080);
        assert_eq!(preset.brightness, 50);
    }

    #[test]
    fn test_preset_serialization() {
        let preset = DisplayPreset {
            width: 1920,
            height: 1080,
            refresh_rate: 60.0,
            brightness: 75,
            color_profile: Some("sRGB".to_string()),
        };

        let json = serde_json::to_string(&preset).unwrap();
        let deserialized: DisplayPreset = serde_json::from_str(&json).unwrap();

        assert_eq!(preset, deserialized);
    }

    #[test]
    fn test_invalid_brightness() {
        let preset = DisplayPreset {
            width: 1920,
            height: 1080,
            refresh_rate: 60.0,
            brightness: 150, // Invalid
            color_profile: None,
        };

        let result = save_preset("test", &preset);
        assert!(result.is_err());

        if let Err(e) = result {
            match e {
                PresetError::InvalidPreset(_) => {
                    // Expected error type
                }
                _ => panic!("Expected InvalidPreset error"),
            }
        }
    }

    #[test]
    fn test_empty_name() {
        let preset = DisplayPreset {
            width: 1920,
            height: 1080,
            refresh_rate: 60.0,
            brightness: 50,
            color_profile: None,
        };

        let result = save_preset("", &preset);
        assert!(result.is_err());
    }

    #[test]
    fn test_load_nonexistent_preset() {
        let result = load_preset("nonexistent_preset_12345");
        assert!(result.is_err());

        if let Err(e) = result {
            match e {
                PresetError::NotFound(_) => {
                    // Expected error type
                }
                _ => panic!("Expected NotFound error"),
            }
        }
    }
}
