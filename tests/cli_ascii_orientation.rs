use assert_cmd::Command;
use predicates::prelude::*;
use predicates::str::contains;

/// RED-phase integration test:
/// This test asserts that the CLI prints an ASCII orientation visualization
/// (including the grid and pitch/roll values) when IMU data is received.
///
/// Expected stdout fragments when implemented:
/// - "Orientation:"
/// - "Pitch:"
/// - "Roll:"
/// - "+---------+" (top and bottom of the ASCII grid)
///
/// Current behavior (pre-implementation):
/// - On systems without the device or without IMU feed, the binary likely prints
///   "Xreal Air 2 Pro not found." and exits, so this test should FAIL, driving
///   the implementation to provide a test mode or display when IMU data is available.
#[test]
fn prints_ascii_orientation_visualization_on_imu_data() {
    // Run the package binary (default bin name is the package name "ar-playground").
    // This will currently fail this assertion until the CLI supports a way to
    // simulate IMU input or until the visualization is integrated and triggered.
    let mut cmd = Command::cargo_bin("ar-playground").expect("binary should build");
    cmd.arg("--test-mode");

    cmd.assert()
        // When implemented and fed with IMU data, the output should include these markers:
        .stdout(contains("Orientation:"))
        .stdout(contains("Pitch"))
        .stdout(contains("Roll"))
        .stdout(contains("+---------+"));
}
