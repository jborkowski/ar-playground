// Test binary for virtual display creation prototype
//
// This binary creates a virtual display using private CoreGraphics APIs,
// verifies it appears in the system, and then cleanly destroys it.

use ar_playground::display::virtual_display::{VirtualDisplay, VirtualDisplayConfig};
use core_graphics::display::{CGDisplay, CGDirectDisplayID};
use std::thread;
use std::time::Duration;

fn main() {
    println!("=== Virtual Display Creation Test ===\n");

    // Get list of displays before creating virtual display
    println!("Displays before virtual display creation:");
    list_displays();
    println!();

    // Create virtual display with 1920x1080 resolution
    println!("Creating virtual display (1920x1080)...");
    let config = VirtualDisplayConfig::new(1920, 1080)
        .with_name("Test Virtual Display")
        .with_serial("TEST001");

    let virtual_display = match VirtualDisplay::create(config) {
        Ok(display) => {
            println!("✓ Virtual display created successfully!");
            println!("  Display ID: {}", display.display_id());
            display
        }
        Err(e) => {
            eprintln!("✗ Failed to create virtual display: {}", e);
            eprintln!("\nPossible reasons:");
            eprintln!("  - macOS version too old (requires macOS 10.15+)");
            eprintln!("  - Insufficient permissions");
            eprintln!("  - Private API not available");
            std::process::exit(1);
        }
    };

    let display_id = virtual_display.display_id();
    println!();

    // Verify the display appears in the system
    println!("Displays after virtual display creation:");
    list_displays();
    println!();

    // Check if our virtual display is in the list
    println!("Verifying virtual display is enumerable...");
    if is_display_active(display_id) {
        println!("✓ Virtual display ID {} is active and enumerable", display_id);
    } else {
        println!("✗ Warning: Virtual display ID {} not found in active displays", display_id);
    }
    println!();

    // Get display properties
    println!("Virtual display properties:");
    if let Some(bounds) = get_display_bounds(display_id) {
        println!("  Bounds: {}x{} at ({}, {})",
            bounds.width, bounds.height, bounds.x, bounds.y);
    }
    if let Some((width, height)) = get_display_size_mm(display_id) {
        println!("  Physical size: {}mm x {}mm", width, height);
    }
    println!();

    // Keep the display alive for a few seconds
    println!("Keeping virtual display alive for 5 seconds...");
    println!("(Check System Preferences > Displays to see it)");
    for i in 1..=5 {
        print!("  {}...", i);
        std::io::Write::flush(&mut std::io::stdout()).ok();
        thread::sleep(Duration::from_secs(1));
        println!();
    }

    println!("\nDestroying virtual display...");
    drop(virtual_display);
    println!("✓ Virtual display destroyed");
    println!();

    // Verify cleanup
    println!("Displays after virtual display destruction:");
    list_displays();
    println!();

    if !is_display_active(display_id) {
        println!("✓ Virtual display successfully removed from system");
    } else {
        println!("✗ Warning: Virtual display still appears in system");
    }

    println!("\n=== Test Complete ===");
}

/// List all active displays in the system
fn list_displays() {
    match CGDisplay::active_displays() {
        Ok(displays) => {
            println!("  Active displays: {} total", displays.len());
            for (idx, display_id) in displays.iter().enumerate() {
                let is_main = CGDisplay::main().id == *display_id;
                let main_marker = if is_main { " (main)" } else { "" };

                if let Some(bounds) = get_display_bounds(*display_id) {
                    println!("    [{idx}] Display {display_id}{main_marker}: {}x{}",
                        bounds.width, bounds.height);
                } else {
                    println!("    [{idx}] Display {display_id}{main_marker}");
                }
            }
        }
        Err(e) => {
            eprintln!("  Failed to get active displays: {:?}", e);
        }
    }
}

/// Check if a display ID is currently active
fn is_display_active(display_id: CGDirectDisplayID) -> bool {
    CGDisplay::active_displays()
        .map(|displays| displays.contains(&display_id))
        .unwrap_or(false)
}

/// Get display bounds (width, height, position)
fn get_display_bounds(display_id: CGDirectDisplayID) -> Option<DisplayBounds> {
    let display = CGDisplay::new(display_id);
    let bounds = display.bounds();

    Some(DisplayBounds {
        x: bounds.origin.x as i32,
        y: bounds.origin.y as i32,
        width: bounds.size.width as u32,
        height: bounds.size.height as u32,
    })
}

/// Get display physical size in millimeters
fn get_display_size_mm(display_id: CGDirectDisplayID) -> Option<(u32, u32)> {
    let display = CGDisplay::new(display_id);
    let size = display.screen_size();

    if size.width > 0.0 && size.height > 0.0 {
        Some((size.width as u32, size.height as u32))
    } else {
        None
    }
}

#[derive(Debug)]
struct DisplayBounds {
    x: i32,
    y: i32,
    width: u32,
    height: u32,
}
