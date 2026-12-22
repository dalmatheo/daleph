use super::{map_io_err, WallpaperError};
use crate::config::GreeterConfig;
use std::fs;
use std::io::ErrorKind;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

pub(super) fn write_background_config(
    config_path: &Path,
    value: Option<&str>,
) -> Result<(), WallpaperError> {
    let raw = match fs::read_to_string(config_path) {
        Ok(content) => content,
        Err(e) if e.kind() == ErrorKind::NotFound => "{\n}\n".to_string(),
        Err(e) => return Err(map_io_err(config_path, &e, "Failed reading config")),
    };
    let updated = update_background_in_jsonc(&raw, value).map_err(WallpaperError::Message)?;
    if let Some(parent) = config_path.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent)
            .map_err(|e| map_io_err(parent, &e, "Failed creating config directory"))?;
    }
    fs::write(config_path, updated)
        .map_err(|e| map_io_err(config_path, &e, "Failed writing config"))?;
    let _ = fs::set_permissions(config_path, fs::Permissions::from_mode(0o644));
    Ok(())
}

pub fn update_background_in_jsonc(raw: &str, value: Option<&str>) -> Result<String, String> {
    let encoded = match value {
        Some(v) => serde_json::to_string(v).map_err(|e| format!("encode path: {e}"))?,
        None => "null".to_string(),
    };
    let updated = replace_background_line(raw, &encoded)
        .unwrap_or_else(|| insert_background_key(raw, &encoded));
    json5::from_str::<GreeterConfig>(&updated)
        .map_err(|e| format!("invalid greeter.jsonc: {e}"))?;
    Ok(updated)
}

fn replace_background_line(raw: &str, encoded: &str) -> Option<String> {
    let mut offset = 0;
    for chunk in raw.split_inclusive('\n') {
        if let Some(new_line) = rewrite_bg_key_line(chunk, encoded) {
            let mut out = String::with_capacity(raw.len() + encoded.len());
            out.push_str(&raw[..offset]);
            out.push_str(&new_line);
            out.push_str(&raw[offset + chunk.len()..]);
            return Some(out);
        }
        offset += chunk.len();
    }
    None
}

fn rewrite_bg_key_line(line: &str, encoded: &str) -> Option<String> {
    let (body, nl) = match line.strip_suffix('\n') {
        Some(b) => (b, "\n"),
        None => (line, ""),
    };
    let trimmed = body.trim_start();
    if trimmed.starts_with("//") {
        return None;
    }
    let after_key = ["\"background\"", "'background'", "background"]
        .iter()
        .find_map(|k| trimmed.strip_prefix(k))?;
    let after_colon = after_key.trim_start().strip_prefix(':')?;
    let colon_pos = body.len() - after_colon.len();
    let val_start = colon_pos + (after_colon.len() - after_colon.trim_start().len());
    let val_end = val_start + value_end_offset(&body[val_start..]);
    Some(format!(
        "{}{}{}{nl}",
        &body[..val_start],
        encoded,
        &body[val_end..]
    ))
}

fn value_end_offset(rest: &str) -> usize {
    let mut quote: Option<char> = None;
    let mut escaped = false;
    let mut prev = '\0';
    for (i, ch) in rest.char_indices() {
        if let Some(q) = quote {
            advance_quoted(ch, q, &mut quote, &mut escaped);
        } else if ch == '"' || ch == '\'' {
            quote = Some(ch);
        } else if ch == ',' || ch == '}' || (ch == '/' && prev == '/') {
            return if ch == '/' { i - 1 } else { i };
        }
        prev = ch;
    }
    rest.len()
}

fn advance_quoted(ch: char, q: char, quote: &mut Option<char>, escaped: &mut bool) {
    if *escaped {
        *escaped = false;
    } else if ch == '\\' {
        *escaped = true;
    } else if ch == q {
        *quote = None;
    }
}

fn insert_background_key(raw: &str, encoded: &str) -> String {
    let Some(open) = raw.find('{') else {
        return format!("{{\n  \"background\": {encoded}\n}}\n");
    };
    let after = &raw[open + 1..];
    let sep = if after.trim_start().starts_with('}') {
        ""
    } else {
        ","
    };
    format!(
        "{}\n  \"background\": {encoded}{sep}{}",
        &raw[..=open],
        after
    )
}
