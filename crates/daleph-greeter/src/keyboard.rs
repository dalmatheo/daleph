use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyboardLayout {
    pub layout: String,
    pub variant: String,
    pub label: String,
}

impl KeyboardLayout {
    pub fn new(layout: &str, variant: &str) -> Self {
        let layout = layout.trim().to_ascii_lowercase();
        let variant = variant.trim().to_string();
        let label = format_layout_label(&layout, &variant);
        Self {
            layout,
            variant,
            label,
        }
    }

    pub fn parse_spec(spec: &str) -> Option<Self> {
        let trimmed = spec.trim();
        if trimmed.is_empty() {
            return None;
        }
        if let Some((lay, rest)) = trimmed.split_once('(') {
            let var = rest.strip_suffix(')').unwrap_or(rest);
            return Some(Self::new(lay, var));
        }
        if let Some((lay, var)) = trimmed.split_once(':') {
            return Some(Self::new(lay, var));
        }
        Some(Self::new(trimmed, ""))
    }
}

fn format_layout_label(layout: &str, variant: &str) -> String {
    let base = layout.to_ascii_uppercase();
    if variant.is_empty() {
        base
    } else {
        format!("{base} ({})", variant.to_ascii_uppercase())
    }
}

pub fn build_layout_list(
    configured: &[String],
    system_default: KeyboardLayout,
) -> Vec<KeyboardLayout> {
    let mut out = Vec::new();
    for spec in configured {
        if let Some(entry) = KeyboardLayout::parse_spec(spec) {
            push_unique_layout(&mut out, entry);
        }
    }
    if out.is_empty() {
        let is_us = system_default.layout == "us" && system_default.variant.is_empty();
        out.push(system_default);
        if !is_us {
            out.push(KeyboardLayout::new("us", ""));
        }
    }
    out
}

fn push_unique_layout(out: &mut Vec<KeyboardLayout>, cand: KeyboardLayout) {
    if !cand.layout.is_empty()
        && !out
            .iter()
            .any(|l| l.layout == cand.layout && l.variant == cand.variant)
    {
        out.push(cand);
    }
}

pub fn detect_system_layout() -> KeyboardLayout {
    if let Ok(raw) = fs::read_to_string("/etc/vconsole.conf") {
        if let Some(layout) = parse_vconsole_conf(&raw) {
            return layout;
        }
    }
    detect_xorg_layout()
        .or_else(detect_localectl_layout)
        .unwrap_or_else(|| KeyboardLayout::new("us", ""))
}

pub fn parse_vconsole_conf(raw: &str) -> Option<KeyboardLayout> {
    let mut xkb_layout = None;
    let mut xkb_variant = String::new();
    let mut keymap = None;
    for line in raw.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let val = v.trim().trim_matches('"').trim_matches('\'');
        match k.trim() {
            "XKBLAYOUT" if !val.is_empty() => xkb_layout = Some(val.to_string()),
            "XKBVARIANT" => xkb_variant = val.to_string(),
            "KEYMAP" if !val.is_empty() => keymap = Some(val.to_string()),
            _ => {}
        }
    }
    if let Some(lay) = xkb_layout {
        return first_xkb_pair(&lay, &xkb_variant);
    }
    keymap.as_deref().and_then(keymap_to_xkb)
}

fn first_xkb_pair(layouts: &str, variants: &str) -> Option<KeyboardLayout> {
    let lay = layouts.split(',').next()?.trim();
    if lay.is_empty() {
        return None;
    }
    let var = variants.split(',').next().unwrap_or("").trim();
    Some(KeyboardLayout::new(lay, var))
}

pub fn keymap_to_xkb(keymap: &str) -> Option<KeyboardLayout> {
    const TABLE: &[(&str, &str, &str)] = &[
        ("fr-bepo", "fr", "bepo"),
        ("fr-latin9", "fr", "latin9"),
        ("fr-latin1", "fr", ""),
        ("fr-pc", "fr", ""),
        ("fr_CH", "ch", "fr"),
        ("de_CH", "ch", "de"),
        ("uk", "gb", ""),
        ("de-latin1", "de", ""),
        ("us-intl", "us", "intl"),
        ("dvorak", "us", "dvorak"),
        ("jp106", "jp", ""),
        ("br-abnt2", "br", ""),
        ("cf", "ca", ""),
    ];
    let k = keymap.trim();
    if k.is_empty() {
        return None;
    }
    for &(name, lay, var) in TABLE {
        if k.eq_ignore_ascii_case(name) {
            return Some(KeyboardLayout::new(lay, var));
        }
    }
    let prefix = k.split(['-', '_']).next().unwrap_or(k);
    (!prefix.is_empty()).then(|| KeyboardLayout::new(prefix, ""))
}

fn detect_xorg_layout() -> Option<KeyboardLayout> {
    let dir = Path::new("/etc/X11/xorg.conf.d");
    let entries = fs::read_dir(dir).ok()?;
    for entry in entries.filter_map(Result::ok) {
        if entry.path().extension().and_then(|e| e.to_str()) == Some("conf") {
            if let Ok(raw) = fs::read_to_string(entry.path()) {
                if let Some(found) = parse_xorg_conf(&raw) {
                    return Some(found);
                }
            }
        }
    }
    None
}

pub(crate) fn parse_xorg_conf(raw: &str) -> Option<KeyboardLayout> {
    let mut lay = None;
    let mut var = String::new();
    for line in raw.lines().map(str::trim) {
        if line.contains("\"XkbLayout\"") {
            lay = line.split('"').nth(3).map(str::to_string);
        } else if line.contains("\"XkbVariant\"") {
            var = line.split('"').nth(3).unwrap_or("").to_string();
        }
    }
    first_xkb_pair(lay.as_deref()?, &var)
}

fn detect_localectl_layout() -> Option<KeyboardLayout> {
    let out = Command::new("localectl")
        .arg("status")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| parse_localectl_status(&String::from_utf8_lossy(&out.stdout)))
        .flatten()
}

pub(crate) fn parse_localectl_status(raw: &str) -> Option<KeyboardLayout> {
    let mut x11_lay = None;
    let mut x11_var = String::new();
    let mut vc_keymap = None;
    for line in raw.lines().map(str::trim) {
        if let Some(v) = line.strip_prefix("X11 Layout:") {
            x11_lay = Some(v.trim().to_string());
        } else if let Some(v) = line.strip_prefix("X11 Variant:") {
            x11_var = v.trim().to_string();
        } else if let Some(v) = line.strip_prefix("VC Keymap:") {
            vc_keymap = Some(v.trim().to_string());
        }
    }
    x11_lay
        .as_deref()
        .and_then(|l| first_xkb_pair(l, &x11_var))
        .or_else(|| vc_keymap.as_deref().and_then(keymap_to_xkb))
}
