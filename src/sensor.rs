use byteorder::{ByteOrder, LittleEndian};
use nalgebra::Vector3;

#[derive(Debug, Clone, Copy)]
pub struct ImuData {
    pub accelerometer: Vector3<f32>,
    pub gyroscope: Vector3<f32>,
    pub magnetometer: Vector3<f32>,
    pub timestamp: u64,
}

#[derive(Debug, Clone, Copy)]
pub struct ButtonState {
    pub button_pressed: bool,
    pub proximity_detected: bool,
}

#[derive(Debug, Clone)]
pub enum SensorPacket {
    ImuData(ImuData),
    ButtonState(ButtonState),
    Unknown,
}

const PACKET_TYPE_IMU: u8 = 0x04;
const PACKET_TYPE_MISC: u8 = 0x02;

const BUTTON_OFFSET: usize = 0x2f;
const PROXIMITY_OFFSET: usize = 0x33;

pub struct XrealSensorParser;

impl XrealSensorParser {
    pub fn new() -> Self {
        XrealSensorParser
    }

    pub fn parse_packet(&self, buf: &[u8]) -> SensorPacket {
        if buf.is_empty() {
            return SensorPacket::Unknown;
        }

        match buf[0] {
            PACKET_TYPE_IMU => self.parse_imu_packet(buf),
            PACKET_TYPE_MISC => self.parse_misc_packet(buf),
            _ => SensorPacket::Unknown,
        }
    }

    fn parse_imu_packet(&self, buf: &[u8]) -> SensorPacket {
        if buf.len() < 64 {
            return SensorPacket::Unknown;
        }

        let accel_x = LittleEndian::read_i16(&buf[4..6]) as f32 / 1000.0;
        let accel_y = LittleEndian::read_i16(&buf[6..8]) as f32 / 1000.0;
        let accel_z = LittleEndian::read_i16(&buf[8..10]) as f32 / 1000.0;

        let gyro_x = LittleEndian::read_i16(&buf[10..12]) as f32 / 1000.0;
        let gyro_y = LittleEndian::read_i16(&buf[12..14]) as f32 / 1000.0;
        let gyro_z = LittleEndian::read_i16(&buf[14..16]) as f32 / 1000.0;

        let mag_x = LittleEndian::read_i16(&buf[16..18]) as f32;
        let mag_y = LittleEndian::read_i16(&buf[18..20]) as f32;
        let mag_z = LittleEndian::read_i16(&buf[20..22]) as f32;

        let timestamp = LittleEndian::read_u64(&buf[24..32]);

        SensorPacket::ImuData(ImuData {
            accelerometer: Vector3::new(accel_x, accel_y, accel_z),
            gyroscope: Vector3::new(gyro_x, gyro_y, gyro_z),
            magnetometer: Vector3::new(mag_x, mag_y, mag_z),
            timestamp,
        })
    }

    fn parse_misc_packet(&self, buf: &[u8]) -> SensorPacket {
        if buf.len() < 64 {
            return SensorPacket::Unknown;
        }

        let button_pressed = buf.get(BUTTON_OFFSET).map(|&b| b != 0).unwrap_or(false);
        let proximity_detected = buf.get(PROXIMITY_OFFSET).map(|&b| b == 0).unwrap_or(false);

        SensorPacket::ButtonState(ButtonState {
            button_pressed,
            proximity_detected,
        })
    }
}

impl Default for XrealSensorParser {
    fn default() -> Self {
        Self::new()
    }
}
