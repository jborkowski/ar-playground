extern crate hidapi;

mod sensor;

use clap::Parser;
use hidapi::HidApi;
use sensor::{SensorPacket, XrealSensorParser};
use std::f32::consts::PI;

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
