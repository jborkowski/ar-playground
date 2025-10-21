extern crate hidapi;

mod sensor;

use hidapi::HidApi;
use sensor::{SensorPacket, XrealSensorParser};

const XREAL_AIR_2_PRO_VID: u16 = 0x3318;
const XREAL_AIR_2_PRO_PID: u16 = 0x0432;

fn main() {
    println!("Searching for Xreal Air 2 Pro...");

    let api = HidApi::new().unwrap();
    let device_info = api.device_list().find(|d| {
        d.vendor_id() == XREAL_AIR_2_PRO_VID && d.product_id() == XREAL_AIR_2_PRO_PID
    });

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
                                        println!("IMU Data:");
                                        println!("  Accelerometer: [{:.3}, {:.3}, {:.3}] g",
                                            imu.accelerometer.x,
                                            imu.accelerometer.y,
                                            imu.accelerometer.z
                                        );
                                        println!("  Gyroscope:     [{:.3}, {:.3}, {:.3}] deg/s",
                                            imu.gyroscope.x,
                                            imu.gyroscope.y,
                                            imu.gyroscope.z
                                        );
                                        println!("  Magnetometer:  [{:.1}, {:.1}, {:.1}]",
                                            imu.magnetometer.x,
                                            imu.magnetometer.y,
                                            imu.magnetometer.z
                                        );
                                        println!("  Timestamp:     {}", imu.timestamp);
                                        println!();
                                    }
                                    SensorPacket::ButtonState(state) => {
                                        println!("Button State:");
                                        println!("  Button Pressed:      {}", state.button_pressed);
                                        println!("  Proximity Detected:  {}", state.proximity_detected);
                                        println!();
                                    }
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
