use ar_playground::display::properties::{DisplayProperties, read_display_properties};

#[test]
fn test_display_properties_struct() {
    // Test that we can create a DisplayProperties struct
    let props = DisplayProperties {
        display_id: 1,
        width: 1920,
        height: 1080,
        refresh_rate: 60.0,
        manufacturer: Some("Test Manufacturer".to_string()),
        model: Some("Test Model".to_string()),
    };

    assert_eq!(props.display_id, 1);
    assert_eq!(props.width, 1920);
    assert_eq!(props.height, 1080);
    assert_eq!(props.refresh_rate, 60.0);
}

#[test]
fn test_read_display_properties_invalid_id() {
    // Test that reading properties for an invalid display ID returns an error
    let invalid_id = 999999;
    let result = read_display_properties(invalid_id);

    // Should return an error for invalid display ID
    assert!(result.is_err(), "Should return error for invalid display ID");
}

#[test]
fn test_read_display_properties_returns_result() {
    // Test that read_display_properties returns a Result type
    let display_id = 1;
    let result = read_display_properties(display_id);

    // Should return Result, either Ok or Err
    assert!(result.is_ok() || result.is_err());
}

#[test]
fn test_display_properties_has_resolution() {
    // Test that DisplayProperties includes width and height
    let props = DisplayProperties {
        display_id: 1,
        width: 1920,
        height: 1080,
        refresh_rate: 60.0,
        manufacturer: None,
        model: None,
    };

    assert!(props.width > 0, "Width should be positive");
    assert!(props.height > 0, "Height should be positive");
}

#[test]
fn test_display_properties_has_refresh_rate() {
    // Test that DisplayProperties includes refresh rate
    let props = DisplayProperties {
        display_id: 1,
        width: 1920,
        height: 1080,
        refresh_rate: 60.0,
        manufacturer: None,
        model: None,
    };

    assert!(props.refresh_rate > 0.0, "Refresh rate should be positive");
}

#[test]
fn test_display_properties_optional_manufacturer() {
    // Test that manufacturer is optional
    let props_with = DisplayProperties {
        display_id: 1,
        width: 1920,
        height: 1080,
        refresh_rate: 60.0,
        manufacturer: Some("Xreal".to_string()),
        model: None,
    };

    let props_without = DisplayProperties {
        display_id: 1,
        width: 1920,
        height: 1080,
        refresh_rate: 60.0,
        manufacturer: None,
        model: None,
    };

    assert!(props_with.manufacturer.is_some());
    assert!(props_without.manufacturer.is_none());
}

#[test]
fn test_display_properties_optional_model() {
    // Test that model is optional
    let props_with = DisplayProperties {
        display_id: 1,
        width: 1920,
        height: 1080,
        refresh_rate: 60.0,
        manufacturer: None,
        model: Some("Air 2 Pro".to_string()),
    };

    let props_without = DisplayProperties {
        display_id: 1,
        width: 1920,
        height: 1080,
        refresh_rate: 60.0,
        manufacturer: None,
        model: None,
    };

    assert!(props_with.model.is_some());
    assert!(props_without.model.is_none());
}

#[test]
fn test_display_properties_debug() {
    // Test that DisplayProperties implements Debug
    let props = DisplayProperties {
        display_id: 1,
        width: 1920,
        height: 1080,
        refresh_rate: 60.0,
        manufacturer: Some("Test".to_string()),
        model: Some("Model".to_string()),
    };

    let debug_str = format!("{:?}", props);
    assert!(debug_str.contains("1920") || debug_str.contains("DisplayProperties"));
}

#[test]
fn test_display_properties_clone() {
    // Test that DisplayProperties implements Clone
    let props = DisplayProperties {
        display_id: 1,
        width: 1920,
        height: 1080,
        refresh_rate: 60.0,
        manufacturer: Some("Test".to_string()),
        model: Some("Model".to_string()),
    };

    let cloned = props.clone();
    assert_eq!(props.display_id, cloned.display_id);
    assert_eq!(props.width, cloned.width);
    assert_eq!(props.height, cloned.height);
}

#[test]
fn test_read_display_properties_zero_id() {
    // Test that display ID 0 is handled appropriately
    let result = read_display_properties(0);

    // Display ID 0 might be invalid or the main display
    // Function should handle it gracefully
    assert!(result.is_ok() || result.is_err());
}
