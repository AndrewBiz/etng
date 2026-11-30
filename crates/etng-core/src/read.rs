//! Reading a single file into a `FileReport`.

use std::fs;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};

use memmap2::Mmap;

use crate::formatting::format_datetime;
#[cfg(unix)]
use crate::formatting::{format_permissions, format_unix};
use crate::jpeg;
use crate::model::{FileReport, SystemFields, Tag, Value};
use crate::options::ReadOptions;
use crate::sniff::{self, FileType};
use crate::{exif, heic, icc, iptc, xmp};

/// Read metadata for one file. Never panics: parser panics are converted into
/// a per-file `error`.
pub fn read_file(path: &Path, opts: &ReadOptions) -> FileReport {
    let mut report = FileReport::new(path.to_path_buf());
    let metadata = match fs::metadata(path) {
        Ok(metadata) => metadata,
        Err(err) => {
            report.error = Some(err.to_string());
            return report;
        }
    };
    report.system = system_fields(path, &metadata);

    let file = match fs::File::open(path) {
        Ok(file) => file,
        Err(err) => {
            report.error = Some(err.to_string());
            return report;
        }
    };
    let mapped = unsafe { Mmap::map(&file) };
    let owned = if mapped.is_err() {
        fs::read(path).ok()
    } else {
        None
    };
    let data: &[u8] = match &mapped {
        Ok(map) => map,
        Err(_) => owned.as_deref().unwrap_or(&[]),
    };

    let file_type = sniff::detect_with_hint(data, path.extension().and_then(|ext| ext.to_str()));
    report.system.file_type = file_type.name().to_string();
    report.system.file_type_extension = file_type.extension().to_string();
    report.system.mime_type = file_type.mime().to_string();

    if !file_type.supported() {
        report.error = Some("Unknown file type".to_string());
        return report;
    }

    match catch_unwind(AssertUnwindSafe(|| parse(data, file_type, opts))) {
        Ok((tags, warnings, error)) => {
            report.tags = tags;
            report.warnings = warnings;
            report.error = error;
        }
        Err(_) => {
            report.error = Some("Internal parser error".to_string());
        }
    }
    report
}

/// Read many files in order, invoking `emit` for each report.
pub fn read_paths<F>(paths: &[PathBuf], opts: &ReadOptions, mut emit: F) -> std::io::Result<()>
where
    F: FnMut(&FileReport) -> std::io::Result<()>,
{
    for path in paths {
        let report = read_file(path, opts);
        emit(&report)?;
    }
    Ok(())
}

type ParseResult = (Vec<Tag>, Vec<String>, Option<String>);

fn parse(data: &[u8], file_type: FileType, opts: &ReadOptions) -> ParseResult {
    match file_type {
        FileType::Jpeg => parse_jpeg(data, opts),
        FileType::Cr3 => crate::cr3::parse(data, opts),
        FileType::Tiff | FileType::Dng | FileType::Cr2 | FileType::Nef | FileType::Arw => {
            parse_tiff(data, file_type, opts)
        }
        FileType::Heic => parse_heic(data, opts),
        FileType::Png => parse_png(data, opts),
        FileType::Mov => parse_mov(data, opts),
        FileType::Mts => parse_mts(data, opts),
        FileType::Orf => parse_tiff(data, FileType::Orf, opts),
        FileType::Avi => (crate::riff::parse(data, false), Vec::new(), None),
        FileType::Wav => (crate::riff::parse(data, true), Vec::new(), None),
        FileType::Unknown => (
            Vec::new(),
            Vec::new(),
            Some("Unknown file type".to_string()),
        ),
    }
}

fn parse_jpeg(data: &[u8], opts: &ReadOptions) -> ParseResult {
    let info = jpeg::scan(data);
    let mut tags = Vec::new();
    let mut warnings = Vec::new();
    if !info.complete {
        warnings.push("JPEG format error".to_string());
    }

    if let Some(width) = info.width {
        tags.push(Tag::new(
            "File",
            "File",
            "ImageWidth",
            Value::Int(width as i64),
        ));
    }
    if let Some(height) = info.height {
        tags.push(Tag::new(
            "File",
            "File",
            "ImageHeight",
            Value::Int(height as i64),
        ));
    }
    if let Some(encoding) = info.encoding {
        let code = match encoding {
            "Baseline DCT, Huffman coding" => 0,
            "Extended sequential DCT, Huffman coding" => 1,
            "Progressive DCT, Huffman coding" => 2,
            _ => 0,
        };
        tags.push(
            Tag::new("File", "File", "EncodingProcess", Value::Int(code)).with_print(encoding),
        );
    }
    if let Some(precision) = info.precision {
        tags.push(Tag::new(
            "File",
            "File",
            "BitsPerSample",
            Value::Int(precision as i64),
        ));
    }
    if let Some(components) = info.components {
        tags.push(Tag::new(
            "File",
            "File",
            "ColorComponents",
            Value::Int(components as i64),
        ));
    }
    if let Some(sampling) = info.sampling {
        let horizontal = sampling >> 4;
        let vertical = sampling & 0x0F;
        let label = match (horizontal, vertical) {
            (2, 2) => "YCbCr4:2:0 (2 2)",
            (2, 1) => "YCbCr4:2:2 (2 1)",
            (1, 1) => "YCbCr4:4:4 (1 1)",
            _ => "Unknown",
        };
        tags.push(
            Tag::new(
                "File",
                "File",
                "YCbCrSubSampling",
                Value::Str(format!("{horizontal} {vertical}")),
            )
            .with_print(label),
        );
    }
    if let Some(jfif) = &info.jfif {
        tags.push(Tag::new(
            "JFIF",
            "JFIF",
            "JFIFVersion",
            Value::Float(jfif.version.parse().unwrap_or(1.0)),
        ));
        let unit_label = match jfif.units {
            0 => Some("None"),
            1 => Some("inches"),
            2 => Some("cm"),
            3 => Some("none"),
            _ => None,
        };
        let mut unit = Tag::new(
            "JFIF",
            "JFIF",
            "ResolutionUnit",
            Value::Int(jfif.units as i64),
        );
        if let Some(label) = unit_label {
            unit = unit.with_print(label);
        }
        tags.push(unit);
        tags.push(Tag::new(
            "JFIF",
            "JFIF",
            "XResolution",
            Value::Int(jfif.xres as i64),
        ));
        tags.push(Tag::new(
            "JFIF",
            "JFIF",
            "YResolution",
            Value::Int(jfif.yres as i64),
        ));
    }

    if let Some(exif_payload) = info.exif {
        let little_endian = exif_payload.starts_with(b"II");
        push_byte_order(&mut tags, little_endian);
        exif::parse(
            exif_payload,
            little_endian,
            &mut tags,
            &mut warnings,
            opts.numeric,
        );
        push_embedded_image(
            &mut tags,
            exif_payload,
            "IFD1",
            "ThumbnailOffset",
            "ThumbnailLength",
            "ThumbnailImage",
        );
    }
    for (group, bytes) in jpeg::mpf_previews(data) {
        tags.push(Tag::new(
            group,
            group,
            "PreviewImage",
            Value::Bytes(bytes.to_vec()),
        ));
    }
    if let Some(photoshop) = info.photoshop {
        if let Some(iim) = iptc::extract_iim(photoshop) {
            use md5::{Digest, Md5};
            let digest = Md5::digest(iim);
            let hex = digest
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect::<String>();
            tags.push(Tag::new(
                "File",
                "File",
                "CurrentIPTCDigest",
                Value::Str(hex),
            ));
        }
        iptc::parse_photoshop(photoshop, &mut tags, &mut warnings);
    }
    if let Some(xmp_payload) = info.xmp {
        xmp::parse(xmp_payload, &mut tags, &mut warnings);
    }

    icc::parse_jpeg(data, &mut tags);
    push_aperture(&mut tags);
    push_composite(&mut tags, info.width, info.height);
    push_post_composites(&mut tags);
    (tags, warnings, None)
}

fn parse_tiff(data: &[u8], file_type: FileType, opts: &ReadOptions) -> ParseResult {
    let mut tags = Vec::new();
    let mut warnings = Vec::new();
    let little_endian = data.starts_with(b"II");
    push_byte_order(&mut tags, little_endian);
    let patched = if file_type == FileType::Orf {
        let mut owned = data.to_vec();
        if owned.len() >= 4 {
            owned[..4].copy_from_slice(b"II*\0");
        }
        Some(owned)
    } else {
        None
    };
    let exif_data = patched.as_deref().unwrap_or(data);
    exif::parse(
        exif_data,
        little_endian,
        &mut tags,
        &mut warnings,
        opts.numeric,
    );
    push_embedded_image(
        &mut tags,
        data,
        "IFD1",
        "ThumbnailOffset",
        "ThumbnailLength",
        "ThumbnailImage",
    );
    if file_type == FileType::Cr2 {
        adjust_cr2(&mut tags, data);
    }
    if let Some(tiff) = crate::tiff::Tiff::new(exif_data) {
        if let Some(xmp_packet) = tiff.first_bytes(700) {
            xmp::parse(xmp_packet, &mut tags, &mut warnings);
        }
        if let Some(iptc_data) = tiff.first_bytes(33723) {
            iptc::parse_iim(iptc_data, &mut tags);
        }
    }
    icc::parse_tiff(data, &mut tags);
    let width = find_int(&tags, "ImageWidth");
    let height = find_int(&tags, "ImageHeight");
    push_aperture(&mut tags);
    push_composite(&mut tags, width, height);
    push_post_composites(&mut tags);
    (tags, warnings, None)
}

fn parse_heic(data: &[u8], opts: &ReadOptions) -> ParseResult {
    let mut tags = Vec::new();
    let mut warnings = Vec::new();
    let dimensions = heic::dimensions(data);
    match heic::extract_exif(data) {
        Some(payload) => {
            let little_endian = payload.starts_with(b"II");
            push_byte_order(&mut tags, little_endian);
            exif::parse(
                payload,
                little_endian,
                &mut tags,
                &mut warnings,
                opts.numeric,
            );
            push_embedded_image(
                &mut tags,
                payload,
                "IFD1",
                "ThumbnailOffset",
                "ThumbnailLength",
                "ThumbnailImage",
            );
        }
        None => warnings.push("HEIC: EXIF item not found".to_string()),
    }
    for packet in heic::extract_xmps(data) {
        xmp::parse(packet, &mut tags, &mut warnings);
    }
    heic::quicktime_tags(data, &mut tags);
    let width = find_int(&tags, "PixelXDimension")
        .or_else(|| dimensions.map(|(w, _)| w))
        .or_else(|| find_int(&tags, "ImageWidth"));
    let height = find_int(&tags, "PixelYDimension")
        .or_else(|| dimensions.map(|(_, h)| h))
        .or_else(|| find_int(&tags, "ImageHeight"));
    if let Some(width) = width {
        tags.push(Tag::new(
            "File",
            "File",
            "ImageWidth",
            Value::Int(width as i64),
        ));
    }
    if let Some(height) = height {
        tags.push(Tag::new(
            "File",
            "File",
            "ImageHeight",
            Value::Int(height as i64),
        ));
    }
    icc::parse_heic(data, &mut tags);
    push_aperture(&mut tags);
    push_composite(&mut tags, width, height);
    push_post_composites(&mut tags);
    (tags, warnings, None)
}

fn parse_mts(data: &[u8], opts: &ReadOptions) -> ParseResult {
    let mut tags = Vec::new();
    let warnings = Vec::new();
    crate::mts::parse(data, &mut tags);
    let _ = opts;
    (tags, warnings, None)
}

fn parse_mov(data: &[u8], opts: &ReadOptions) -> ParseResult {
    let mut tags = Vec::new();
    let warnings = Vec::new();
    crate::mov::parse(data, &mut tags);
    let _ = opts;
    (tags, warnings, None)
}

fn parse_png(data: &[u8], opts: &ReadOptions) -> ParseResult {
    let mut tags = Vec::new();
    let mut warnings = Vec::new();
    let dimensions = crate::png::parse(data, &mut tags, &mut warnings);
    if tags.iter().any(|tag| tag.name == "ExifByteOrder") {
        // already emitted by the embedded EXIF
    } else if data.windows(4).any(|window| window == b"II*\0") {
        push_byte_order(&mut tags, true);
    } else if data.windows(4).any(|window| window == b"MM\0*") {
        push_byte_order(&mut tags, false);
    }
    if let Some((width, height)) = dimensions {
        push_aperture(&mut tags);
        push_composite(&mut tags, Some(width), Some(height));
        push_post_composites(&mut tags);
    }
    let _ = opts;
    (tags, warnings, None)
}

fn find_int(tags: &[Tag], name: &str) -> Option<u32> {
    tags.iter()
        .find(|tag| tag.name == name)
        .and_then(|tag| tag.value.as_i64())
        .and_then(|value| u32::try_from(value).ok())
}

pub(crate) fn push_composite(tags: &mut Vec<Tag>, width: Option<u32>, height: Option<u32>) {
    let (Some(width), Some(height)) = (width, height) else {
        return;
    };
    if width == 0 || height == 0 {
        return;
    }
    tags.push(Tag::new(
        "Composite",
        "Composite",
        "ImageSize",
        Value::Str(format!("{width}x{height}")),
    ));
    let megapixels = (width as f64 * height as f64) / 1_000_000.0;
    let rounded = if megapixels >= 10.0 {
        (megapixels * 10.0).round() / 10.0
    } else {
        (megapixels * 1000.0).round() / 1000.0
    };
    tags.push(Tag::new(
        "Composite",
        "Composite",
        "Megapixels",
        Value::Float(rounded),
    ));
}

/// CR2 reuses TIFF tags 273/279 for the preview image and hides the TIFF
/// bits-per-sample tag, matching ExifTool's CR2 interpretation.
fn adjust_cr2(tags: &mut Vec<Tag>, data: &[u8]) {
    tags.retain(|tag| !(tag.group1 == "IFD0" && tag.name == "BitsPerSample"));
    for tag in tags.iter_mut() {
        if tag.group1 != "IFD0" {
            continue;
        }
        match tag.name {
            "StripOffsets" => tag.name = "PreviewImageStart",
            "StripByteCounts" => tag.name = "PreviewImageLength",
            _ => {}
        }
    }
    push_embedded_image(
        tags,
        data,
        "IFD0",
        "PreviewImageStart",
        "PreviewImageLength",
        "PreviewImage",
    );
}

/// Insert an embedded image payload after its length tag. Offsets are relative
/// to `data` (the TIFF payload for JPEG/HEIC, the file for TIFF/CR2).
fn push_embedded_image(
    tags: &mut Vec<Tag>,
    data: &[u8],
    group1: &'static str,
    offset_name: &str,
    length_name: &str,
    output_name: &'static str,
) {
    let (Some(offset), Some(length)) = (
        find_u32_in(tags, group1, offset_name),
        find_u32_in(tags, group1, length_name),
    ) else {
        return;
    };
    let start = offset as usize;
    let Some(end) = start.checked_add(length as usize) else {
        return;
    };
    let Some(bytes) = data.get(start..end) else {
        return;
    };
    if bytes.is_empty() {
        return;
    }
    let position = tags
        .iter()
        .rposition(|tag| tag.group1 == group1 && tag.name == length_name)
        .map(|index| index + 1)
        .unwrap_or(tags.len());
    tags.insert(
        position,
        Tag::new("EXIF", group1, output_name, Value::Bytes(bytes.to_vec())),
    );
}

fn find_u32_in(tags: &[Tag], group1: &str, name: &str) -> Option<u32> {
    tags.iter()
        .find(|tag| tag.group1 == group1 && tag.name == name)
        .and_then(|tag| tag.value.as_i64())
        .and_then(|value| u32::try_from(value).ok())
}

pub(crate) fn push_byte_order(tags: &mut Vec<Tag>, little_endian: bool) {
    tags.push(
        Tag::new(
            "File",
            "File",
            "ExifByteOrder",
            Value::Str(if little_endian { "II" } else { "MM" }.to_string()),
        )
        .with_print(if little_endian {
            "Little-endian (Intel, II)"
        } else {
            "Big-endian (Motorola, MM)"
        }),
    );
}

pub(crate) fn push_aperture(tags: &mut Vec<Tag>) {
    if let Some(fnumber) = find_f64(tags, "FNumber") {
        let rounded = (fnumber * 10.0).round() / 10.0;
        tags.push(Tag::new(
            "Composite",
            "Composite",
            "Aperture",
            Value::Float(rounded),
        ));
    }
}

pub(crate) fn push_post_composites(tags: &mut Vec<Tag>) {
    if let Some(exposure_tag) = tags
        .iter()
        .find(|tag| tag.group1 == "ExifIFD" && tag.name == "ExposureTime")
        .or_else(|| tags.iter().find(|tag| tag.name == "ExposureTime"))
    {
        let value = exposure_tag
            .value
            .as_f64()
            .or_else(|| parse_exposure(&exposure_tag.value.display()));
        if let Some(value) = value {
            let print = exposure_tag
                .print
                .clone()
                .unwrap_or_else(|| format_exposure_time(value));
            tags.push(
                Tag::new(
                    "Composite",
                    "Composite",
                    "ShutterSpeed",
                    Value::Float(value),
                )
                .with_print(print),
            );
        }
    }

    push_generic_composites(tags);
    push_optical_composites(tags);
    push_subsec_composites(tags);
    push_wb_composites(tags);

    let latitude = find_f64(tags, "GPSLatitude");
    let longitude = find_f64(tags, "GPSLongitude");
    let latitude_ref = find_str(tags, "GPSLatitudeRef")
        .and_then(|text| text.chars().next())
        .unwrap_or('N');
    let longitude_ref = find_str(tags, "GPSLongitudeRef")
        .and_then(|text| text.chars().next())
        .unwrap_or('E');

    let mut latitude_print = None;
    let mut longitude_print = None;
    if let Some(value) = latitude {
        let print = exif::coordinate_with_ref(value, latitude_ref);
        latitude_print = Some(print.clone());
        tags.push(
            Tag::new("Composite", "Composite", "GPSLatitude", Value::Float(value))
                .with_print(print),
        );
    }
    if let Some(value) = longitude {
        let print = exif::coordinate_with_ref(value, longitude_ref);
        longitude_print = Some(print.clone());
        tags.push(
            Tag::new(
                "Composite",
                "Composite",
                "GPSLongitude",
                Value::Float(value),
            )
            .with_print(print),
        );
    }
    if let (Some(latitude), Some(longitude)) = (latitude, longitude) {
        let machine = format!(
            "{} {}",
            crate::formatting::format_float(latitude),
            crate::formatting::format_float(longitude)
        );
        let mut tag = Tag::new("Composite", "Composite", "GPSPosition", Value::Str(machine));
        if let (Some(lat), Some(lon)) = (latitude_print, longitude_print) {
            tag = tag.with_print(format!("{lat}, {lon}"));
        }
        tags.push(tag);
    }

    if let Some(focal) = find_f64(tags, "FocalLength") {
        let scale = calc_scale_35efl(tags, focal).unwrap_or(1.0);
        let equivalent = focal * scale;
        let text = if (scale - 1.0).abs() > 1e-9 {
            format!("{focal:.1} mm (35 mm equivalent: {equivalent:.1} mm)")
        } else {
            format!("{focal:.1} mm")
        };
        tags.push(
            Tag::new(
                "Composite",
                "Composite",
                "FocalLength35efl",
                Value::Float(equivalent),
            )
            .with_print(text),
        );
    }
    if let Some(lens) = find_str(tags, "LensModel") {
        let lens = normalize_lens_id(&lens);
        let machine = find_f64(tags, "LensType")
            .map(|value| Value::Int(value as i64))
            .unwrap_or_else(|| Value::Str(lens.clone()));
        tags.push(Tag::new("Composite", "Composite", "LensID", machine).with_print(lens));
    }

    if let (Some(date), Some(time)) = (
        find_str(tags, "GPSDateStamp"),
        tags.iter()
            .find(|tag| tag.name == "GPSTimeStamp")
            .map(|tag| tag.print.clone().unwrap_or_else(|| tag.value.display())),
    ) {
        tags.push(Tag::new(
            "Composite",
            "Composite",
            "GPSDateTime",
            Value::Str(format!("{date} {time}Z")),
        ));
    }

    let aperture = find_f64(tags, "FNumber");
    let exposure = find_f64(tags, "ExposureTime");
    let iso = find_f64(tags, "ISO").or_else(|| find_f64(tags, "ISOSpeedRatings"));
    if let (Some(aperture), Some(exposure), Some(iso)) = (aperture, exposure, iso)
        && aperture > 0.0
        && exposure > 0.0
        && iso > 0.0
    {
        let light_value = (aperture * aperture / exposure).log2() - (iso / 100.0).log2();
        let rounded = (light_value * 10.0).round() / 10.0;
        tags.push(
            Tag::new(
                "Composite",
                "Composite",
                "LightValue",
                Value::Float(rounded),
            )
            .with_print(format!("{rounded:.1}")),
        );
    }
}

fn push_optical_composites(tags: &mut Vec<Tag>) {
    let focal = find_f64(tags, "FocalLength");
    let scale = focal.and_then(|focal| calc_scale_35efl(tags, focal));
    if let Some(scale) = scale {
        tags.push(
            Tag::new(
                "Composite",
                "Composite",
                "ScaleFactor35efl",
                Value::Float(scale),
            )
            .with_print(format!("{scale:.1}")),
        );
        let coc = 43.2666153056 / (scale * 1440.0);
        tags.push(
            Tag::new(
                "Composite",
                "Composite",
                "CircleOfConfusion",
                Value::Float(coc),
            )
            .with_print(format!("{coc:.3} mm")),
        );
        if let Some(focal) = focal
            && focal > 0.0
        {
            let fov = 2.0 * (36.0 / (2.0 * focal * scale)).atan().to_degrees();
            tags.push(
                Tag::new("Composite", "Composite", "FOV", Value::Float(fov))
                    .with_print(format!("{fov:.1} deg")),
            );
            let aperture = find_f64(tags, "FNumber").or_else(|| find_f64(tags, "Aperture"));
            if let Some(aperture) = aperture
                && aperture > 0.0
            {
                let hyperfocal = focal * focal / (aperture * coc * 1000.0);
                tags.push(
                    Tag::new(
                        "Composite",
                        "Composite",
                        "HyperfocalDistance",
                        Value::Float(hyperfocal),
                    )
                    .with_print(format!("{hyperfocal:.2} m")),
                );
            }
        }
    }
    if let Some(altitude) = find_f64(tags, "GPSAltitude") {
        let reference = tags
            .iter()
            .find(|tag| tag.group1 == "GPS" && tag.name == "GPSAltitudeRef")
            .or_else(|| tags.iter().find(|tag| tag.name == "GPSAltitudeRef"))
            .and_then(|tag| match &tag.value {
                Value::Str(text) => Some(text.clone()),
                _ => tag.print.clone(),
            })
            .unwrap_or_else(|| "Above Sea Level".to_string());
        let truncated = (altitude * 10.0).trunc() / 10.0;
        let altitude_print = if truncated == 0.0 {
            format!("0 m {reference}")
        } else {
            format!("{truncated:.1} m {reference}")
        };
        tags.push(
            Tag::new(
                "Composite",
                "Composite",
                "GPSAltitude",
                Value::Float(altitude),
            )
            .with_print(altitude_print),
        );
    }
}

fn calc_scale_35efl(tags: &[Tag], focal: f64) -> Option<f64> {
    if focal <= 0.0 {
        return None;
    }
    if let Some(equivalent) = find_f64(tags, "FocalLengthIn35mmFormat")
        && equivalent > 0.0
    {
        return Some(equivalent / focal);
    }
    if let Some(diagonal) = find_f64(tags, "FocalPlaneDiagonal")
        && diagonal > 0.0
    {
        return Some(43.2666153056 / diagonal);
    }
    if let Some(sensor) = find_str(tags, "SensorSize") {
        let values: Vec<f64> = sensor
            .split_whitespace()
            .filter_map(|value| value.parse().ok())
            .collect();
        if values.len() >= 2 && values[0] > 0.0 && values[1] > 0.0 {
            return Some(43.2666153056 / values[0].hypot(values[1]));
        }
    }
    let xres = find_f64(tags, "FocalPlaneXResolution").filter(|value| *value > 0.0)?;
    let yres = find_f64(tags, "FocalPlaneYResolution")
        .filter(|value| *value > 0.0)
        .unwrap_or(xres);
    let unit = find_str(tags, "FocalPlaneResolutionUnit").unwrap_or_else(|| "inches".to_string());
    let units = match unit.to_ascii_lowercase().as_str() {
        "cm" => 10.0,
        "mm" => 1.0,
        "um" | "µm" => 0.001,
        _ => 25.4,
    };
    let width = find_f64(tags, "ExifImageWidth")
        .or_else(|| find_f64(tags, "CanonImageWidth"))
        .or_else(|| find_f64(tags, "ImageWidth"))
        .filter(|value| *value > 0.0)?;
    let height = find_f64(tags, "ExifImageHeight")
        .or_else(|| find_f64(tags, "CanonImageHeight"))
        .or_else(|| find_f64(tags, "ImageHeight"))
        .filter(|value| *value > 0.0)?;
    let diagonal = (width * units / xres).hypot(height * units / yres);
    if (1.0..100.0).contains(&diagonal) {
        Some(43.2666153056 / diagonal)
    } else {
        None
    }
}

fn push_subsec_composites(tags: &mut Vec<Tag>) {
    let pairs = [
        (
            "SubSecDateTimeOriginal",
            "DateTimeOriginal",
            "SubSecTimeOriginal",
            "OffsetTimeOriginal",
        ),
        (
            "SubSecCreateDate",
            "CreateDate",
            "SubSecTimeDigitized",
            "OffsetTimeDigitized",
        ),
        ("SubSecModifyDate", "ModifyDate", "SubSecTime", "OffsetTime"),
    ];
    for (name, date_name, subsec_name, offset_name) in pairs {
        let date = if date_name == "ModifyDate" {
            find_group_str(tags, "IFD0", date_name).or_else(|| find_str(tags, date_name))
        } else {
            find_str(tags, date_name)
        };
        let Some(date) = date else {
            continue;
        };
        let subsec =
            find_group_str(tags, "ExifIFD", subsec_name).or_else(|| find_str(tags, subsec_name));
        let Some(subsec) = subsec else {
            continue;
        };
        let subsec = subsec
            .trim()
            .chars()
            .take_while(|ch| ch.is_ascii_digit())
            .collect::<String>();
        if subsec.is_empty() {
            continue;
        }
        let mut value = format!("{date}.{subsec}");
        let offset =
            find_group_str(tags, "ExifIFD", offset_name).or_else(|| find_str(tags, offset_name));
        if let Some(offset) = offset
            && !date.contains(['+', '-', 'Z'])
        {
            value.push_str(&offset);
        }
        tags.push(Tag::new("Composite", "Composite", name, Value::Str(value)));
    }
}

fn push_wb_composites(tags: &mut Vec<Tag>) {
    if tags
        .iter()
        .any(|tag| tag.group1 == "Composite" && tag.name == "RedBalance")
    {
        return;
    }
    let Some(levels) =
        find_str(tags, "WB_RGGBLevels").or_else(|| find_str(tags, "WB_RGGBLevelsAsShot"))
    else {
        return;
    };
    let Some(values) = parse_levels(&levels) else {
        return;
    };
    if values[1] != 0 {
        tags.push(Tag::new(
            "Composite",
            "Composite",
            "RedBalance",
            Value::Float((values[0] as f64 / values[1] as f64 * 1_000_000.0).round() / 1_000_000.0),
        ));
    }
    if values[2] != 0 {
        tags.push(Tag::new(
            "Composite",
            "Composite",
            "BlueBalance",
            Value::Float((values[3] as f64 / values[2] as f64 * 1_000_000.0).round() / 1_000_000.0),
        ));
    }
}

fn find_f64(tags: &[Tag], name: &str) -> Option<f64> {
    tags.iter()
        .find(|tag| tag.group1 == "ExifIFD" && tag.name == name)
        .or_else(|| tags.iter().find(|tag| tag.name == name))
        .and_then(|tag| tag.value.as_f64())
}

fn find_group_str(tags: &[Tag], group: &str, name: &str) -> Option<String> {
    tags.iter()
        .find(|tag| tag.group1 == group && tag.name == name)
        .and_then(|tag| match &tag.value {
            Value::Str(text) => Some(text.clone()),
            _ => None,
        })
}

fn parse_exposure(text: &str) -> Option<f64> {
    if let Some((num, den)) = text.split_once('/') {
        let num: f64 = num.trim().parse().ok()?;
        let den: f64 = den.trim().parse().ok()?;
        if den != 0.0 {
            return Some(num / den);
        }
    }
    text.trim().parse().ok()
}

fn format_exposure_time(value: f64) -> String {
    if value > 0.0 && value < 1.0 {
        format!("1/{}", (1.0 / value).round() as i64)
    } else {
        crate::formatting::format_float(value)
    }
}

fn normalize_lens_id(text: &str) -> String {
    let lens = if text.starts_with("Canon ") {
        text.to_string()
    } else {
        format!("Canon {text}")
    };
    for prefix in ["EF-S", "EF", "RF-S", "RF"] {
        if let Some(rest) = lens.strip_prefix(&format!("Canon {prefix}"))
            && rest.starts_with(|ch: char| ch.is_ascii_digit())
        {
            return format!("Canon {prefix} {rest}");
        }
    }
    lens
}

fn find_str(tags: &[Tag], name: &str) -> Option<String> {
    tags.iter()
        .find(|tag| tag.group1 == "ExifIFD" && tag.name == name)
        .or_else(|| tags.iter().find(|tag| tag.name == name))
        .and_then(|tag| match &tag.value {
            Value::Str(text) => Some(text.clone()),
            _ => None,
        })
}

fn push_generic_composites(tags: &mut Vec<Tag>) {
    if !tags.iter().any(|tag| tag.group1 == "Track4") {
        return;
    }
    let has = |tags: &[Tag], name: &str| {
        tags.iter()
            .any(|tag| tag.group1 == "Composite" && tag.name == name)
    };
    if let Some(iso) = tags
        .iter()
        .find(|tag| tag.name == "ISO" && tag.group1 != "Composite")
        .and_then(|tag| tag.value.as_i64())
        && !has(tags, "ISO")
    {
        tags.push(Tag::new("Composite", "Composite", "ISO", Value::Int(iso)));
    }
    if !has(tags, "Lens")
        && let (Some(min), Some(max)) = (
            find_str(tags, "MinFocalLength"),
            find_str(tags, "MaxFocalLength"),
        )
        && let (Some(min), Some(max)) = (parse_mm(&min), parse_mm(&max))
    {
        let text = if (min - max).abs() < 0.01 {
            format!("{min:.1} mm")
        } else {
            format!("{min:.1} - {max:.1} mm")
        };
        tags.push(Tag::new("Composite", "Composite", "Lens", Value::Str(text)));
    }
    if !has(tags, "Rotation")
        && let Some(orientation) = find_str(tags, "Orientation")
    {
        let degrees = match orientation.as_str() {
            "Rotate 90 CW" => 90,
            "Rotate 180" => 180,
            "Rotate 270 CW" => 270,
            _ => 0,
        };
        tags.push(
            Tag::new("Composite", "Composite", "Rotation", Value::Int(degrees))
                .with_print(orientation),
        );
    }
    if !has(tags, "WB_RGGBLevels")
        && let Some(levels) = tags
            .iter()
            .find(|tag| tag.name == "WB_RGGBLevelsAsShot")
            .and_then(|tag| match &tag.value {
                Value::Str(text) => Some(text.clone()),
                _ => None,
            })
        && let Some(values) = parse_levels(&levels)
    {
        tags.push(Tag::new(
            "Composite",
            "Composite",
            "WB_RGGBLevels",
            Value::Str(levels),
        ));
        if values[1] != 0 {
            tags.push(Tag::new(
                "Composite",
                "Composite",
                "RedBalance",
                Value::Float(
                    (values[0] as f64 / values[1] as f64 * 1_000_000.0).round() / 1_000_000.0,
                ),
            ));
        }
        if values[2] != 0 {
            tags.push(Tag::new(
                "Composite",
                "Composite",
                "BlueBalance",
                Value::Float(
                    (values[3] as f64 / values[2] as f64 * 1_000_000.0).round() / 1_000_000.0,
                ),
            ));
        }
    }
}

fn parse_mm(text: &str) -> Option<f64> {
    text.split_whitespace().next()?.parse().ok()
}

fn parse_levels(text: &str) -> Option<[i64; 4]> {
    let values: Vec<i64> = text
        .split_whitespace()
        .filter_map(|value| value.parse().ok())
        .collect();
    values.try_into().ok()
}

fn system_fields(path: &Path, metadata: &fs::Metadata) -> SystemFields {
    #[cfg(unix)]
    use std::os::unix::fs::MetadataExt;

    let file_name = path
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_default();
    let directory = path
        .parent()
        .map(|parent| parent.to_string_lossy().to_string())
        .unwrap_or_default();

    #[cfg(unix)]
    let (file_inode_change_date, file_permissions, file_mode) = (
        format_unix(metadata.ctime(), metadata.ctime_nsec() as u32),
        format_permissions(metadata.mode() & 0o7777, metadata.is_dir()),
        metadata.mode(),
    );
    #[cfg(not(unix))]
    let (file_inode_change_date, file_permissions, file_mode) = {
        let readonly = metadata.permissions().readonly();
        (
            format_datetime(metadata.created().ok()),
            if readonly {
                "-r--r--r--".to_string()
            } else {
                "-rw-rw-rw-".to_string()
            },
            0,
        )
    };

    SystemFields {
        file_name,
        directory,
        file_size: metadata.len(),
        file_modify_date: format_datetime(metadata.modified().ok()),
        file_access_date: format_datetime(metadata.accessed().ok()),
        file_inode_change_date,
        file_permissions,
        file_mode,
        file_type: String::new(),
        file_type_extension: String::new(),
        mime_type: String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn write_temp(name: &str, bytes: &[u8]) -> PathBuf {
        let path = std::env::temp_dir().join(format!("etng-{name}-{}", std::process::id()));
        let mut file = fs::File::create(&path).unwrap();
        file.write_all(bytes).unwrap();
        path
    }

    #[test]
    fn unknown_file_reports_error() {
        let path = write_temp("unknown", b"not an image");
        let report = read_file(&path, &ReadOptions::default());
        assert!(report.error.is_some());
        let _ = fs::remove_file(path);
    }

    #[test]
    fn empty_file_is_safe() {
        let path = write_temp("empty", b"");
        let report = read_file(&path, &ReadOptions::default());
        assert!(report.error.is_some());
        let _ = fs::remove_file(path);
    }
}
