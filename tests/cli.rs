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
fn test_no_args_lists_displays() {
    let mut cmd = Command::cargo_bin("edid-reader").unwrap();
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Connected and enabled outputs:"));
}

#[test]
fn test_list_displays_flag() {
    let mut cmd = Command::cargo_bin("edid-reader").unwrap();
    cmd.arg("--list-displays");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Connected and enabled outputs:"));
}

#[test]
fn test_help_flag() {
    let mut cmd = Command::cargo_bin("edid-reader").unwrap();
    cmd.arg("--help");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("USAGE:"));
}

#[test]
fn test_invalid_argument() {
    let mut cmd = Command::cargo_bin("edid-reader").unwrap();
    cmd.arg("--invalid-arg");
    cmd.assert()
        .failure()
        .stderr(predicate::str::contains("Error: Invalid arguments."));
}

#[test]
fn test_missing_file() {
    let mut cmd = Command::cargo_bin("edid-reader").unwrap();
    cmd.arg("--read").arg("nonexistent/file.bin");
    cmd.assert()
        .failure();
}
