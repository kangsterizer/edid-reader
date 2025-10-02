#![cfg_attr(feature = "no_std", no_std)]

//! A pure-Rust crate to parse EDID data with `no_std` support. This crate does not include methods for gathering the data from the monitor.
//!
//! To enable `no_std` support, ensure the `alloc` crate is available, use feature `no_std`, and then implement `edid_rs::Read` instead of `std::io::Read` for data sources.
//!
//! ### Examples
//!
//! Basic usage:
//! ```rust
//! extern crate edid_rs;
//!
//! use std::io::Cursor;
//!
//! fn main() {
//!     let bytes = vec![0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x00, 0x04, 0x06, 0x9A, 0x40, 0x00, 0x00, 0x00, 0x00, 0x04, 0x17, 0x01, 0x04, 0x95, 0x21, 0x15, 0x78, 0x02, 0x6C, 0x5A, 0x99, 0x57, 0x55, 0x94, 0x27, 0x17, 0x50, 0x54, 0x00, 0x00, 0x00, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x02, 0x3A, 0x80, 0x18, 0x71, 0x38, 0x2D, 0x40, 0x58, 0x2C, 0x45, 0x00, 0x13, 0x2A, 0x21, 0x00, 0x00, 0x1E, 0x00, 0x00, 0x00, 0xFF, 0x00, 0x43, 0x6F, 0x6C, 0x6F, 0x72, 0x20, 0x4C, 0x43, 0x44, 0x0A, 0x20, 0x20, 0x20, 0x00, 0x00, 0x00, 0xFC, 0x00, 0x43, 0x6F, 0x6C, 0x6F, 0x72, 0x20, 0x4C, 0x43, 0x44, 0x0A, 0x20, 0x20, 0x20, 0x00, 0x00, 0x00, 0xFD, 0x00, 0x38, 0x4C, 0x1E, 0x53, 0x11, 0x00, 0x0A, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x01, 0x41];
//!     println!("{:?}",
//!         edid_rs::parse(&mut Cursor::new(bytes))
//!     );
//! }
//! ```

use byteorder::{ByteOrder, LittleEndian, ReadBytesExt};

/// Trait which all data sources must implement. In a `std` environment,
/// there is a blanket impl of `edid_rs::Read` for `std::io::Read`.
pub trait Read {
    fn read(&mut self, buf: &mut [u8]) -> Option<usize>;
}

#[cfg(not(feature = "no_std"))]
impl<T: std::io::Read> Read for T {
    fn read(&mut self, buf: &mut [u8]) -> Option<usize> {
        self.read(buf).ok()
    }
}

#[cfg(feature = "no_std")]
#[macro_use]
extern crate alloc;
#[cfg(feature = "no_std")]
use alloc::{vec::Vec, string::String};


/// The type of parsing results.
pub type Result<T> = core::result::Result<T, &'static str>;

// Like `assert!` but returning Err instead of panicking.
fn ensure(pred: bool, msg: &'static str) -> Result<()> {
    if pred {
        Ok(())
    } else {
        Err(msg)
    }
}

/// The EDID information block.
#[derive(Debug, Clone)]
pub struct EDID {
    /// Product version information.
    pub product: ProductInformation,
    /// EDID specification version.
    pub version: Version,
    /// Display characteristic parameters.
    pub display: DisplayParameters,
    /// Color calibration parameters.
    pub color: ColorCharacteristics,
    /// Accepted timing modes.
    pub timings: Timings,
    /// Extra monitor information.
    pub descriptors: MonitorDescriptors,
    /// Number of extensions following the EDID block.
    pub extensions: u8,
}

impl EDID {
    pub fn parse<R: ReadBytesExt>(r: &mut R) -> Result<EDID> {
        let mut header = [0u8; 8];
        r.read_exact(&mut header).map_err(|_| "Failed to read header")?;
        ensure(header == [0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x00], "Invalid header.")?;

        // Parse the different parts of the data,
        let product = ProductInformation::parse(r)?;
        let version = Version::parse(r)?;
        let display = DisplayParameters::parse(r)?;
        let mut color = ColorCharacteristics::parse(r)?;
        let mut timings = Timings::parse(r)?;
        let (descriptors, mut detailed_timings, mut standard_timings, mut white) = MonitorDescriptors::parse(r)?;

        // And do a little rearranging of the monitor descriptors to
        // put the timing information all in one place.
        color.white_points.append(&mut white);
        timings.detailed_timings.append(&mut detailed_timings);
        timings.standard_timings.append(&mut standard_timings);

        // Finish by reading how many extensions should follow this data.
        // We do not attempt to parse these in any way.
        let extensions = r.read_u8().map_err(|_| "Failed to read extensions")?;

        Ok(EDID {
            product, version, display, color, timings, descriptors, extensions
        })
    }
}

/// Information about the product and its manufacture.
#[derive(Debug, Clone)]
pub struct ProductInformation {
    pub manufacturer_id: ManufacturerID,
    pub product_code: u16,
    pub serial_number: u32,
    pub manufacture_date: ManufactureDate
}

impl ProductInformation {
    fn parse<R: ReadBytesExt>(r: &mut R) -> Result<ProductInformation> {
        let manufacturer_id = ManufacturerID::parse(r)?;
        let product_code = r.read_u16::<LittleEndian>().map_err(|_| "Failed to read product code")?;
        let serial_number = r.read_u32::<LittleEndian>().map_err(|_| "Failed to read serial number")?;
        let manufacture_date = ManufactureDate::parse(r)?;

        Ok(ProductInformation {
            manufacturer_id, product_code, serial_number, manufacture_date
        })
    }
}

/// Three character manufacturer ID.
#[derive(Debug, Clone, Copy)]
pub struct ManufacturerID(pub char, pub char, pub char);

impl ManufacturerID {
    fn parse<R: ReadBytesExt>(r: &mut R) -> Result<ManufacturerID> {
        // The manufacturer ID is stored as three 5-bit
        // characters in a 16-bit big endian field.
        let k = r.read_u16::<byteorder::BigEndian>().map_err(|_| "Failed to read manufacturer ID")?;
        let c1 = (((k & 0b0111110000000000) >> 10) + 64) as u8;
        let c2 = (((k & 0b0000001111100000) >> 05) + 64) as u8;
        let c3 = (((k & 0b0000000000011111) >> 00) + 64) as u8;
        Ok(ManufacturerID(c1 as char, c2 as char, c3 as char))
    }
}

/// Gregorian calendar date of manufacture, all years are CE.
#[derive(Debug, Clone, Copy)]
pub struct ManufactureDate {
    pub week: u8,
    pub year: u16
}

impl ManufactureDate {
    fn parse<R: ReadBytesExt>(r: &mut R) -> Result<ManufactureDate> {
        let week = r.read_u8().map_err(|_| "Failed to read manufacture week")?;
        let year = r.read_u8().map_err(|_| "Failed to read manufacture year")? as u16 + 1990;

        Ok(ManufactureDate { week, year })
    }
}

/// EDID specification version.
#[derive(Debug, Clone, Copy)]
pub struct Version {
    pub version: u8,
    pub revision: u8
}

impl Version {
    fn parse<R: ReadBytesExt>(r: &mut R) -> Result<Version> {
        let version = r.read_u8().map_err(|_| "Failed to read version")?;
        let revision = r.read_u8().map_err(|_| "Failed to read revision")?;

        Ok(Version { version, revision })
    }
}

/// Information about the display hardware.
#[derive(Debug, Clone)]
pub struct DisplayParameters {
    pub input: VideoInput,
    /// The maximum size of the image on the monitor.
    pub max_size: Option<ImageSize>,
    /// The display's gamma factor.
    pub gamma: Option<f32>,
    /// DPMS feature support.
    pub dpms: DPMSFeatures
}

impl DisplayParameters {
    fn parse<R: ReadBytesExt>(r: &mut R) -> Result<DisplayParameters> {
        let input = VideoInput::parse(r)?;
        let max_width = r.read_u8().map_err(|_| "Failed to read max width")?;
        let max_height = r.read_u8().map_err(|_| "Failed to read max height")?;

        let max_size = if max_width == 0 || max_height == 0 {
            None
        } else {
            Some(ImageSize {
                width: max_width as f32,
                height: max_height as f32
            })
        };

        let gamma_val = r.read_u8().map_err(|_| "Failed to read gamma")?;
        let gamma = if gamma_val == 0xff {
            None
        } else {
            Some((gamma_val as f32 + 100.0) / 100.0)
        };

        let dpms = DPMSFeatures::parse(r)?;

        Ok(DisplayParameters { input, max_size, gamma, dpms })
    }
}

/// Describes the format of the monitors video input.
#[derive(Debug, Clone, Copy)]
pub enum VideoInput {
    Analog {
        /// The video signal voltages.
        signal_level: SignalLevel,
        /// Whether a blank-to-black setup is expected.
        setup_expected: bool,
        /// Which sync signals the monitor supports.
        supported_sync: SupportedSync
    },
    Digital {
        /// Compatible with VESA DFP 1.x
        dfp_compatible: bool
    }
}

impl VideoInput {
    fn parse<R: ReadBytesExt>(r: &mut R) -> Result<VideoInput> {
        let val = r.read_u8().map_err(|_| "Failed to read video input")?;
        if val & (1 << 7) == 0 {
            let signal_level = match (val & 0b01100000) >> 5 {
                0 => SignalLevel { high: 0.700, low: 0.300 },
                1 => SignalLevel { high: 0.714, low: 0.286 },
                2 => SignalLevel { high: 1.000, low: 0.400 },
                3 => SignalLevel { high: 0.700, low: 0.000 },
                _ => unreachable!()
            };
            let setup_expected = val & (1 << 4) > 0;
            let supported_sync = SupportedSync {
                serrated_vsync: val & (1 << 3) > 0,
                sync_on_green: val & (1 << 2) > 0,
                composite_sync: val & (1 << 1) > 0,
                seperate_sync: val & (1 << 0) > 0
            };
            Ok(VideoInput::Analog { signal_level, setup_expected, supported_sync })
        } else {
            Ok(VideoInput::Digital { dfp_compatible: val & 1 > 0 })
        }
    }
}

/// Gives the minimum and maximum voltages on the video lines.
#[derive(Debug, Clone, Copy)]
pub struct SignalLevel {
    pub high: f32,
    pub low: f32
}

/// Describes what sync signals the monitor accepts.
#[derive(Debug, Clone, Copy)]
pub struct SupportedSync {
    /// HSync during VSync
    pub serrated_vsync: bool,
    /// Sync on just green line or RGB.
    pub sync_on_green: bool,
    /// Sync on HSync line
    pub composite_sync: bool,
    /// Seperate sync signals supported.
    pub seperate_sync: bool
}

/// Image size specified in centimetres.
#[derive(Debug, Clone, Copy)]
pub struct ImageSize {
    pub width: f32,
    pub height: f32
}

/// DPMS features supported by the display.
#[derive(Debug, Clone)]
pub struct DPMSFeatures {
    pub standby_supported: bool,
    pub suspend_supported: bool,
    pub low_power_supported: bool,
    pub display_type: DisplayType,
    pub default_srgb: bool,
    /// If set, the preferred timing mode is specified
    /// in the first detailed timing block.
    pub preferred_timing_mode: bool,
    /// If set, all timings from the standard GTF will work.
    pub default_gtf_supported: bool
}

impl DPMSFeatures {
    fn parse<R: ReadBytesExt>(r: &mut R) -> Result<DPMSFeatures> {
        let val = r.read_u8().map_err(|_| "Failed to read DPMS features")?;

        Ok(DPMSFeatures {
            standby_supported: val & (1 << 7) > 0,
            suspend_supported: val & (1 << 6) > 0,
            low_power_supported: val & (1 << 5) > 0,
            display_type: match (val & 0b00011000) >> 3 {
                0 => DisplayType::Monochrome,
                1 => DisplayType::RGBColor,
                2 => DisplayType::OtherColor,
                3 => DisplayType::Undefined,
                _ => unreachable!()
            },
            default_srgb: val & (1 << 2) > 0,
            preferred_timing_mode: val & (1 << 1) > 0,
            default_gtf_supported: val & (1 << 0) > 0
        })
    }
}

/// The type of display.
#[derive(Debug, Clone, Copy)]
pub enum DisplayType {
    Monochrome,
    RGBColor,
    OtherColor,
    Undefined
}

/// Color chromaticity coordinates expressed as CIE 1931 x, y coordinates,
/// as well as additional white points given in the monitor descriptors.
#[derive(Debug, Clone)]
pub struct ColorCharacteristics {
    pub red: (f32, f32),
    pub green: (f32, f32),
    pub blue: (f32, f32),
    pub white: (f32, f32),
    pub white_points: Vec<WhitePoint>
}

impl ColorCharacteristics {
    fn parse<R: ReadBytesExt>(r: &mut R) -> Result<ColorCharacteristics> {
        let mut buf = [0u8; 10];
        r.read_exact(&mut buf).map_err(|_| "Failed to read color characteristics")?;

        let red_x = (((buf[2] as u16) << 2) | ((buf[0] & 0b11000000) >> 6) as u16) as f32 / 1024.0;
        let red_y = (((buf[3] as u16) << 2) | ((buf[0] & 0b00110000) >> 4) as u16) as f32 / 1024.0;
        let green_x = (((buf[4] as u16) << 2) | ((buf[0] & 0b00001100) >> 2) as u16) as f32 / 1024.0;
        let green_y = (((buf[5] as u16) << 2) | (buf[0] & 0b00000011) as u16) as f32 / 1024.0;
        let blue_x = (((buf[6] as u16) << 2) | ((buf[1] & 0b11000000) >> 6) as u16) as f32 / 1024.0;
        let blue_y = (((buf[7] as u16) << 2) | ((buf[1] & 0b00110000) >> 4) as u16) as f32 / 1024.0;
        let white_x = (((buf[8] as u16) << 2) | ((buf[1] & 0b00001100) >> 2) as u16) as f32 / 1024.0;
        let white_y = (((buf[9] as u16) << 2) | (buf[1] & 0b00000011) as u16) as f32 / 1024.0;

        Ok(ColorCharacteristics {
            red: (red_x, red_y),
            green: (green_x, green_y),
            blue: (blue_x, blue_y),
            white: (white_x, white_y),
            white_points: Vec::new()
        })
    }
}

/// A single white point for the display, with x and y
/// chromaticity coordinates given in the CIE 1931 space.
#[derive(Debug, Clone, Copy)]
pub struct WhitePoint {
    pub index: u8,
    pub x: f32,
    pub y: f32,
    pub gamma: f32
}

/// The timing modes accepted by the display.
#[derive(Debug, Clone)]
pub struct Timings {
    /// The timings supported from the VESA 'established timing' list.
    pub established_timings: Vec<EstablishedTiming>,
    /// Standard timings given that can be derived from the GTF.
    pub standard_timings: Vec<StandardTiming>,
    /// Detailed timings specific to the display. If it exists, the first
    /// detailed timing is the preferred timing.
    pub detailed_timings: Vec<DetailedTiming>
}

impl Timings {
    fn parse<R: ReadBytesExt>(r: &mut R) -> Result<Timings> {
        let mut established_timings = Vec::new();
        let mut buf = [0u8; 3];
        r.read_exact(&mut buf).map_err(|_| "Failed to read established timings")?;

        if buf[0] & 0b10000000 > 0 { established_timings.push(EstablishedTiming::H720V400F70); }
        if buf[0] & 0b01000000 > 0 { established_timings.push(EstablishedTiming::H720V400F88); }
        if buf[0] & 0b00100000 > 0 { established_timings.push(EstablishedTiming::H640V480F60); }
        if buf[0] & 0b00010000 > 0 { established_timings.push(EstablishedTiming::H640V480F67); }
        if buf[0] & 0b00001000 > 0 { established_timings.push(EstablishedTiming::H640V480F72); }
        if buf[0] & 0b00000100 > 0 { established_timings.push(EstablishedTiming::H640V480F75); }
        if buf[0] & 0b00000010 > 0 { established_timings.push(EstablishedTiming::H800V600F56); }
        if buf[0] & 0b00000001 > 0 { established_timings.push(EstablishedTiming::H800V600F60); }

        if buf[1] & 0b10000000 > 0 { established_timings.push(EstablishedTiming::H800V600F72); }
        if buf[1] & 0b01000000 > 0 { established_timings.push(EstablishedTiming::H800V600F75); }
        if buf[1] & 0b00100000 > 0 { established_timings.push(EstablishedTiming::H832V624F75); }
        if buf[1] & 0b00010000 > 0 { established_timings.push(EstablishedTiming::H1024V768F87); }
        if buf[1] & 0b00001000 > 0 { established_timings.push(EstablishedTiming::H1024V768F60); }
        if buf[1] & 0b00000100 > 0 { established_timings.push(EstablishedTiming::H1024V768F70); }
        if buf[1] & 0b00000010 > 0 { established_timings.push(EstablishedTiming::H1024V768F75); }
        if buf[1] & 0b00000001 > 0 { established_timings.push(EstablishedTiming::H1280V1024F75); }

        if buf[2] & 0b10000000 > 0 { established_timings.push(EstablishedTiming::H1152V870F75); }


        let mut standard_timings = Vec::new();
        for _ in 0..8 {
            let low = r.read_u8().map_err(|_| "Failed to read standard timing low byte")?;
            let high = r.read_u8().map_err(|_| "Failed to read standard timing high byte")?;
            if low == 1 && high == 1 {
                continue;
            } else {
                standard_timings.push(StandardTiming {
                    horizontal_resolution: (low as u16 + 31) * 8,
                    aspect_ratio: match high >> 6 {
                        0 => 16.0/10.0,
                        1 => 4.0/3.0,
                        2 => 5.0/4.0,
                        3 => 16.0/9.0,
                        _ => unreachable!()
                    },
                    refresh_rate: (high & 0b00111111) + 60
                });
            }
        }

        let detailed_timings = Vec::new();

        Ok(Timings { established_timings, standard_timings, detailed_timings })
    }
}

/// The 'established timings' specified by VESA.
#[derive(Debug, Clone, Copy)]
pub enum EstablishedTiming {
    H720V400F70,
    H720V400F88,
    H640V480F60,
    H640V480F67,
    H640V480F72,
    H640V480F75,
    H800V600F56,
    H800V600F60,
    H800V600F72,
    H800V600F75,
    H832V624F75,
    H1024V768F87,
    H1024V768F60,
    H1024V768F70,
    H1024V768F75,
    H1280V1024F75,
    H1152V870F75
}

/// A standard timing which contains enough information to derive the
/// other parameters from the GTF.
#[derive(Debug, Clone, Copy)]
pub struct StandardTiming {
    pub horizontal_resolution: u16,
    pub aspect_ratio: f32,
    pub refresh_rate: u8
}

/// A non-standard timing with all parameters specified.
#[derive(Debug, Clone)]
pub struct DetailedTiming {
    /// Given in Hz
    pub pixel_clock_hz: u32,
    pub h_active: u16,
    pub h_blank: u16,
    pub v_active: u16,
    pub v_blank: u16,
    pub h_front_porch: u16,
    pub h_sync_pulse: u16,
    pub v_front_porch: u16,
    pub v_sync_pulse: u16,
    /// Image size in millimetres.
    pub image_size: ImageSize,
    /// Border size in pixels.
    pub border: (u16, u16),
    pub interlaced: bool,
    pub stereo: StereoType,
    pub sync_type: SyncType
}

impl DetailedTiming {
    fn parse(r: &mut [u8]) -> Result<Option<DetailedTiming>> {
        let pixel_clock_hz = LittleEndian::read_u16(&r[0..2]) as u32 * 10000;

        if pixel_clock_hz == 0 {
            return Ok(None);
        }

        let h_active = (r[2] as u16) | (((r[4] & 0xf0) as u16) << 4);
        if h_active == 0 {
            return Ok(None);
        }
        let h_blank = (r[3] as u16) | (((r[4] & 0x0f) as u16) << 8);

        let v_active = (r[5] as u16) | (((r[7] & 0xf0) as u16) << 4);
        let v_blank = (r[6] as u16) | (((r[7] & 0x0f) as u16) << 8);

        let h_front_porch = (r[8] as u16) | (((r[11] & 0b11000000) as u16) << 2);
        let h_sync_pulse = (r[9] as u16) | (((r[11] & 0b00110000) as u16) << 4);
        let v_front_porch = ((r[10] & 0xf0) >> 4) as u16 | (((r[11] & 0b00001100) as u16) << 2);
        let v_sync_pulse = (r[10] & 0x0f) as u16 | (((r[11] & 0b00000011) as u16) << 4);

        let h_size = (r[12] as u16) | (((r[14] & 0xf0) as u16) << 4);
        let v_size = (r[13] as u16) | (((r[14] & 0x0f) as u16) << 8);
        let image_size = ImageSize { width: h_size as f32, height: v_size as f32 };

        let h_border = r[15] as u16;
        let v_border = r[16] as u16;
        let border = (h_border, v_border);

        let (interlaced, stereo, sync_type) = SyncType::parse(r[17])?;

        Ok(Some(DetailedTiming {
            pixel_clock_hz,
            h_active,
            h_blank,
            v_active,
            v_blank,
            h_front_porch,
            h_sync_pulse,
            v_front_porch,
            v_sync_pulse,
            image_size,
            border,
            interlaced,
            stereo,
            sync_type
        }))
    }
}

/// Type of stereo image supported by the display.
#[derive(Debug, Clone, Copy)]
pub enum StereoType {
    None,
    SequentialRightSync,
    SequentialLeftSync,
    InterleavedLinesRightEven,
    InterleavedLinesLeftEven,
    Interleaved4Way,
    SideBySide
}

/// Sync type for a given timing.
#[derive(Debug, Clone, Copy)]
pub enum SyncType {
    /// Single sync signal.
    Composite {
        /// HSync during VSync
        serrated: bool,
        /// Which line to sync on.
        line: SyncLine
    },
    /// Seperate sync signals.
    Seperate {
        /// Horizontal polarity.
        horizontal: SyncPolarity,
        /// Vertical polarity.
        vertical: SyncPolarity
    }
}

impl SyncType {
    fn parse(val: u8) -> Result<(bool, StereoType, SyncType)> {
        let interlaced = val & (1 << 7) > 0;
        let stereo = match (val & (1 << 6) > 0, val & (1 << 5) > 0, val & (1 << 0) > 0) {
            (false, false, _) => StereoType::None,
            (false, true, false) => StereoType::SequentialRightSync,
            (true, false, false) => StereoType::SequentialLeftSync,
            (false, true, true) => StereoType::InterleavedLinesRightEven,
            (true, false, true) => StereoType::InterleavedLinesLeftEven,
            (true, true, false) => StereoType::Interleaved4Way,
            (true, true, true) => StereoType::SideBySide
        };

        let sync_type = match (val & 0b00011000) >> 3 {
            0 | 1 => SyncType::Composite {
                serrated: val & (1 << 2) > 0,
                line: if val & (1 << 1) > 0 {
                    SyncLine::RGB
                } else {
                    SyncLine::Green
                }
            },
            2 => SyncType::Composite {
                serrated: val & (1 << 2) > 0,
                line: SyncLine::Digital(if val & (1 << 1) > 0 {
                    SyncPolarity::Positive
                } else {
                    SyncPolarity::Negative
                })
            },
            3 => SyncType::Seperate {
                vertical: if val & (1 << 2) > 0 {
                    SyncPolarity::Positive
                } else {
                    SyncPolarity::Negative
                },
                horizontal: if val & (1 << 1) > 0 {
                    SyncPolarity::Positive
                } else {
                    SyncPolarity::Negative
                }
            },
            _ => unreachable!()
        };

        Ok((interlaced, stereo, sync_type))
    }
}

/// A line to perform sync on.
#[derive(Debug, Clone, Copy)]
pub enum SyncLine {
    RGB,
    Green,
    Digital(SyncPolarity)
}

/// The direction of the sync pulse.
#[derive(Debug, Clone, Copy)]
pub enum SyncPolarity {
    Positive,
    Negative
}

/// Additional monitor information.
#[derive(Debug, Clone)]
pub struct MonitorDescriptors(pub Vec<MonitorDescriptor>);

impl MonitorDescriptors {
    fn parse<R: ReadBytesExt>(r: &mut R) -> Result<(MonitorDescriptors, Vec<DetailedTiming>, Vec<StandardTiming>, Vec<WhitePoint>)> {
        let mut detailed_timings = Vec::new();
        let mut monitor_descriptors = Vec::new();
        let standard_timings = Vec::new();
        let white_points = Vec::new();

        for _ in 0..4 {
            let mut buf = [0u8; 18];
            r.read_exact(&mut buf).map_err(|_| "Failed to read monitor descriptor")?;
            if let Some(timing) = DetailedTiming::parse(&mut buf)? {
                detailed_timings.push(timing);
            } else {
                // Monitor descriptor
                let descriptor_type = buf[3];
                match descriptor_type {
                    0xFF => monitor_descriptors.push(MonitorDescriptor::SerialNumber(String::from_utf8_lossy(&buf[5..]).trim_end().to_string())),
                    0xFE => monitor_descriptors.push(MonitorDescriptor::OtherString(String::from_utf8_lossy(&buf[5..]).trim_end().to_string())),
                    0xFD => { /* Range Limits */ }
                    0xFC => monitor_descriptors.push(MonitorDescriptor::MonitorName(String::from_utf8_lossy(&buf[5..]).trim_end().to_string())),
                    0xFB => { /* White Point */ }
                    0xFA => { /* Standard Timing Identifiers */ }
                    _ => {}
                }
            }
        }

        Ok((MonitorDescriptors(monitor_descriptors), detailed_timings, standard_timings, white_points))
    }
}

/// One piece of additional monitor information.
#[derive(Debug, Clone)]
pub enum MonitorDescriptor {
    SerialNumber(String),
    OtherString(String),
    RangeLimits {
        /// Vertical frequency limits in Hz.
        vertical_rate: (u8, u8),
        /// Horizontal frequency limits in Hz.
        horizontal_rate: (u32, u32),
        /// Pixel frequency limits in Hz.
        pixel_clock: u32,
        /// Seconday timing information.
        secondary_timing: SecondaryTiming
    },
    MonitorName(String),
    Undefined(u8, [u8; 13]),
    ManufacturerDefined(u8, [u8; 13])
}

/// Parameters for a secondary timing formula.
#[derive(Debug, Clone)]
pub enum SecondaryTiming {
    None,
    /// Alternative GTF parameters.
    GTF {
        /// Horizontal frequency from which this applies.
        start_horizontal_freq: u32,
        c: f32,
        m: f32,
        k: f32,
        j: f32
    },
    Other(u8, [u8; 7])
}

/// Parse EDID data from a Read value.
pub fn parse<R: std::io::Read>(value: &mut R) -> Result<EDID> {
    EDID::parse(value)
}
