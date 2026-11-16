use crate::actions::detach_session;
use std::process::{Command, Stdio};

pub fn url_encode(input: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut out = String::with_capacity(input.len() + 16);
    for &b in input.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            b' ' => out.push('+'),
            other => {
                out.push('%');
                out.push(HEX[(other >> 4) as usize] as char);
                out.push(HEX[(other & 0x0F) as usize] as char);
            }
        }
    }
    out
}

pub(super) fn detect_direct_url(input: &str) -> Option<String> {
    let trimmed = input.trim();
    if trimmed.is_empty() || trimmed.contains(char::is_whitespace) {
        return None;
    }
    if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        return Some(trimmed.to_string());
    }
    let host = trimmed.split('/').next().unwrap_or("");
    let (domain, tld) = host.rsplit_once('.')?;
    let valid_host = !domain.is_empty()
        && (2..=12).contains(&tld.len())
        && tld.chars().all(|c| c.is_ascii_alphabetic())
        && domain
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '.');
    valid_host.then(|| format!("https://{trimmed}"))
}

pub fn open_url(url: &str) -> Result<(), String> {
    let mut cmd = Command::new("xdg-open");
    cmd.arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    detach_session(&mut cmd);
    cmd.spawn()
        .map(|_| ())
        .map_err(|e| format!("Failed to open URL: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_queries_and_detects_urls() {
        assert_eq!(url_encode("rust iced 144fps"), "rust+iced+144fps");
        assert_eq!(url_encode("c++ & café"), "c%2B%2B+%26+caf%C3%A9");
        assert_eq!(
            detect_direct_url("archlinux.org/packages"),
            Some("https://archlinux.org/packages".into())
        );
        assert_eq!(detect_direct_url("hello world"), None);
    }
}
