// DisplayService - Unified API for display detection and management
//
// This module combines display event listening, USB-to-display correlation,
// and property reading into a cohesive service with a clean API.

use crate::display::listener::{DisplayListener, DisplayListenerError};
use crate::display::properties::{DisplayProperties, DisplayPropertiesError, read_display_properties};
use crate::display::usb_display::{UsbDeviceIdentifier, find_display_for_usb_device};
use std::error::Error;
use std::fmt;
use std::sync::{Arc, Mutex};

/// Configuration for DisplayService
#[derive(Debug, Clone, Copy)]
pub struct DisplayServiceConfig {
    /// Vendor ID of the glasses (e.g., 0x3318 for Xreal)
    pub glasses_vendor_id: u16,
    /// Product ID of the glasses
    pub glasses_product_id: u16,
}

/// Error type for DisplayService operations
#[derive(Debug)]
pub enum DisplayServiceError {
    /// Listener operation failed
    ListenerError(DisplayListenerError),
    /// Properties read failed
    PropertiesError(DisplayPropertiesError),
    /// Service already running
    AlreadyRunning,
    /// Service not running
    NotRunning,
}

impl fmt::Display for DisplayServiceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DisplayServiceError::ListenerError(e) => write!(f, "Listener error: {}", e),
            DisplayServiceError::PropertiesError(e) => write!(f, "Properties error: {}", e),
            DisplayServiceError::AlreadyRunning => write!(f, "DisplayService is already running"),
            DisplayServiceError::NotRunning => write!(f, "DisplayService is not running"),
        }
    }
}

impl Error for DisplayServiceError {}

impl From<DisplayListenerError> for DisplayServiceError {
    fn from(err: DisplayListenerError) -> Self {
        DisplayServiceError::ListenerError(err)
    }
}

impl From<DisplayPropertiesError> for DisplayServiceError {
    fn from(err: DisplayPropertiesError) -> Self {
        DisplayServiceError::PropertiesError(err)
    }
}

/// Internal state for the DisplayService
struct DisplayServiceState {
    is_running: bool,
    glasses_display_id: Option<u32>,
}

/// DisplayService provides a unified API for display detection and management
pub struct DisplayService {
    config: DisplayServiceConfig,
    listener: DisplayListener,
    state: Arc<Mutex<DisplayServiceState>>,
}

impl DisplayService {
    /// Creates a new DisplayService with the given configuration
    ///
    /// # Arguments
    /// - `config` - Configuration with glasses USB vendor and product IDs
    ///
    /// # Returns
    /// - `Ok(DisplayService)` if successful
    /// - `Err(DisplayServiceError)` if initialization fails
    pub fn new(config: DisplayServiceConfig) -> Result<Self, DisplayServiceError> {
        let listener = DisplayListener::new()?;

        Ok(Self {
            config,
            listener,
            state: Arc::new(Mutex::new(DisplayServiceState {
                is_running: false,
                glasses_display_id: None,
            })),
        })
    }

    /// Starts the display service and begins monitoring for displays
    ///
    /// # Returns
    /// - `Ok(())` if started successfully
    /// - `Err(DisplayServiceError)` if already running or start fails
    pub fn start(&mut self) -> Result<(), DisplayServiceError> {
        let mut state = self.state.lock().unwrap();

        if state.is_running {
            return Err(DisplayServiceError::AlreadyRunning);
        }

        // Start the display listener
        self.listener.start()?;

        // Try to find the glasses display
        state.glasses_display_id = self.find_glasses_display();
        state.is_running = true;

        Ok(())
    }

    /// Stops the display service
    ///
    /// # Returns
    /// - `Ok(())` if stopped successfully
    /// - `Err(DisplayServiceError)` if not running
    pub fn stop(&mut self) -> Result<(), DisplayServiceError> {
        let mut state = self.state.lock().unwrap();

        if !state.is_running {
            return Err(DisplayServiceError::NotRunning);
        }

        // Stop the display listener
        self.listener.stop()?;

        state.is_running = false;
        state.glasses_display_id = None;

        Ok(())
    }

    /// Checks if the glasses are currently connected as a display
    ///
    /// # Returns
    /// - `true` if glasses are connected and detected
    /// - `false` otherwise
    pub fn is_glasses_connected(&self) -> bool {
        let state = self.state.lock().unwrap();
        state.glasses_display_id.is_some()
    }

    /// Gets the display ID for the glasses if connected
    ///
    /// # Returns
    /// - `Some(display_id)` if glasses are connected
    /// - `None` if glasses are not connected
    pub fn get_glasses_display(&self) -> Option<u32> {
        let state = self.state.lock().unwrap();
        state.glasses_display_id
    }

    /// Reads display properties for a given display ID
    ///
    /// # Arguments
    /// - `display_id` - The display ID to read properties from
    ///
    /// # Returns
    /// - `Ok(DisplayProperties)` if successful
    /// - `Err(DisplayServiceError)` if properties cannot be read
    pub fn get_display_properties(&self, display_id: u32) -> Result<DisplayProperties, DisplayServiceError> {
        read_display_properties(display_id).map_err(DisplayServiceError::from)
    }

    /// Gets the USB device identifier for the glasses
    ///
    /// # Returns
    /// - `UsbDeviceIdentifier` with vendor and product IDs
    pub fn get_usb_device_id(&self) -> UsbDeviceIdentifier {
        UsbDeviceIdentifier {
            vendor_id: self.config.glasses_vendor_id,
            product_id: self.config.glasses_product_id,
        }
    }

    /// Internal helper to find the glasses display
    fn find_glasses_display(&self) -> Option<u32> {
        let usb_id = self.get_usb_device_id();

        // Try to find the display for the USB device
        match find_display_for_usb_device(&usb_id) {
            Ok(Some(display_id)) => Some(display_id),
            _ => None,
        }
    }
}

impl Drop for DisplayService {
    fn drop(&mut self) {
        // Ensure service is stopped when dropped
        let state = self.state.lock().unwrap();
        if state.is_running {
            drop(state); // Release lock before calling stop
            let _ = self.stop();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_display_service_config() {
        let config = DisplayServiceConfig {
            glasses_vendor_id: 0x3318,
            glasses_product_id: 0x0424,
        };
        assert_eq!(config.glasses_vendor_id, 0x3318);
    }

    #[test]
    fn test_create_service() {
        let config = DisplayServiceConfig {
            glasses_vendor_id: 0x3318,
            glasses_product_id: 0x0424,
        };
        let service = DisplayService::new(config);
        assert!(service.is_ok());
    }

    #[test]
    fn test_service_start_stop() {
        let config = DisplayServiceConfig {
            glasses_vendor_id: 0x3318,
            glasses_product_id: 0x0424,
        };
        let mut service = DisplayService::new(config).unwrap();
        assert!(service.start().is_ok());
        assert!(service.stop().is_ok());
    }

    #[test]
    fn test_usb_device_id() {
        let config = DisplayServiceConfig {
            glasses_vendor_id: 0x3318,
            glasses_product_id: 0x0424,
        };
        let service = DisplayService::new(config).unwrap();
        let usb_id = service.get_usb_device_id();
        assert_eq!(usb_id.vendor_id, 0x3318);
        assert_eq!(usb_id.product_id, 0x0424);
    }
}
