// Include the generated bindings
#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]

include!(concat!(env!("OUT_DIR"), "/bindings.rs"));

use clap::Parser;
use crossterm::{
    cursor, execute,
    style::{Color, Print, ResetColor, SetForegroundColor},
    terminal::{Clear, ClearType},
};
use serde::Serialize;
use std::fs::File;
use std::io::{stdout, Write};
use std::mem::MaybeUninit;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

#[derive(Parser, Debug)]
#[command(name = "ar-playground", about = "CLI sensor monitor for Xreal Air 2 Pro using xrealmacdriver", version, author)]
struct Cli {
    #[arg(long, help = "Enable debug mode")]
    debug: bool,

    #[arg(long, help = "Enable test mode (simulated data)")]
    test_mode: bool,

    #[arg(long, help = "Number of samples to collect (0 = infinite)", default_value = "100")]
    samples: u32,

    #[arg(long, help = "Polling interval in milliseconds", default_value = "10")]
    interval: u64,

    #[arg(
        long,
        short = 'o',
        help = "Output file path for logging (e.g., data.csv or data.json)"
    )]
    output: Option<String>,

    #[arg(
        long,
        short = 'f',
        help = "Output format: csv or json",
        default_value = "csv"
    )]
    format: String,

    #[arg(
        long,
        help = "Enable ASCII visualization of orientation"
    )]
    viz: bool,
}

#[derive(Debug, Clone, Serialize)]
struct SensorData {
    timestamp: u64,
    roll_deg: f32,
    pitch_deg: f32,
    yaw_deg: f32,
    quat_w: f32,
    quat_x: f32,
    quat_y: f32,
    quat_z: f32,
}

// Global state for sharing data between callback and main thread
struct AppState {
    latest_data: Option<SensorData>,
    sample_count: u32,
    csv_writer: Option<csv::Writer<File>>,
    json_file: Option<File>,
}

impl AppState {
    fn new() -> Self {
        Self {
            latest_data: None,
            sample_count: 0,
            csv_writer: None,
            json_file: None,
        }
    }

    fn log_data(&mut self, data: &SensorData) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(ref mut writer) = self.csv_writer {
            writer.serialize(data)?;
            writer.flush()?;
        }

        if let Some(ref mut file) = self.json_file {
            let json_line = serde_json::to_string(data)?;
            writeln!(file, "{}", json_line)?;
            file.flush()?;
        }

        Ok(())
    }
}

// Global app state wrapped in Arc<Mutex<>> for thread-safe access
static mut APP_STATE: Option<Arc<Mutex<AppState>>> = None;

// Callback function for IMU events
extern "C" fn imu_event_callback(
    timestamp: u64,
    _event: device_imu_event_type,
    ahrs: *const device_imu_ahrs_type,
) {
    if ahrs.is_null() {
        return;
    }

    unsafe {
        // Get orientation as quaternion
        let quat = device_imu_get_orientation(ahrs);

        // Convert to Euler angles for easier visualization
        let euler = device_imu_get_euler(quat);

        let data = SensorData {
            timestamp,
            roll_deg: euler.roll.to_degrees(),
            pitch_deg: euler.pitch.to_degrees(),
            yaw_deg: euler.yaw.to_degrees(),
            quat_w: quat.w,
            quat_x: quat.x,
            quat_y: quat.y,
            quat_z: quat.z,
        };

        // Update global state
        if let Some(ref state) = APP_STATE {
            if let Ok(mut app_state) = state.lock() {
                app_state.latest_data = Some(data.clone());
                app_state.sample_count += 1;

                // Log to file if configured
                if let Err(e) = app_state.log_data(&data) {
                    eprintln!("Error logging data: {}", e);
                }
            }
        }
    }
}

fn render_ascii_orientation(roll: f32, pitch: f32) -> String {
    let mut output = String::new();

    // Normalize angles to -180 to 180 range
    let roll = roll.rem_euclid(360.0) - 180.0;
    let pitch = pitch.rem_euclid(360.0) - 180.0;

    // Create a 7x15 ASCII visualization
    let width = 15;
    let height = 7;
    let center_x = width / 2;
    let center_y = height / 2;

    // Calculate pointer position based on roll and pitch
    let roll_offset = ((roll / 90.0) * (center_x as f32)).round() as i32;
    let pitch_offset = ((pitch / 90.0) * (center_y as f32)).round() as i32;

    let pointer_x = (center_x as i32 + roll_offset).clamp(0, width as i32 - 1) as usize;
    let pointer_y = (center_y as i32 - pitch_offset).clamp(0, height as i32 - 1) as usize;  // Inverted for natural feel

    output.push_str("  ┌───────────────┐\n");
    for y in 0..height {
        output.push_str("  │");
        for x in 0..width {
            if x == pointer_x && y == pointer_y {
                output.push('●');  // Pointer
            } else if x == center_x && y == center_y {
                output.push('+');  // Center
            } else if x == center_x || y == center_y {
                output.push('·');  // Cross-hairs
            } else {
                output.push(' ');
            }
        }
        output.push_str("│\n");
    }
    output.push_str("  └───────────────┘\n");
    output.push_str(&format!("   Roll: {:>6.1}°  Pitch: {:>6.1}°", roll, pitch));

    output
}

fn display_sensor_data(data: &SensorData, show_viz: bool) -> std::io::Result<()> {
    let mut stdout = stdout();

    // Clear screen and move cursor to top
    execute!(
        stdout,
        Clear(ClearType::All),
        cursor::MoveTo(0, 0)
    )?;

    // Header
    execute!(
        stdout,
        SetForegroundColor(Color::Cyan),
        Print("╔══════════════════════════════════════════════════════════╗\n"),
        Print("║      Xreal Air 2 Pro - Real-time Sensor Monitor        ║\n"),
        Print("╚══════════════════════════════════════════════════════════╝\n"),
        ResetColor,
        Print("\n")
    )?;

    // Timestamp
    execute!(
        stdout,
        SetForegroundColor(Color::DarkGrey),
        Print(format!("  Timestamp: {}\n", data.timestamp)),
        ResetColor,
        Print("\n")
    )?;

    // Euler Angles (degrees)
    execute!(
        stdout,
        SetForegroundColor(Color::Green),
        Print("  Euler Angles (degrees):\n"),
        ResetColor,
        Print(format!("    Roll:  {:>8.2}°\n", data.roll_deg)),
        Print(format!("    Pitch: {:>8.2}°\n", data.pitch_deg)),
        Print(format!("    Yaw:   {:>8.2}°\n", data.yaw_deg)),
        Print("\n")
    )?;

    // Quaternion
    execute!(
        stdout,
        SetForegroundColor(Color::Yellow),
        Print("  Quaternion:\n"),
        ResetColor,
        Print(format!("    w: {:>7.4}\n", data.quat_w)),
        Print(format!("    x: {:>7.4}\n", data.quat_x)),
        Print(format!("    y: {:>7.4}\n", data.quat_y)),
        Print(format!("    z: {:>7.4}\n", data.quat_z)),
        Print("\n")
    )?;

    // ASCII Visualization
    if show_viz {
        execute!(
            stdout,
            SetForegroundColor(Color::Magenta),
            Print("  Orientation Visualization:\n"),
            ResetColor,
            Print(render_ascii_orientation(data.roll_deg, data.pitch_deg)),
            Print("\n\n")
        )?;
    }

    // Footer
    execute!(
        stdout,
        SetForegroundColor(Color::DarkGrey),
        Print("  Press Ctrl+C to stop\n"),
        ResetColor
    )?;

    stdout.flush()?;
    Ok(())
}

fn main() {
    let cli = Cli::parse();

    if cli.test_mode {
        println!("Running in TEST MODE - no actual device connection");
        println!("This would normally connect to Xreal Air 2 Pro glasses");
        return;
    }

    // Initialize app state
    let mut app_state = AppState::new();

    // Setup output file if specified
    if let Some(ref output_path) = cli.output {
        match cli.format.as_str() {
            "csv" => {
                match csv::Writer::from_path(output_path) {
                    Ok(writer) => {
                        app_state.csv_writer = Some(writer);
                        println!("✓ Logging to CSV: {}", output_path);
                    }
                    Err(e) => {
                        eprintln!("❌ Failed to create CSV file: {}", e);
                        std::process::exit(1);
                    }
                }
            }
            "json" => {
                match File::create(output_path) {
                    Ok(file) => {
                        app_state.json_file = Some(file);
                        println!("✓ Logging to JSON: {}", output_path);
                    }
                    Err(e) => {
                        eprintln!("❌ Failed to create JSON file: {}", e);
                        std::process::exit(1);
                    }
                }
            }
            _ => {
                eprintln!("❌ Unsupported format: {}. Use 'csv' or 'json'", cli.format);
                std::process::exit(1);
            }
        }
        println!();
    }

    // Share app state globally
    unsafe {
        APP_STATE = Some(Arc::new(Mutex::new(app_state)));
    }

    println!("╔══════════════════════════════════════════════════════════╗");
    println!("║  Xreal Air 2 Pro Monitor (using xrealmacdriver C lib)  ║");
    println!("╚══════════════════════════════════════════════════════════╝");
    println!();

    unsafe {
        // Initialize device subsystem
        println!("[1/3] Initializing device subsystem...");
        if !device_init() {
            eprintln!("❌ Failed to initialize device subsystem");
            eprintln!("   Make sure:");
            eprintln!("   - Xreal Air 2 Pro glasses are connected via USB-C");
            eprintln!("   - You have the necessary permissions (may need sudo)");
            std::process::exit(1);
        }
        println!("✓ Device subsystem initialized");

        // Initialize IMU device structure
        println!("[2/3] Opening IMU device...");
        let mut imu_device: MaybeUninit<device_imu_type> = MaybeUninit::zeroed();
        let imu_device_ptr = imu_device.as_mut_ptr();

        // Open IMU with callback
        let error = device_imu_open(imu_device_ptr, Some(imu_event_callback));

        if error != device_imu_error_t_DEVICE_IMU_ERROR_NO_ERROR {
            eprintln!("❌ Failed to open IMU device (error code: {:?})", error);
            device_exit();
            std::process::exit(1);
        }
        println!("✓ IMU device opened successfully");

        // Start reading data
        println!("[3/3] Starting sensor data acquisition...");
        println!();
        thread::sleep(Duration::from_millis(500));

        let max_samples = cli.samples;
        let interval_ms = cli.interval;
        let show_viz = cli.viz;

        loop {
            // Read IMU data (timeout in milliseconds)
            let read_error = device_imu_read(imu_device_ptr, interval_ms as i32);

            match read_error {
                device_imu_error_t_DEVICE_IMU_ERROR_NO_ERROR => {
                    // Display latest data
                    if let Some(ref state) = APP_STATE {
                        if let Ok(app_state) = state.lock() {
                            if let Some(ref data) = app_state.latest_data {
                                if let Err(e) = display_sensor_data(data, show_viz) {
                                    if cli.debug {
                                        eprintln!("Display error: {}", e);
                                    }
                                }
                            }

                            if max_samples > 0 && app_state.sample_count >= max_samples {
                                println!();
                                println!("✓ Collected {} samples, stopping...", app_state.sample_count);
                                break;
                            }
                        }
                    }
                }
                device_imu_error_t_DEVICE_IMU_ERROR_UNPLUGGED => {
                    eprintln!();
                    eprintln!("❌ Device unplugged!");
                    break;
                }
                _ => {
                    if cli.debug {
                        eprintln!("Warning: IMU read error: {:?}", read_error);
                    }
                }
            }

            // Small delay between reads
            thread::sleep(Duration::from_millis(interval_ms));
        }

        // Cleanup
        println!();
        println!("Cleaning up...");
        device_imu_close(imu_device_ptr);
        device_exit();
        println!("✓ Shutdown complete");
    }
}
