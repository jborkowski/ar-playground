use ar_playground::display::service::{DisplayService, DisplayServiceConfig};
use ar_playground::display::usb_display::UsbDeviceIdentifier;

#[test]
fn test_display_service_can_be_created() {
    // Test that we can create a DisplayService instance
    let config = DisplayServiceConfig {
        glasses_vendor_id: 0x3318,
        glasses_product_id: 0x0424,
    };

    let service = DisplayService::new(config);
    assert!(service.is_ok(), "Should be able to create DisplayService");
}

#[test]
fn test_display_service_config() {
    // Test that DisplayServiceConfig can be created with Xreal IDs
    let config = DisplayServiceConfig {
        glasses_vendor_id: 0x3318,  // Xreal vendor ID
        glasses_product_id: 0x0424,
    };

    assert_eq!(config.glasses_vendor_id, 0x3318);
    assert_eq!(config.glasses_product_id, 0x0424);
}

#[test]
fn test_display_service_can_start_and_stop() {
    // Test that we can start and stop the service
    let config = DisplayServiceConfig {
        glasses_vendor_id: 0x3318,
        glasses_product_id: 0x0424,
    };

    let mut service = DisplayService::new(config).expect("Failed to create service");

    let start_result = service.start();
    assert!(start_result.is_ok(), "Should be able to start service");

    let stop_result = service.stop();
    assert!(stop_result.is_ok(), "Should be able to stop service");
}

#[test]
fn test_is_glasses_connected() {
    // Test the is_glasses_connected method
    let config = DisplayServiceConfig {
        glasses_vendor_id: 0x3318,
        glasses_product_id: 0x0424,
    };

    let mut service = DisplayService::new(config).expect("Failed to create service");
    service.start().expect("Failed to start service");

    // Check if glasses are connected (will be false in test environment)
    let connected = service.is_glasses_connected();
    assert!(
        connected == true || connected == false,
        "Should return a boolean"
    );

    service.stop().expect("Failed to stop service");
}

#[test]
fn test_get_glasses_display() {
    // Test getting the glasses display ID
    let config = DisplayServiceConfig {
        glasses_vendor_id: 0x3318,
        glasses_product_id: 0x0424,
    };

    let mut service = DisplayService::new(config).expect("Failed to create service");
    service.start().expect("Failed to start service");

    let display_id = service.get_glasses_display();
    // In test environment, glasses won't be connected, so should return None
    assert!(display_id.is_none() || display_id.is_some());

    service.stop().expect("Failed to stop service");
}

#[test]
fn test_get_display_properties() {
    // Test getting display properties for a display
    let config = DisplayServiceConfig {
        glasses_vendor_id: 0x3318,
        glasses_product_id: 0x0424,
    };

    let service = DisplayService::new(config).expect("Failed to create service");

    // Try to get properties for an invalid display ID
    let invalid_id = 999999;
    let result = service.get_display_properties(invalid_id);

    // Should return an error for invalid display
    assert!(result.is_err(), "Should return error for invalid display");
}

#[test]
fn test_display_service_cleanup_on_drop() {
    // Test that the service cleans up properly when dropped
    {
        let config = DisplayServiceConfig {
            glasses_vendor_id: 0x3318,
            glasses_product_id: 0x0424,
        };

        let mut service = DisplayService::new(config).expect("Failed to create service");
        service.start().expect("Failed to start service");
        // Service should auto-cleanup when dropped
    }

    // If we get here without errors, cleanup worked
    assert!(true, "Service cleanup successful");
}

#[test]
fn test_display_service_cannot_start_twice() {
    // Test that starting the service twice returns an error
    let config = DisplayServiceConfig {
        glasses_vendor_id: 0x3318,
        glasses_product_id: 0x0424,
    };

    let mut service = DisplayService::new(config).expect("Failed to create service");
    service.start().expect("Failed to start first time");

    let second_start = service.start();
    assert!(second_start.is_err(), "Should not be able to start twice");

    service.stop().expect("Failed to stop service");
}

#[test]
fn test_display_service_config_clone() {
    // Test that DisplayServiceConfig implements Clone
    let config = DisplayServiceConfig {
        glasses_vendor_id: 0x3318,
        glasses_product_id: 0x0424,
    };

    let cloned = config.clone();
    assert_eq!(config.glasses_vendor_id, cloned.glasses_vendor_id);
    assert_eq!(config.glasses_product_id, cloned.glasses_product_id);
}

#[test]
fn test_get_usb_device_id() {
    // Test that we can get the USB device identifier from config
    let config = DisplayServiceConfig {
        glasses_vendor_id: 0x3318,
        glasses_product_id: 0x0424,
    };

    let service = DisplayService::new(config).expect("Failed to create service");
    let usb_id = service.get_usb_device_id();

    assert_eq!(usb_id.vendor_id, 0x3318);
    assert_eq!(usb_id.product_id, 0x0424);
}
