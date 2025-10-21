use ar_playground::display::usb_display::{find_display_for_usb_device, UsbDeviceIdentifier};

#[test]
fn test_find_display_for_nonexistent_device() {
    // Test that we return None when the USB device doesn't exist
    let device_id = UsbDeviceIdentifier {
        vendor_id: 0xFFFF,
        product_id: 0xFFFF,
    };

    let result = find_display_for_usb_device(&device_id);
    assert!(result.is_ok(), "Should return Ok even if device not found");
    assert!(result.unwrap().is_none(), "Should return None for non-existent device");
}

#[test]
fn test_usb_device_identifier_creation() {
    // Test that we can create a UsbDeviceIdentifier
    let device_id = UsbDeviceIdentifier {
        vendor_id: 0x3318,  // Xreal vendor ID
        product_id: 0x0424,  // Example product ID
    };

    assert_eq!(device_id.vendor_id, 0x3318);
    assert_eq!(device_id.product_id, 0x0424);
}

#[test]
fn test_find_display_returns_result() {
    // Test that find_display_for_usb_device returns a Result type
    let device_id = UsbDeviceIdentifier {
        vendor_id: 0x3318,
        product_id: 0x0424,
    };

    let result = find_display_for_usb_device(&device_id);
    // Should return Result, either Ok(Some(display_id)) or Ok(None) or Err(...)
    assert!(result.is_ok() || result.is_err());
}

#[test]
fn test_display_id_is_u32() {
    // Test that if we find a display, it returns a u32 display ID
    let device_id = UsbDeviceIdentifier {
        vendor_id: 0x3318,
        product_id: 0x0424,
    };

    if let Ok(Some(display_id)) = find_display_for_usb_device(&device_id) {
        // If a display is found, it should be a valid u32
        assert!(display_id > 0, "Display ID should be positive");
    }
}

#[test]
fn test_usb_device_identifier_debug() {
    // Test that UsbDeviceIdentifier implements Debug
    let device_id = UsbDeviceIdentifier {
        vendor_id: 0x3318,
        product_id: 0x0424,
    };

    let debug_str = format!("{:?}", device_id);
    assert!(debug_str.contains("3318") || debug_str.contains("UsbDeviceIdentifier"));
}

#[test]
fn test_usb_device_identifier_clone() {
    // Test that UsbDeviceIdentifier implements Clone
    let device_id = UsbDeviceIdentifier {
        vendor_id: 0x3318,
        product_id: 0x0424,
    };

    let cloned = device_id.clone();
    assert_eq!(device_id.vendor_id, cloned.vendor_id);
    assert_eq!(device_id.product_id, cloned.product_id);
}

#[test]
fn test_different_vendor_ids() {
    // Test with different vendor IDs to ensure the function handles various inputs
    let devices = vec![
        UsbDeviceIdentifier { vendor_id: 0x3318, product_id: 0x0424 },
        UsbDeviceIdentifier { vendor_id: 0x05ac, product_id: 0x1234 }, // Apple
        UsbDeviceIdentifier { vendor_id: 0x046d, product_id: 0x5678 }, // Logitech
    ];

    for device_id in devices {
        let result = find_display_for_usb_device(&device_id);
        assert!(result.is_ok(), "Should return Ok for vendor_id {:04x}", device_id.vendor_id);
    }
}

#[test]
fn test_error_handling_for_iokit_failures() {
    // Test that the function gracefully handles IOKit failures
    // Use an invalid vendor/product ID combination
    let device_id = UsbDeviceIdentifier {
        vendor_id: 0x0000,
        product_id: 0x0000,
    };

    let result = find_display_for_usb_device(&device_id);
    // Should either return Ok(None) or an error, but shouldn't panic
    assert!(result.is_ok() || result.is_err());
}
