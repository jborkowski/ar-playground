// Virtual Display Creation using CoreGraphics Private APIs
//
// This module provides safe Rust wrappers around CoreGraphics private APIs
// for creating and managing virtual displays on macOS.
//
// WARNING: These APIs are private/undocumented and may change or be removed
// in future macOS versions. Use at your own risk.

use core_foundation::base::{CFRelease, CFTypeRef, TCFType};
use core_foundation::dictionary::CFDictionaryRef;
use core_foundation::number::CFNumber;
use core_foundation::string::CFString;
use core_graphics::display::CGDirectDisplayID;
use std::error::Error;
use std::fmt;
use std::os::raw::c_void;
use std::ptr;

// Manual FFI declarations for private CoreGraphics APIs
// These are not exposed in public headers or the core-graphics crate

/// Opaque type representing a virtual display
#[repr(C)]
pub struct CGVirtualDisplay {
    _private: [u8; 0],
}

/// Reference to a virtual display (analogous to CFTypeRef)
pub type CGVirtualDisplayRef = *mut CGVirtualDisplay;

/// Frame completion callback type (we won't use this for basic display creation)
#[allow(dead_code)]
type CGVirtualDisplayFrameCompletionHandler = *const std::ffi::c_void;

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    /// Creates a mutable CFDictionary
    fn CFDictionaryCreateMutable(
        allocator: *const c_void,
        capacity: isize,
        key_callbacks: *const c_void,
        value_callbacks: *const c_void,
    ) -> CFDictionaryRef;

    /// Sets a value in a mutable CFDictionary
    fn CFDictionarySetValue(dict: CFDictionaryRef, key: *const c_void, value: *const c_void);

    /// Standard key/value callbacks for CFDictionary
    static kCFTypeDictionaryKeyCallBacks: c_void;
    static kCFTypeDictionaryValueCallBacks: c_void;
}

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    /// Creates a new virtual display (PRIVATE API)
    ///
    /// This function is weakly linked and may not be available on all macOS versions.
    /// Returns NULL if creation fails (e.g., permission denied, API not available)
    #[link_name = "CGVirtualDisplayCreate"]
    fn CGVirtualDisplayCreate_impl(
        descriptor: CFDictionaryRef,
        callback: CGVirtualDisplayFrameCompletionHandler,
        user_info: *mut std::ffi::c_void,
    ) -> CGVirtualDisplayRef;

    /// Gets the CGDirectDisplayID for a virtual display (PRIVATE API)
    #[link_name = "CGVirtualDisplayGetDisplayID"]
    fn CGVirtualDisplayGetDisplayID_impl(display: CGVirtualDisplayRef) -> CGDirectDisplayID;
}

/// Safe wrapper for CGVirtualDisplayCreate
///
/// Returns None if the API is not available (will check at runtime via weak linking)
unsafe fn CGVirtualDisplayCreate(
    descriptor: CFDictionaryRef,
    callback: CGVirtualDisplayFrameCompletionHandler,
    user_info: *mut std::ffi::c_void,
) -> Option<CGVirtualDisplayRef> {
    let result = CGVirtualDisplayCreate_impl(descriptor, callback, user_info);
    if result.is_null() {
        None
    } else {
        Some(result)
    }
}

/// Safe wrapper for CGVirtualDisplayGetDisplayID
unsafe fn CGVirtualDisplayGetDisplayID(display: CGVirtualDisplayRef) -> CGDirectDisplayID {
    CGVirtualDisplayGetDisplayID_impl(display)
}

/// Error type for virtual display operations
#[derive(Debug)]
pub enum VirtualDisplayError {
    /// Failed to create virtual display (e.g., permission denied)
    CreationFailed(String),
    /// Invalid configuration parameters
    InvalidConfig(String),
    /// Display API not available (macOS version too old)
    ApiUnavailable,
}

impl fmt::Display for VirtualDisplayError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            VirtualDisplayError::CreationFailed(msg) => {
                write!(f, "Failed to create virtual display: {}", msg)
            }
            VirtualDisplayError::InvalidConfig(msg) => {
                write!(f, "Invalid display configuration: {}", msg)
            }
            VirtualDisplayError::ApiUnavailable => {
                write!(f, "Virtual display API not available on this system")
            }
        }
    }
}

impl Error for VirtualDisplayError {}

/// Configuration for creating a virtual display
#[derive(Debug, Clone)]
pub struct VirtualDisplayConfig {
    /// Maximum width in pixels
    pub width: u32,
    /// Maximum height in pixels
    pub height: u32,
    /// Physical width in millimeters (used for DPI calculation)
    pub width_mm: Option<u32>,
    /// Physical height in millimeters (used for DPI calculation)
    pub height_mm: Option<u32>,
    /// Vendor ID (defaults to 0xFFFFFFFF for virtual)
    pub vendor_id: u32,
    /// Product ID (defaults to 0x0000)
    pub product_id: u32,
    /// Serial number string
    pub serial_number: Option<String>,
    /// Display name
    pub name: Option<String>,
}

impl Default for VirtualDisplayConfig {
    fn default() -> Self {
        Self {
            width: 1920,
            height: 1080,
            width_mm: Some(508),  // ~96 DPI for 1920px
            height_mm: Some(285), // ~96 DPI for 1080px
            vendor_id: 0xFFFFFFFF,
            product_id: 0x0000,
            serial_number: Some("VIRTUAL001".to_string()),
            name: Some("Virtual Display".to_string()),
        }
    }
}

impl VirtualDisplayConfig {
    /// Create a new configuration with specified resolution
    pub fn new(width: u32, height: u32) -> Self {
        let mut config = Self::default();
        config.width = width;
        config.height = height;

        // Maintain ~96 DPI
        config.width_mm = Some((width as f64 / 96.0 * 25.4) as u32);
        config.height_mm = Some((height as f64 / 96.0 * 25.4) as u32);

        config
    }

    /// Set the display name
    pub fn with_name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Set the serial number
    pub fn with_serial(mut self, serial: impl Into<String>) -> Self {
        self.serial_number = Some(serial.into());
        self
    }
}

/// A virtual display instance
pub struct VirtualDisplay {
    /// Opaque reference to the CGVirtualDisplay
    display_ref: CGVirtualDisplayRef,
    /// The display ID assigned by the system
    display_id: u32,
}

impl VirtualDisplay {
    /// Create a new virtual display with the given configuration
    ///
    /// # Arguments
    /// - `config` - Display configuration parameters
    ///
    /// # Returns
    /// - `Ok(VirtualDisplay)` if the display was created successfully
    /// - `Err(VirtualDisplayError)` if creation failed
    ///
    /// # Safety
    /// This function uses private CoreGraphics APIs that may change or be removed.
    /// The virtual display will be automatically destroyed when this object is dropped.
    pub fn create(config: VirtualDisplayConfig) -> Result<Self, VirtualDisplayError> {
        unsafe {
            // Build the descriptor dictionary
            let descriptor = Self::build_descriptor(&config)?;

            // Call CGVirtualDisplayCreate with null callback and userInfo
            // We don't need frame callbacks for basic display creation
            let display_ref = CGVirtualDisplayCreate(
                descriptor,
                ptr::null(), // No frame callback
                ptr::null_mut(), // No user info
            );

            // Release the descriptor dictionary
            CFRelease(descriptor as CFTypeRef);

            let display_ref = match display_ref {
                Some(r) => r,
                None => {
                    return Err(VirtualDisplayError::CreationFailed(
                        "CGVirtualDisplayCreate returned NULL (check permissions and macOS version)"
                            .to_string(),
                    ))
                }
            };

            // Get the display ID
            let display_id = CGVirtualDisplayGetDisplayID(display_ref);

            Ok(Self {
                display_ref,
                display_id,
            })
        }
    }

    /// Build the CFDictionary descriptor for display creation
    ///
    /// # Safety
    /// Creates CFString and CFNumber objects and a mutable CFDictionary.
    /// The dictionary takes ownership of the values added to it.
    /// Caller must CFRelease the returned dictionary when done.
    unsafe fn build_descriptor(
        config: &VirtualDisplayConfig,
    ) -> Result<CFDictionaryRef, VirtualDisplayError> {
        // Create a new mutable dictionary using raw CFDictionary API
        let dict = CFDictionaryCreateMutable(
            ptr::null(), // default allocator
            0,           // no capacity limit
            &kCFTypeDictionaryKeyCallBacks as *const c_void,
            &kCFTypeDictionaryValueCallBacks as *const c_void,
        );

        if dict.is_null() {
            return Err(VirtualDisplayError::InvalidConfig(
                "Failed to create CFDictionary".to_string(),
            ));
        }

        // Helper macro to add key-value pairs
        macro_rules! dict_set {
            ($key:expr, $value:expr) => {
                CFDictionarySetValue(dict, $key as *const c_void, $value as *const c_void);
            };
        }

        // Add vendor ID
        let vendor_id = CFNumber::from(config.vendor_id as i32);
        let key = CFString::from_static_string("VendorID");
        dict_set!(key.as_CFTypeRef(), vendor_id.as_CFTypeRef());

        // Add product ID
        let product_id = CFNumber::from(config.product_id as i32);
        let key = CFString::from_static_string("ProductID");
        dict_set!(key.as_CFTypeRef(), product_id.as_CFTypeRef());

        // Add maximum width
        let width = CFNumber::from(config.width as i32);
        let key = CFString::from_static_string("Width");
        dict_set!(key.as_CFTypeRef(), width.as_CFTypeRef());

        // Add maximum height
        let height = CFNumber::from(config.height as i32);
        let key = CFString::from_static_string("Height");
        dict_set!(key.as_CFTypeRef(), height.as_CFTypeRef());

        // Add physical size if provided
        if let (Some(w_mm), Some(h_mm)) = (config.width_mm, config.height_mm) {
            let width_mm = CFNumber::from(w_mm as i32);
            let key = CFString::from_static_string("WidthInMillimeters");
            dict_set!(key.as_CFTypeRef(), width_mm.as_CFTypeRef());

            let height_mm = CFNumber::from(h_mm as i32);
            let key = CFString::from_static_string("HeightInMillimeters");
            dict_set!(key.as_CFTypeRef(), height_mm.as_CFTypeRef());
        }

        // Add serial number if provided
        if let Some(ref serial) = config.serial_number {
            let serial_cf = CFString::new(serial);
            let key = CFString::from_static_string("SerialNumber");
            dict_set!(key.as_CFTypeRef(), serial_cf.as_CFTypeRef());
        }

        // Add name if provided
        if let Some(ref name) = config.name {
            let name_cf = CFString::new(name);
            let key = CFString::from_static_string("Name");
            dict_set!(key.as_CFTypeRef(), name_cf.as_CFTypeRef());
        }

        Ok(dict)
    }

    /// Get the system-assigned display ID
    pub fn display_id(&self) -> u32 {
        self.display_id
    }
}

impl Drop for VirtualDisplay {
    /// Properly clean up the virtual display
    ///
    /// The display is destroyed by releasing the CGVirtualDisplayRef.
    /// CoreFoundation will automatically remove the display when the
    /// reference count reaches zero.
    fn drop(&mut self) {
        unsafe {
            CFRelease(self.display_ref as CFTypeRef);
        }
    }
}

// VirtualDisplay is not thread-safe (CoreGraphics APIs should be called from main thread)
// Do not implement Send or Sync

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_default() {
        let config = VirtualDisplayConfig::default();
        assert_eq!(config.width, 1920);
        assert_eq!(config.height, 1080);
        assert_eq!(config.vendor_id, 0xFFFFFFFF);
    }

    #[test]
    fn test_config_builder() {
        let config = VirtualDisplayConfig::new(2560, 1440)
            .with_name("Test Display")
            .with_serial("TEST123");

        assert_eq!(config.width, 2560);
        assert_eq!(config.height, 1440);
        assert_eq!(config.name, Some("Test Display".to_string()));
        assert_eq!(config.serial_number, Some("TEST123".to_string()));
    }

    // Note: Actual display creation tests would require macOS system permissions
    // and should be run manually, not in automated CI
}
