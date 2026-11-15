use std::io::Write;
use std::process::{Command, Stdio};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClipItem {
    pub raw_line: String,
    pub id: String,
    pub preview: String,
    pub is_binary: bool,
    pub is_image: bool,
}

pub(crate) fn parse_cliphist_list(raw: &str) -> Vec<ClipItem> {
    raw.lines()
        .filter(|l| !l.trim().is_empty())
        .filter_map(parse_cliphist_line)
        .collect()
}

fn parse_cliphist_line(line: &str) -> Option<ClipItem> {
    let (id, preview) = line.split_once('\t')?;
    let preview_trimmed = preview.trim();
    let is_binary = preview_trimmed.starts_with("[[ binary data");
    let lower = preview_trimmed.to_ascii_lowercase();
    let is_image = is_binary
        && ["png", "jpg", "jpeg", "gif", "bmp"]
            .iter()
            .any(|ext| lower.contains(ext));
    Some(ClipItem {
        raw_line: line.to_string(),
        id: id.trim().to_string(),
        preview: preview_trimmed.to_string(),
        is_binary,
        is_image,
    })
}

fn run_cliphist_decode(raw_line: &str) -> Result<Vec<u8>, String> {
    let mut decode = Command::new("cliphist")
        .arg("decode")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("Failed to start cliphist: {e}"))?;

    if let Some(mut stdin) = decode.stdin.take() {
        let _ = stdin.write_all(raw_line.as_bytes());
        let _ = stdin.write_all(b"\n");
    }

    let decoded = decode
        .wait_with_output()
        .map_err(|e| format!("cliphist decode failed: {e}"))?;
    if !decoded.status.success() {
        return Err("cliphist decode exited with an error".into());
    }
    Ok(decoded.stdout)
}

pub fn decode_image_thumbnail(
    raw_line: &str,
    max_w: u32,
    max_h: u32,
) -> Option<(u32, u32, Vec<u8>)> {
    let bytes = run_cliphist_decode(raw_line).ok()?;
    if bytes.is_empty() {
        return None;
    }
    let img = image::load_from_memory(&bytes).ok()?;
    let thumb = img.thumbnail(max_w.max(16), max_h.max(16));
    let rgba = thumb.to_rgba8();
    let (w, h) = rgba.dimensions();
    Some((w, h, rgba.into_raw()))
}

pub fn load_entries() -> Vec<ClipItem> {
    let Ok(out) = Command::new("cliphist")
        .arg("list")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
    else {
        return Vec::new();
    };
    if !out.status.success() {
        return Vec::new();
    }
    parse_cliphist_list(&String::from_utf8_lossy(&out.stdout))
}

pub fn copy_cliphist_entry(raw_line: &str) -> Result<(), String> {
    let bytes = run_cliphist_decode(raw_line)?;
    copy_bytes(&bytes)
}

pub fn copy_plain_text(text: &str) -> Result<(), String> {
    copy_bytes(text.as_bytes())
}

fn copy_bytes(bytes: &[u8]) -> Result<(), String> {
    let mut copy = Command::new("wl-copy")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("Failed to start wl-copy: {e}"))?;

    if let Some(mut stdin) = copy.stdin.take() {
        stdin
            .write_all(bytes)
            .map_err(|e| format!("Failed writing to wl-copy: {e}"))?;
    }

    let status = copy
        .wait()
        .map_err(|e| format!("wl-copy wait failed: {e}"))?;
    status
        .success()
        .then_some(())
        .ok_or_else(|| "wl-copy exited with an error".into())
}

pub fn delete_entry(raw_line: &str) -> Result<(), String> {
    let mut child = Command::new("cliphist")
        .arg("delete")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("Failed to start cliphist delete: {e}"))?;

    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(raw_line.as_bytes());
        let _ = stdin.write_all(b"\n");
    }

    let status = child
        .wait()
        .map_err(|e| format!("cliphist delete failed: {e}"))?;
    status
        .success()
        .then_some(())
        .ok_or_else(|| "cliphist delete failed".into())
}

pub fn wipe_history() -> Result<(), String> {
    let status = Command::new("cliphist")
        .arg("wipe")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|e| format!("cliphist wipe failed: {e}"))?;
    status
        .success()
        .then_some(())
        .ok_or_else(|| "cliphist wipe failed".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_cliphist_text_and_binary_lines() {
        let raw = "42\thello world\n41\t[[ binary data 18 KiB png 400x300 ]]\n";
        let items = parse_cliphist_list(raw);
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].id, "42");
        assert_eq!(items[0].preview, "hello world");
        assert!(!items[0].is_binary);
        assert!(!items[0].is_image);
        assert!(items[1].is_binary);
        assert!(items[1].is_image);
    }
}
