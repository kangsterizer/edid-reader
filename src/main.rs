use std::fs;
use anyhow::Result;
use clap::Parser;
use edid_rs::EDID;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Path to the binary EDID file to parse
    #[arg(short, long)]
    read: Option<String>,

    /// List connected and enabled displays (Linux only)
    #[arg(short, long, default_value_t = false)]
    list_displays: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();

    if let Some(path) = args.read {
        return read_edid(&path);
    }

    // If --read is not provided, default to listing displays.
    if cfg!(target_os = "linux") {
        return list_outputs();
    } else {
        eprintln!("Error: --list-displays is only supported on Linux.");
        Err(anyhow::anyhow!("Unsupported OS"))
    }
}

fn read_edid(edid_path: &str) -> anyhow::Result<()> {
    let edid_data = fs::read(edid_path)?;
    let edid = EDID::parse(&mut edid_data.as_slice()).map_err(|e| anyhow::anyhow!("Failed to parse EDID: {:?}", e))?;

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

    if !edid.timings.detailed_timings.is_empty() {
        println!("\n--- Detailed Timing Descriptors ---");
        for (i, timing) in edid.timings.detailed_timings.iter().enumerate() {
            if i > 0 {
                println!();
            }
            println!("  Timing {}", i + 1);
            let pixel_clock_mhz = timing.pixel_clock_hz as f64 / 1_000_000.0;
            let h_active = timing.h_active as u32;
            let h_blank = timing.h_blank as u32;
            let v_active = timing.v_active as u32;
            let v_blank = timing.v_blank as u32;

            if pixel_clock_mhz > 0.0 {
                let h_total = h_active + h_blank;
                let v_total = v_active + v_blank;

                if v_total > 0 {
                    let refresh_rate = timing.pixel_clock_hz as f64 / (h_total * v_total) as f64;

                    println!(
                        "  {}x{}@{:.2}hz (Pixel Clock {:.2}Mhz)",
                        h_active, v_active, refresh_rate, pixel_clock_mhz
                    );
                    println!(
                        "    H: {} active ({} blank, {} total, front porch: {}, sync width: {}, back porch: {})",
                        h_active,
                        h_blank,
                        h_total,
                        timing.h_front_porch,
                        timing.h_sync_pulse,
                        h_blank - timing.h_front_porch as u32 - timing.h_sync_pulse as u32
                    );
                    println!(
                        "    V: {} active ({} blank, {} total, front porch: {}, sync width: {}, back porch: {})",
                        v_active,
                        v_blank,
                        v_total,
                        timing.v_front_porch,
                        timing.v_sync_pulse,
                        v_blank - timing.v_front_porch as u32 - timing.v_sync_pulse as u32
                    );
                    println!("    Image Size: {}x{} mm", timing.image_size.width, timing.image_size.height);
                    println!("    Border: {}x{}", timing.border.0, timing.border.1);
                    println!("    Interlaced: {}", timing.interlaced);
                    println!("    Stereo: {:?}", timing.stereo);
                    println!("    Sync Type: {:?}", timing.sync_type);
                }
            }
        }
    }

    Ok(())
}

#[cfg(target_os = "linux")]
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
