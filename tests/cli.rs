use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn test_read_valid_edid_file() {
    let mut cmd = Command::cargo_bin("edid-reader").unwrap();
    cmd.arg("--read")
        .arg("tests/data/edid_zbook_g1a_2025.bin");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Manufacturer: SDC"))
        .stdout(predicate::str::contains("Product ID: 0x41B3"))
        .stdout(predicate::str::contains("Production Year: 2024"));
}

#[test]
fn test_detailed_timing_output() {
    let mut cmd = Command::cargo_bin("edid-reader").unwrap();
    cmd.arg("--read")
        .arg("tests/data/edid_zbook_g1a_2025.bin");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("2880x1800@120.00hz (Pixel Clock 652.27Mhz)"))
        .stdout(predicate::str::contains("H: 2880 active (100 blank, 2980 total, front porch: 32, sync width: 8, back porch: 60)"))
        .stdout(predicate::str::contains("V: 1800 active (24 blank, 1824 total, front porch: 8, sync width: 8, back porch: 8)"))
        .stdout(predicate::str::contains("2880x1800@48.00hz (Pixel Clock 652.27Mhz)"))
        .stdout(predicate::str::contains("V: 1800 active (2760 blank, 4560 total, front porch: 8, sync width: 8, back porch: 2744)"))
        .stdout(predicate::str::contains("Timing 3").not());
}

#[test]
fn test_no_args_lists_displays() {
    let mut cmd = Command::cargo_bin("edid-reader").unwrap();
    if cfg!(target_os = "linux") {
        cmd.assert()
            .success()
            .stdout(predicate::str::contains("Connected and enabled outputs:"));
    } else {
        cmd.assert()
            .failure()
            .stderr(predicate::str::contains("Error: --list-displays is only supported on Linux."));
    }
}

#[test]
fn test_list_displays_flag() {
    let mut cmd = Command::cargo_bin("edid-reader").unwrap();
    cmd.arg("--list-displays");
    if cfg!(target_os = "linux") {
        cmd.assert()
            .success()
            .stdout(predicate::str::contains("Connected and enabled outputs:"));
    } else {
        cmd.assert()
            .failure()
            .stderr(predicate::str::contains("Error: --list-displays is only supported on Linux."));
    }
}

#[test]
fn test_help_flag() {
    let mut cmd = Command::cargo_bin("edid-reader").unwrap();
    cmd.arg("--help");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Usage: edid-reader [OPTIONS]"));
}

#[test]
fn test_invalid_argument() {
    let mut cmd = Command::cargo_bin("edid-reader").unwrap();
    cmd.arg("--invalid-arg");
    cmd.assert()
        .failure()
        .stderr(predicate::str::contains("error: unexpected argument '--invalid-arg' found"));
}

#[test]
fn test_missing_file() {
    let mut cmd = Command::cargo_bin("edid-reader").unwrap();
    cmd.arg("--read").arg("nonexistent/file.bin");
    cmd.assert()
        .failure();
}
