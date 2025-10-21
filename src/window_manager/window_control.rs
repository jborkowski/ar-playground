use core_foundation::base::{CFRelease, TCFType};
use core_foundation::string::CFString;
use core_graphics::display::CGPoint;
use core_graphics::geometry::CGSize;
use std::ffi::c_void;

#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    fn AXUIElementCreateApplication(pid: i32) -> *const c_void;
    fn AXUIElementCopyAttributeValue(
        element: *const c_void,
        attribute: *const c_void,
        value: *mut *const c_void,
    ) -> i32;
    fn AXUIElementSetAttributeValue(
        element: *const c_void,
        attribute: *const c_void,
        value: *const c_void,
    ) -> i32;
    fn AXValueCreate(value_type: u32, value_ptr: *const c_void) -> *const c_void;
}

const AX_WINDOWS_ATTRIBUTE: &str = "AXWindows";
const AX_POSITION_ATTRIBUTE: &str = "AXPosition";
const AX_SIZE_ATTRIBUTE: &str = "AXSize";
const AX_VALUE_CGPOINT_TYPE: u32 = 1;
const AX_VALUE_CGSIZE_TYPE: u32 = 2;

pub fn move_window(pid: i32, x: f64, y: f64) -> Result<(), String> {
    unsafe {
        let app_element = AXUIElementCreateApplication(pid);
        if app_element.is_null() {
            return Err("Could not create AXUIElement for PID".to_string());
        }

        // Get windows array
        let windows_attr = CFString::new(AX_WINDOWS_ATTRIBUTE);
        let mut windows_ref: *const c_void = std::ptr::null();
        let result = AXUIElementCopyAttributeValue(
            app_element,
            windows_attr.as_CFTypeRef() as *const c_void,
            &mut windows_ref,
        );

        if result != 0 || windows_ref.is_null() {
            CFRelease(app_element);
            return Err(format!("Could not get windows for application (error: {})", result));
        }

        // Get first window (for simplicity, could be extended to target specific windows)
        let windows_array = core_foundation::array::CFArray::<*const c_void>::wrap_under_create_rule(windows_ref as *const _);

        if windows_array.len() == 0 {
            CFRelease(app_element);
            return Err("Application has no windows".to_string());
        }

        let window_element = *windows_array.get(0).unwrap();

        // Create position value
        let new_position = CGPoint::new(x, y);
        let position_value = AXValueCreate(AX_VALUE_CGPOINT_TYPE, &new_position as *const _ as *const c_void);

        if position_value.is_null() {
            CFRelease(app_element);
            return Err("Could not create AXValue for position".to_string());
        }

        // Set position attribute
        let position_attr = CFString::new(AX_POSITION_ATTRIBUTE);
        let set_result = AXUIElementSetAttributeValue(
            window_element,
            position_attr.as_CFTypeRef() as *const c_void,
            position_value,
        );

        CFRelease(position_value);
        CFRelease(app_element);

        if set_result == 0 {
            Ok(())
        } else {
            Err(format!("Failed to set window position (error: {})", set_result))
        }
    }
}

pub fn resize_window(pid: i32, width: f64, height: f64) -> Result<(), String> {
    unsafe {
        let app_element = AXUIElementCreateApplication(pid);
        if app_element.is_null() {
            return Err("Could not create AXUIElement for PID".to_string());
        }

        // Get windows array
        let windows_attr = CFString::new(AX_WINDOWS_ATTRIBUTE);
        let mut windows_ref: *const c_void = std::ptr::null();
        let result = AXUIElementCopyAttributeValue(
            app_element,
            windows_attr.as_CFTypeRef() as *const c_void,
            &mut windows_ref,
        );

        if result != 0 || windows_ref.is_null() {
            CFRelease(app_element);
            return Err(format!("Could not get windows for application (error: {})", result));
        }

        let windows_array = core_foundation::array::CFArray::<*const c_void>::wrap_under_create_rule(windows_ref as *const _);

        if windows_array.len() == 0 {
            CFRelease(app_element);
            return Err("Application has no windows".to_string());
        }

        let window_element = *windows_array.get(0).unwrap();

        // Create size value
        let new_size = CGSize::new(width, height);
        let size_value = AXValueCreate(AX_VALUE_CGSIZE_TYPE, &new_size as *const _ as *const c_void);

        if size_value.is_null() {
            CFRelease(app_element);
            return Err("Could not create AXValue for size".to_string());
        }

        // Set size attribute
        let size_attr = CFString::new(AX_SIZE_ATTRIBUTE);
        let set_result = AXUIElementSetAttributeValue(
            window_element,
            size_attr.as_CFTypeRef() as *const c_void,
            size_value,
        );

        CFRelease(size_value);
        CFRelease(app_element);

        if set_result == 0 {
            Ok(())
        } else {
            Err(format!("Failed to set window size (error: {})", set_result))
        }
    }
}

pub fn check_accessibility_permissions() -> bool {
    #[link(name = "ApplicationServices", kind = "framework")]
    extern "C" {
        fn AXIsProcessTrusted() -> bool;
    }

    unsafe {
        AXIsProcessTrusted()
    }
}
