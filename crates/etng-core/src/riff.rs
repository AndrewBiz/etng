//! Minimal RIFF/AVI/WAV metadata: INFO text and AVI IDIT dates.

use crate::model::{Tag, Value};

pub fn parse(data: &[u8], wav: bool) -> Vec<Tag> {
    let mut out = Vec::new();
    if data.len() < 12 || &data[0..4] != b"RIFF" {
        return out;
    }
    let form = &data[8..12];
    if (wav && form != b"WAVE") || (!wav && form != b"AVI ") {
        return out;
    }
    let mut date = None;
    let mut time = None;
    walk(&data[12..], &mut out, &mut date, &mut time, 0);
    if let (Some(date), Some(time)) = (date.as_deref(), time.as_deref())
        && !out.iter().any(|tag| tag.name == "DateTimeOriginal")
        && let Some(combined) = combine(date, time)
    {
        out.push(Tag::new(
            "RIFF",
            "RIFF",
            "DateTimeOriginal",
            Value::Str(combined),
        ));
    }
    out
}

fn walk(
    data: &[u8],
    out: &mut Vec<Tag>,
    date: &mut Option<String>,
    time: &mut Option<String>,
    depth: usize,
) {
    if depth > 4 {
        return;
    }
    let mut pos = 0usize;
    while pos + 8 <= data.len() {
        let id = &data[pos..pos + 4];
        let size = u32::from_le_bytes([data[pos + 4], data[pos + 5], data[pos + 6], data[pos + 7]])
            as usize;
        let Some(payload) = data.get(pos + 8..pos + 8 + size) else {
            break;
        };
        match id {
            b"LIST" if payload.len() >= 4 => {
                let kind = &payload[..4];
                if kind != b"movi" {
                    walk(&payload[4..], out, date, time, depth + 1);
                }
            }
            b"IDIT" => {
                if let Some(value) = parse_idit(payload) {
                    out.push(Tag::new(
                        "RIFF",
                        "RIFF",
                        "DateTimeOriginal",
                        Value::Str(value),
                    ));
                }
            }
            b"ICRD" => {
                if let Some(value) = text(payload) {
                    *date = Some(value.clone());
                    out.push(Tag::new("RIFF", "RIFF", "DateCreated", Value::Str(value)));
                }
            }
            b"ITIM" | b"etim" => {
                if let Some(value) = text(payload) {
                    *time = Some(value.clone());
                    out.push(Tag::new("RIFF", "RIFF", "TimeCreated", Value::Str(value)));
                }
            }
            _ => {}
        }
        pos += 8 + size + (size & 1);
    }
}

fn text(payload: &[u8]) -> Option<String> {
    let value = String::from_utf8_lossy(payload)
        .trim_end_matches('\0')
        .trim()
        .to_string();
    (!value.is_empty()).then_some(value)
}

fn parse_idit(payload: &[u8]) -> Option<String> {
    let raw = text(payload)?;
    let date = chrono::NaiveDateTime::parse_from_str(&raw, "%a %b %d %H:%M:%S %Y").ok()?;
    Some(date.format("%Y:%m:%d %H:%M:%S").to_string())
}

fn combine(date: &str, time: &str) -> Option<String> {
    let date = date.replace('-', ":");
    let time = time.split('.').next().unwrap_or(time);
    Some(format!("{date} {time}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chunk(id: &[u8; 4], payload: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(id);
        out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        out.extend_from_slice(payload);
        if !payload.len().is_multiple_of(2) {
            out.push(0);
        }
        out
    }

    #[test]
    fn reads_wav_info_date_and_time() {
        let mut info = b"INFO".to_vec();
        info.extend(chunk(b"ICRD", b"2003-08-02\0"));
        info.extend(chunk(b"etim", b"12:41:22.000\0"));
        let mut data = b"RIFF\0\0\0\0WAVE".to_vec();
        data.extend(chunk(b"LIST", &info));
        let tags = parse(&data, true);
        assert!(tags.iter().any(|t| t.name == "DateTimeOriginal" && t.value.display() == "2003:08:02 12:41:22"));
        assert!(
            tags.iter()
                .any(|t| t.name == "DateCreated" && t.value.display() == "2003-08-02")
        );
    }

    #[test]
    fn reads_avi_idit() {
        let mut hdrl = b"hdrl".to_vec();
        hdrl.extend(chunk(b"IDIT", b"SUN AUG 20 18:43:07 2006\n\0"));
        let mut data = b"RIFF\0\0\0\0AVI ".to_vec();
        data.extend(chunk(b"LIST", &hdrl));
        let tags = parse(&data, false);
        assert_eq!(tags[0].name, "DateTimeOriginal");
        assert_eq!(tags[0].value.display(), "2006:08:20 18:43:07");
    }
}
