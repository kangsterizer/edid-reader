use std::env;
use std::fs;
use anyhow::Result;
use edid_rs::{EDID, Reader};

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();

    // No arguments or --list-displays: list outputs
    if args.len() == 1 || (args.len() == 2 && &args[1] == "--list-displays") {
        return list_outputs();
    }

    // Help
    if args.len() == 2 && &args[1] == "--help" {
        println!("EDID Reader");
        println!("A simple utility to parse and display EDID information from a file.");
        println!();
        println!("USAGE:");
        println!("    edid-reader");
        println!("    edid-reader --list-displays");
        println!("    edid-reader --read <path/to/edid-file>");
        println!("    edid-reader --help");
        println!();
        println!("OPTIONS:");
        println!("    --list-displays  List connected and enabled displays");
        println!("    --read <path>    Path to the binary EDID file to parse");
        println!("    --help           Show this help message");
        return Ok(());
    }

    // Read EDID
    if args.len() == 3 && &args[1] == "--read" {
        return read_edid(&args[2]);
    }

    // All other cases are errors
    eprintln!("Error: Invalid arguments.");
    eprintln!("Usage: {} --read <path/to/edid-file>", args[0]);
    eprintln!("Use --help for more information.");
    Err(anyhow::anyhow!("Invalid arguments"))
}

fn read_edid(edid_path: &str) -> anyhow::Result<()> {
    let edid_data = fs::read(edid_path)?;
    let mut edid_slice = edid_data.as_slice();
    let mut reader = Reader::new(&mut edid_slice);
    let edid = EDID::parse(&mut reader).map_err(|e| anyhow::anyhow!("Failed to parse EDID: {:?}", e))?;

    println!("\n--- EDID Information ---");
    let mfg_id = edid.product.manufacturer_id;
    let manufacturer = format!("{}{}{}", mfg_id.0, mfg_id.1, mfg_id.2);
    println!("Manufacturer: {}", manufacturer);
    println!("Product ID: {:#X}", edid.product.product_code);
    println!("Production Week: {}", edid.product.manufacture_date.week);
    println!("Production Year: {}", edid.product.manufacture_date.year);
    println!("Serial Number: {}", edid.product.serial_number);
    println!("EDID Version: {}.{}", edid.version.version, edid.version.revision);
    println!("\n--- Display Parameters ---");
    println!("Video Input: {:?}", edid.display.input);
    if let Some(max_size) = edid.display.max_size {
        println!("Screen Size: {}x{} cm", max_size.width, max_size.height);
    }
    if let Some(gamma) = edid.display.gamma {
        println!("Gamma: {}", gamma);
    }

    println!("\n--- DPMS Features ---");
    let dpms = &edid.display.dpms;
    println!("  Standby Supported: {}", dpms.standby_supported);
    println!("  Suspend Supported: {}", dpms.suspend_supported);
    println!("  Low Power Supported: {}", dpms.low_power_supported);
    println!("  Display Type: {:?}", dpms.display_type);
    println!("  Default sRGB: {}", dpms.default_srgb);
    println!("  Preferred Timing Mode: {}", dpms.preferred_timing_mode);
    println!("  Default GTF Supported: {}", dpms.default_gtf_supported);

    println!("\n--- Detailed Timing Descriptors ---");
    for (i, timing) in edid.timings.detailed_timings.iter().enumerate() {
        println!("\n  Timing {}", i + 1);
        let pixel_clock_hz = timing.pixel_clock_hz as f64;
        let h_active = timing.h_active as f64;
        let h_blank = timing.h_blank as f64;
        let v_active = timing.v_active as f64;
        let v_blank = timing.v_blank as f64;

        if pixel_clock_hz > 0.0 {
            let h_total = h_active + h_blank;
            let v_total = v_active + v_blank;

            if v_total > 0.0 {
                let refresh_rate = pixel_clock_hz / (h_total * v_total);

                println!(
                    "  {}x{}@{:.2}hz (Pixel Clock {:.2}Mhz)",
                    timing.h_active,
                    timing.v_active,
                    refresh_rate,
                    pixel_clock_hz / 1_000_000.0
                );
                println!(
                    "    H: {} active ({} blank, {} total, front porch: {}, sync width: {}, back porch: {})",
                    timing.h_active,
                    timing.h_blank,
                    h_total,
                    timing.h_front_porch,
                    timing.h_sync_pulse,
                    timing.h_blank - timing.h_front_porch - timing.h_sync_pulse
                );
                println!(
                    "    V: {} active ({} blank, {} total, front porch: {}, sync width: {}, back porch: {})",
                    timing.v_active,
                    timing.v_blank,
                    v_total,
                    timing.v_front_porch,
                    timing.v_sync_pulse,
                    timing.v_blank - timing.v_front_porch - timing.v_sync_pulse
                );
                println!("    Image Size: {}x{} cm", timing.image_size.width, timing.image_size.height);
                println!("    Border: {}x{}", timing.border.0, timing.border.1);
                println!("    Interlaced: {}", timing.interlaced);
                println!("    Stereo: {:?}", timing.stereo);
                println!("    Sync Type: {:?}", timing.sync_type);
            }
        }
    }


    Ok(())
}

fn list_outputs() -> anyhow::Result<()> {
    println!("Connected and enabled outputs:");
    let drm_dir = "/sys/class/drm/";
    for entry in fs::read_dir(drm_dir)? {
        let entry = entry?;
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }

        let file_name = match entry.file_name().into_string() {
            Ok(s) => s,
            Err(_) => continue,
        };

        // A connector directory typically contains a "status" file.
        let status_path = path.join("status");
        if !status_path.exists() {
            continue;
        }

        if let Ok(status) = fs::read_to_string(&status_path) {
            if status.trim() == "connected" {
                let enabled_path = path.join("enabled");
                if let Ok(enabled) = fs::read_to_string(&enabled_path) {
                    if enabled.trim() == "enabled" {
                        let edid_path = path.join("edid");
                        if edid_path.exists() {
                            println!("- {}: {}", file_name, edid_path.display());
                        } else {
                            println!("- {} (No EDID file found)", file_name);
                        }
                    }
                }
            }
        }
    }
    Ok(())
}
