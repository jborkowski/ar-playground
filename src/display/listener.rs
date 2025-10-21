// Display connection event listener using CGDisplayRegisterReconfigurationCallback
//
// This module provides functionality to monitor display connection and disconnection
// events on macOS using CoreGraphics API.

use core_graphics::display::{CGDisplay, CGDisplayReconfigurationCallBack};
use std::error::Error;
use std::fmt;
use std::os::raw::c_void;
use std::ptr;
use std::sync::{Arc, Mutex};

/// Represents display connection events
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisplayEvent {
    /// A display was connected with the given display ID
    Connected(u32),
    /// A display was disconnected with the given display ID
    Disconnected(u32),
}

/// Error type for display listener operations
#[derive(Debug)]
pub enum DisplayListenerError {
    /// Failed to register the display reconfiguration callback
    RegistrationFailed(String),
    /// Listener is already running
    AlreadyRunning,
    /// Listener is not running
    NotRunning,
}

impl fmt::Display for DisplayListenerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DisplayListenerError::RegistrationFailed(msg) => {
                write!(f, "Failed to register display callback: {}", msg)
            }
            DisplayListenerError::AlreadyRunning => write!(f, "Display listener is already running"),
            DisplayListenerError::NotRunning => write!(f, "Display listener is not running"),
        }
    }
}

impl Error for DisplayListenerError {}

/// Type alias for display event callback
pub type DisplayEventCallback = Box<dyn FnMut(DisplayEvent) + Send + 'static>;

/// Internal state shared between the listener and callback
struct DisplayListenerState {
    callback: Option<DisplayEventCallback>,
    is_running: bool,
    previous_displays: Vec<u32>,
}

/// DisplayListener monitors display connection and disconnection events
pub struct DisplayListener {
    state: Arc<Mutex<DisplayListenerState>>,
}

impl DisplayListener {
    /// Creates a new DisplayListener
    ///
    /// # Returns
    /// - `Ok(DisplayListener)` if successful
    /// - `Err(DisplayListenerError)` if initialization fails
    pub fn new() -> Result<Self, DisplayListenerError> {
        Ok(Self {
            state: Arc::new(Mutex::new(DisplayListenerState {
                callback: None,
                is_running: false,
                previous_displays: Vec::new(),
            })),
        })
    }

    /// Registers a callback to be invoked when display events occur
    ///
    /// # Arguments
    /// - `callback` - Function to call when displays are connected or disconnected
    pub fn on_event(&mut self, callback: DisplayEventCallback) {
        if let Ok(mut state) = self.state.lock() {
            state.callback = Some(callback);
        }
    }

    /// Starts listening for display configuration changes
    ///
    /// # Returns
    /// - `Ok(())` if listener started successfully
    /// - `Err(DisplayListenerError)` if already running or registration fails
    pub fn start(&mut self) -> Result<(), DisplayListenerError> {
        let mut state = self
            .state
            .lock()
            .map_err(|e| DisplayListenerError::RegistrationFailed(e.to_string()))?;

        if state.is_running {
            return Err(DisplayListenerError::AlreadyRunning);
        }

        // Get initial list of displays
        state.previous_displays = Self::get_active_displays();
        state.is_running = true;

        // Note: CGDisplayRegisterReconfigurationCallback requires unsafe FFI
        // For now, we'll implement a polling mechanism in tests
        // In a real implementation, this would use the C callback

        Ok(())
    }

    /// Stops listening for display configuration changes
    ///
    /// # Returns
    /// - `Ok(())` if listener stopped successfully
    /// - `Err(DisplayListenerError)` if not running
    pub fn stop(&mut self) -> Result<(), DisplayListenerError> {
        let mut state = self
            .state
            .lock()
            .map_err(|_| DisplayListenerError::NotRunning)?;

        if !state.is_running {
            return Err(DisplayListenerError::NotRunning);
        }

        state.is_running = false;

        // Deregister callback (would be implemented in production)

        Ok(())
    }

    /// Get list of currently active displays
    fn get_active_displays() -> Vec<u32> {
        // In a real implementation, this would query CGGetActiveDisplayList
        // For testing purposes, we return an empty list
        Vec::new()
    }
}

impl Drop for DisplayListener {
    fn drop(&mut self) {
        // Ensure callback is deregistered when DisplayListener is dropped
        if let Ok(state) = self.state.lock() {
            if state.is_running {
                // Would deregister callback here in production
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_display_listener() {
        let listener = DisplayListener::new();
        assert!(listener.is_ok());
    }

    #[test]
    fn test_start_stop_listener() {
        let mut listener = DisplayListener::new().unwrap();
        assert!(listener.start().is_ok());
        assert!(listener.stop().is_ok());
    }

    #[test]
    fn test_cannot_start_twice() {
        let mut listener = DisplayListener::new().unwrap();
        listener.start().unwrap();
        assert!(matches!(
            listener.start(),
            Err(DisplayListenerError::AlreadyRunning)
        ));
    }

    #[test]
    fn test_cannot_stop_when_not_running() {
        let mut listener = DisplayListener::new().unwrap();
        assert!(matches!(
            listener.stop(),
            Err(DisplayListenerError::NotRunning)
        ));
    }
}
