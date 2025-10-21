extern crate hidapi;

mod sensor;

use clap::Parser;
use hidapi::HidApi;
use sensor::{ImuData, SensorPacket, XrealSensorParser};
use serde::Serialize;
use std::f32::consts::PI;
use std::fs::File;
use std::io::Write;

const XREAL_AIR_2_PRO_VID: u16 = 0x3318;
const XREAL_AIR_2_PRO_PID: u16 = 0x0432;

#[derive(Parser, Debug)]
#[command(name = "ar-playground", about = "CLI sensor monitor", version, author)]
struct Cli {
    #[arg(
        long,
        help = "Enable test mode to emit orientation ASCII without hardware"
    )]
    test_mode: bool,

    #[arg(long, help = "Output file path for logging sensor data")]
    output: Option<String>,

    #[arg(long, help = "Output format: csv or json", default_value = "csv")]
    format: String,
}

#[derive(Serialize)]
struct SensorRecord {
    timestamp: u64,
    accel_x: f32,
    accel_y: f32,
    accel_z: f32,
    gyro_x: f32,
    gyro_y: f32,
    gyro_z: f32,
    mag_x: f32,
    mag_y: f32,
    mag_z: f32,
    pitch: f32,
    roll: f32,
}

fn main() {
    let cli = Cli::parse();
    if cli.test_mode {
        // Emit a deterministic orientation visualization in test mode without hardware
        let pitch = 10.0_f32;
        let roll = -5.0_f32;

        println!("IMU Data:");
        println!("  Accelerometer: [{:.3}, {:.3}, {:.3}] g", 0.0, 0.0, 1.0);
        println!(
            "  Gyroscope:     [{:.3}, {:.3}, {:.3}] deg/s",
            0.0, 0.0, 0.0
        );
        println!("  Magnetometer:  [{:.1}, {:.1}, {:.1}]", 0.0, 0.0, 0.0);
        println!("  Timestamp:     {}", 0);

        println!();
        println!("Orientation:");
        println!("  Pitch: {:.1}°", pitch);
        println!("  Roll:  {:.1}°", roll);
        render_ascii_orientation(pitch, roll);
        return;
    }

    println!("Searching for Xreal Air 2 Pro...");

    let api = HidApi::new().unwrap();
    let device_info = api
        .device_list()
        .find(|d| d.vendor_id() == XREAL_AIR_2_PRO_VID && d.product_id() == XREAL_AIR_2_PRO_PID);

    if let Some(device_info) = device_info {
        println!("Found Xreal Air 2 Pro!");
        println!(
            "  VID: {:04x}, PID: {:04x}",
            device_info.vendor_id(),
            device_info.product_id()
        );
        println!("  Serial: {}", device_info.serial_number().unwrap_or(""));
        println!("  Product: {}", device_info.product_string().unwrap_or(""));

        match device_info.open_device(&api) {
            Ok(device) => {
                println!("Successfully opened device. Reading sensor data...");
                println!("Press Ctrl+C to exit\n");

                let parser = XrealSensorParser::new();
                let mut buf = [0u8; 64];

                // Setup logging if output is specified
                let mut csv_writer = if let Some(ref path) = cli.output {
                    if cli.format == "csv" {
                        Some(csv::Writer::from_path(path).expect("Failed to create CSV writer"))
                    } else {
                        None
                    }
                } else {
                    None
                };

                let mut json_file = if let Some(ref path) = cli.output {
                    if cli.format == "json" {
                        Some(File::create(path).expect("Failed to create JSON file"))
                    } else {
                        None
                    }
                } else {
                    None
                };

                loop {
                    match device.read_timeout(&mut buf, 1000) {
                        Ok(res) => {
                            if res > 0 {
                                let packet = parser.parse_packet(&buf[..res]);
                                match packet {
                                    SensorPacket::ImuData(imu) => {
                                        // Clear the terminal for in-place update (ANSI escape code)
                                        print!("\x1B[2J\x1B[1;1H");

                                        println!("IMU Data:");
                                        println!(
                                            "  Accelerometer: [{:.3}, {:.3}, {:.3}] g",
                                            imu.accelerometer.x,
                                            imu.accelerometer.y,
                                            imu.accelerometer.z
                                        );
                                        println!(
                                            "  Gyroscope:     [{:.3}, {:.3}, {:.3}] deg/s",
                                            imu.gyroscope.x, imu.gyroscope.y, imu.gyroscope.z
                                        );
                                        println!(
                                            "  Magnetometer:  [{:.1}, {:.1}, {:.1}]",
                                            imu.magnetometer.x,
                                            imu.magnetometer.y,
                                            imu.magnetometer.z
                                        );
                                        println!("  Timestamp:     {}", imu.timestamp);

                                        // Calculate pitch and roll from accelerometer
                                        let accel = &imu.accelerometer;
                                        let pitch = (-accel.x)
                                            .atan2((accel.y.powi(2) + accel.z.powi(2)).sqrt())
                                            * 180.0
                                            / PI;
                                        let roll = accel.y.atan2(accel.z) * 180.0 / PI;

                                        println!();
                                        println!("Orientation:");
                                        println!("  Pitch: {:.1}°", pitch);
                                        println!("  Roll:  {:.1}°", roll);

                                        // Draw ASCII visualization
                                        render_ascii_orientation(pitch, roll);

                                        println!();

                                        // Log data if output is specified
                                        if cli.output.is_some() {
                                            let record = SensorRecord {
                                                timestamp: imu.timestamp,
                                                accel_x: imu.accelerometer.x,
                                                accel_y: imu.accelerometer.y,
                                                accel_z: imu.accelerometer.z,
                                                gyro_x: imu.gyroscope.x,
                                                gyro_y: imu.gyroscope.y,
                                                gyro_z: imu.gyroscope.z,
                                                mag_x: imu.magnetometer.x,
                                                mag_y: imu.magnetometer.y,
                                                mag_z: imu.magnetometer.z,
                                                pitch,
                                                roll,
                                            };

                                            if let Some(ref mut writer) = csv_writer {
                                                writer
                                                    .serialize(&record)
                                                    .expect("Failed to write CSV record");
                                                writer.flush().expect("Failed to flush CSV");
                                            }

                                            if let Some(ref mut file) = json_file {
                                                let json = serde_json::to_string(&record)
                                                    .expect("Failed to serialize JSON");
                                                writeln!(file, "{}", json)
                                                    .expect("Failed to write JSON");
                                                file.flush().expect("Failed to flush JSON");
                                            }
                                        }
                                    }
                                    SensorPacket::ButtonState(state) => {
                                        println!("Button State:");
                                        println!("  Button Pressed:      {}", state.button_pressed);
                                        println!(
                                            "  Proximity Detected:  {}",
                                            state.proximity_detected
                                        );
                                        println!();
                                    }

                                    // Visualization moved to top-level render_ascii_orientation()
                                    SensorPacket::Unknown => {
                                        print!("Unknown packet [type: 0x{:02x}]: ", buf[0]);
                                        for &byte in &buf[..res.min(16)] {
                                            print!("{:02x} ", byte);
                                        }
                                        println!();
                                    }
                                }
                            }
                        }
                        Err(e) => {
                            eprintln!("Error reading from device: {}", e);
                            break;
                        }
                    }
                }
            }
            Err(e) => {
                eprintln!("Error opening device: {}", e);
            }
        }
    } else {
        println!("Xreal Air 2 Pro not found.");
    }
}

fn render_ascii_orientation(pitch: f32, roll: f32) {
    let grid_width = 9;
    let grid_height = 3;

    let pitch_clamped = pitch.max(-45.0).min(45.0);
    let roll_clamped = roll.max(-45.0).min(45.0);

    let x = ((pitch_clamped + 45.0) / 90.0 * (grid_width as f32 - 1.0)).round() as usize;
    let y = ((roll_clamped + 45.0) / 90.0 * (grid_height as f32 - 1.0)).round() as usize;

    println!("+---------+");
    for row in 0..grid_height {
        print!("|");
        for col in 0..grid_width {
            if col == x && row == y {
                print!("*");
            } else {
                print!(" ");
            }
        }
        println!("|");
    }
    println!("+---------+");
}
