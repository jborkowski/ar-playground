// Display configuration CLI tool for AR glasses
//
// This tool provides command-line control over display settings including
// resolution, refresh rate, brightness, and saved presets.

use ar_playground::display::config::{
    find_glasses_display, get_brightness_device, list_display_modes, set_brightness_device,
    set_display_mode, DisplayConfigError,
};
use ar_playground::display::presets::{
    apply_preset, delete_preset, list_presets, load_preset, save_preset, DisplayPreset,
};
use ar_playground::display::service::{DisplayService, DisplayServiceConfig};
use ar_playground::window_manager::{
    auto_move_app_to_display, auto_move_app_to_glasses, check_accessibility_permissions,
    enumerate_windows, AppIdentifier,
};
use clap::{Parser, Subcommand};
use std::process;

#[derive(Parser, Debug)]
#[command(
    name = "ar-display",
    about = "Display configuration utility for AR glasses",
    version,
    author
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// List all available display modes for the glasses
    ListModes {
        /// Display ID (auto-detect if not specified)
        #[arg(long)]
        display_id: Option<u32>,
    },

    /// Set display resolution and refresh rate
    SetMode {
        /// Display ID (auto-detect if not specified)
        #[arg(long)]
        display_id: Option<u32>,

        /// Width in pixels
        width: u32,

        /// Height in pixels
        height: u32,

        /// Refresh rate in Hz (0 for any/default)
        #[arg(default_value = "0.0")]
        refresh_rate: f64,
    },

    /// Set display brightness
    SetBrightness {
        /// USB Vendor ID (hexadecimal, e.g., 0x0486)
        #[arg(long, value_parser = parse_hex_u16)]
        vendor_id: u16,

        /// USB Product ID (hexadecimal, e.g., 0x3820)
        #[arg(long, value_parser = parse_hex_u16)]
        product_id: u16,

        /// Brightness level (0-100)
        brightness: u8,

        /// HID Report ID for brightness
        #[arg(long, default_value = "16", value_parser = parse_hex_u8)]
        report_id: u8,
    },

    /// Get current brightness level
    GetBrightness {
        /// USB Vendor ID (hexadecimal, e.g., 0x0486)
        #[arg(long, value_parser = parse_hex_u16)]
        vendor_id: u16,

        /// USB Product ID (hexadecimal, e.g., 0x3820)
        #[arg(long, value_parser = parse_hex_u16)]
        product_id: u16,

        /// HID Report ID for brightness
        #[arg(long, default_value = "16", value_parser = parse_hex_u8)]
        report_id: u8,
    },

    /// Preset management commands
    #[command(subcommand)]
    Preset(PresetCommands),

    /// Window management commands
    #[command(subcommand)]
    Window(WindowCommands),
}

#[derive(Subcommand, Debug)]
enum PresetCommands {
    /// Save current display configuration as a preset
    Save {
        /// Preset name
        name: String,

        /// Display ID (auto-detect if not specified)
        #[arg(long)]
        display_id: Option<u32>,

        /// Width in pixels
        #[arg(long)]
        width: u32,

        /// Height in pixels
        #[arg(long)]
        height: u32,

        /// Refresh rate in Hz
        #[arg(long)]
        refresh_rate: f64,

        /// Brightness level (0-100)
        #[arg(long)]
        brightness: u8,

        /// Optional color profile name
        #[arg(long)]
        color_profile: Option<String>,
    },

    /// Load and apply a saved preset
    Load {
        /// Preset name
        name: String,

        /// Display ID (auto-detect if not specified)
        #[arg(long)]
        display_id: Option<u32>,

        /// USB Vendor ID for brightness control (hexadecimal)
        #[arg(long, value_parser = parse_hex_u16)]
        vendor_id: Option<u16>,

        /// USB Product ID for brightness control (hexadecimal)
        #[arg(long, value_parser = parse_hex_u16)]
        product_id: Option<u16>,

        /// HID Report ID for brightness
        #[arg(long, value_parser = parse_hex_u8)]
        report_id: Option<u8>,
    },

    /// List all saved presets
    List,

    /// Show details of a specific preset
    Show {
        /// Preset name
        name: String,
    },

    /// Delete a saved preset
    Delete {
        /// Preset name
        name: String,
    },
}

#[derive(Subcommand, Debug)]
enum WindowCommands {
    /// List all windows with their details
    List,

    /// Move an application to the glasses display
    MoveToGlasses {
        /// Application bundle ID (e.g., com.apple.Safari)
        bundle_id: String,

        /// Glasses USB Vendor ID (default: 0x3318 for Xreal)
        #[arg(long, default_value = "0x3318", value_parser = parse_hex_u16)]
        vendor_id: u16,

        /// Glasses USB Product ID (default: 0x0424 for Xreal Air 2 Pro)
        #[arg(long, default_value = "0x0424", value_parser = parse_hex_u16)]
        product_id: u16,
    },

    /// Move an application to a specific display
    MoveToDisplay {
        /// Application bundle ID (e.g., com.apple.Safari)
        bundle_id: String,

        /// Target display ID
        display_id: u32,
    },

    /// Check accessibility permissions
    CheckPermissions,
}

// Parse hexadecimal u16 (e.g., "0x0486" or "0486")
fn parse_hex_u16(s: &str) -> Result<u16, String> {
    let s = s.trim_start_matches("0x").trim_start_matches("0X");
    u16::from_str_radix(s, 16).map_err(|e| format!("Invalid hex value: {}", e))
}

// Parse hexadecimal u8 (e.g., "0x10" or "10")
fn parse_hex_u8(s: &str) -> Result<u8, String> {
    let s = s.trim_start_matches("0x").trim_start_matches("0X");
    u8::from_str_radix(s, 16).map_err(|e| format!("Invalid hex value: {}", e))
}

fn main() {
    let cli = Cli::parse();

    let result = match cli.command {
        Commands::ListModes { display_id } => handle_list_modes(display_id),
        Commands::SetMode {
            display_id,
            width,
            height,
            refresh_rate,
        } => handle_set_mode(display_id, width, height, refresh_rate),
        Commands::SetBrightness {
            vendor_id,
            product_id,
            brightness,
            report_id,
        } => handle_set_brightness(vendor_id, product_id, brightness, report_id),
        Commands::GetBrightness {
            vendor_id,
            product_id,
            report_id,
        } => handle_get_brightness(vendor_id, product_id, report_id),
        Commands::Preset(preset_cmd) => handle_preset_command(preset_cmd),
        Commands::Window(window_cmd) => handle_window_command(window_cmd),
    };

    if let Err(e) = result {
        eprintln!("Error: {}", e);
        process::exit(1);
    }
}

fn handle_list_modes(display_id: Option<u32>) -> Result<(), Box<dyn std::error::Error>> {
    let id = match display_id {
        Some(id) => id,
        None => {
            println!("Auto-detecting glasses display...");
            find_glasses_display()?
                .ok_or_else(|| DisplayConfigError::InvalidDisplay("No external display found. Make sure glasses are connected.".to_string()))?
        }
    };

    println!("Display ID: {}", id);
    println!("\nAvailable display modes:");
    println!("{:<10} {:<10} {:<15} {:<20}", "Width", "Height", "Refresh Rate", "Pixel Encoding");
    println!("{}", "-".repeat(60));

    let modes = list_display_modes(id)?;
    for mode in modes {
        println!(
            "{:<10} {:<10} {:<15.2} {:<20}",
            mode.width, mode.height, mode.refresh_rate, mode.pixel_encoding
        );
    }

    Ok(())
}

fn handle_set_mode(
    display_id: Option<u32>,
    width: u32,
    height: u32,
    refresh_rate: f64,
) -> Result<(), Box<dyn std::error::Error>> {
    let id = match display_id {
        Some(id) => id,
        None => find_glasses_display()?
            .ok_or_else(|| DisplayConfigError::InvalidDisplay("No external display found".to_string()))?,
    };

    println!(
        "Setting display mode to {}x{} @ {}Hz...",
        width, height, refresh_rate
    );
    set_display_mode(id, width, height, refresh_rate)?;
    println!("Display mode set successfully!");

    Ok(())
}

fn handle_set_brightness(
    vendor_id: u16,
    product_id: u16,
    brightness: u8,
    report_id: u8,
) -> Result<(), Box<dyn std::error::Error>> {
    println!(
        "Setting brightness to {}% (device {:04x}:{:04x}, report 0x{:02x})...",
        brightness, vendor_id, product_id, report_id
    );
    set_brightness_device(vendor_id, product_id, brightness, report_id)?;
    println!("Brightness set successfully!");

    Ok(())
}

fn handle_get_brightness(
    vendor_id: u16,
    product_id: u16,
    report_id: u8,
) -> Result<(), Box<dyn std::error::Error>> {
    let brightness = get_brightness_device(vendor_id, product_id, report_id)?;
    println!("Current brightness: {}%", brightness);

    Ok(())
}

fn handle_preset_command(cmd: PresetCommands) -> Result<(), Box<dyn std::error::Error>> {
    match cmd {
        PresetCommands::Save {
            name,
            width,
            height,
            refresh_rate,
            brightness,
            color_profile,
            display_id: _,
        } => {
            let preset = DisplayPreset {
                width,
                height,
                refresh_rate,
                brightness,
                color_profile,
            };

            println!("Saving preset '{}'...", name);
            save_preset(&name, &preset)?;
            println!("Preset saved successfully!");
            Ok(())
        }

        PresetCommands::Load {
            name,
            display_id,
            vendor_id,
            product_id,
            report_id,
        } => {
            println!("Loading preset '{}'...", name);
            let preset = load_preset(&name)?;

            let id = match display_id {
                Some(id) => id,
                None => find_glasses_display()?
                    .ok_or_else(|| DisplayConfigError::InvalidDisplay("No external display found".to_string()))?,
            };

            println!(
                "Applying: {}x{} @ {}Hz, brightness {}%",
                preset.width, preset.height, preset.refresh_rate, preset.brightness
            );

            apply_preset(&name, id, vendor_id, product_id, report_id)?;
            println!("Preset applied successfully!");
            Ok(())
        }

        PresetCommands::List => {
            let presets = list_presets()?;
            if presets.is_empty() {
                println!("No presets saved.");
            } else {
                println!("Saved presets:");
                for name in presets {
                    println!("  - {}", name);
                }
            }
            Ok(())
        }

        PresetCommands::Show { name } => {
            let preset = load_preset(&name)?;
            println!("Preset: {}", name);
            println!("  Resolution: {}x{}", preset.width, preset.height);
            println!("  Refresh Rate: {} Hz", preset.refresh_rate);
            println!("  Brightness: {}%", preset.brightness);
            if let Some(profile) = &preset.color_profile {
                println!("  Color Profile: {}", profile);
            }
            Ok(())
        }

        PresetCommands::Delete { name } => {
            println!("Deleting preset '{}'...", name);
            delete_preset(&name)?;
            println!("Preset deleted successfully!");
            Ok(())
        }
    }
}

fn handle_window_command(cmd: WindowCommands) -> Result<(), Box<dyn std::error::Error>> {
    match cmd {
        WindowCommands::List => {
            println!("Enumerating windows...\n");
            let windows = enumerate_windows()?;

            if windows.is_empty() {
                println!("No windows found.");
                return Ok(());
            }

            println!("{:<8} {:<8} {:<40} {:<30}", "Win ID", "PID", "Bundle ID", "Title");
            println!("{}", "-".repeat(100));

            for window in &windows {
                let bundle_id = window.bundle_id.as_ref().map(|s| s.as_str()).unwrap_or("N/A");
                let title = if window.title.is_empty() {
                    "<no title>"
                } else {
                    &window.title
                };

                println!(
                    "{:<8} {:<8} {:<40} {:<30}",
                    window.id,
                    window.pid,
                    if bundle_id.len() > 40 {
                        format!("{}...", &bundle_id[..37])
                    } else {
                        bundle_id.to_string()
                    },
                    if title.len() > 30 {
                        format!("{}...", &title[..27])
                    } else {
                        title.to_string()
                    }
                );
            }

            println!("\nTotal windows: {}", windows.len());
            Ok(())
        }

        WindowCommands::MoveToGlasses {
            bundle_id,
            vendor_id,
            product_id,
        } => {
            if !check_accessibility_permissions() {
                eprintln!("Error: Accessibility permissions are required.");
                eprintln!("Please grant accessibility permissions to this application in System Preferences > Privacy & Security > Accessibility");
                process::exit(1);
            }

            println!("Creating DisplayService...");
            let config = DisplayServiceConfig {
                glasses_vendor_id: vendor_id,
                glasses_product_id: product_id,
            };

            let mut service = DisplayService::new(config)?;
            service.start()?;

            if !service.is_glasses_connected() {
                eprintln!("Error: Glasses display not detected.");
                eprintln!("Make sure the glasses are connected via USB-C.");
                service.stop()?;
                process::exit(1);
            }

            let app_id = AppIdentifier::new(bundle_id.clone());
            println!("Moving windows for '{}' to glasses display...", bundle_id);

            let result = auto_move_app_to_glasses(&app_id, &service)?;

            service.stop()?;

            if result.windows_moved > 0 {
                println!("Successfully moved {} window(s)!", result.windows_moved);
            } else {
                println!("No windows were moved.");
            }

            if result.windows_failed > 0 {
                println!("Warning: Failed to move {} window(s)", result.windows_failed);
            }

            Ok(())
        }

        WindowCommands::MoveToDisplay {
            bundle_id,
            display_id,
        } => {
            if !check_accessibility_permissions() {
                eprintln!("Error: Accessibility permissions are required.");
                eprintln!("Please grant accessibility permissions to this application in System Preferences > Privacy & Security > Accessibility");
                process::exit(1);
            }

            let app_id = AppIdentifier::new(bundle_id.clone());
            println!(
                "Moving windows for '{}' to display {}...",
                bundle_id, display_id
            );

            let result = auto_move_app_to_display(&app_id, display_id)?;

            if result.windows_moved > 0 {
                println!("Successfully moved {} window(s)!", result.windows_moved);
            } else {
                println!("No windows were moved.");
            }

            if result.windows_failed > 0 {
                println!("Warning: Failed to move {} window(s)", result.windows_failed);
            }

            Ok(())
        }

        WindowCommands::CheckPermissions => {
            if check_accessibility_permissions() {
                println!("Accessibility permissions: GRANTED");
                Ok(())
            } else {
                eprintln!("Accessibility permissions: NOT GRANTED");
                eprintln!("\nTo grant permissions:");
                eprintln!("1. Open System Preferences");
                eprintln!("2. Go to Privacy & Security > Accessibility");
                eprintln!("3. Add this application to the list");
                process::exit(1);
            }
        }
    }
}
