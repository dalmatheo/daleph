use std::fs;

const PAM_FILES: &[&str] = &[
    "/etc/pam.d/greetd",
    "/etc/pam.d/system-local-login",
    "/etc/pam.d/system-login",
    "/etc/pam.d/system-auth",
    "/etc/pam.d/login",
];

pub fn detect_fingerprint_pam() -> bool {
    PAM_FILES
        .iter()
        .filter_map(|path| fs::read_to_string(path).ok())
        .any(|raw| pam_config_has_fprintd(&raw))
}

pub fn pam_config_has_fprintd(raw: &str) -> bool {
    raw.lines().any(|line| {
        let trimmed = line.trim();
        !trimmed.is_empty() && !trimmed.starts_with('#') && trimmed.contains("pam_fprintd")
    })
}

pub fn is_fingerprint_prompt(msg: &str) -> bool {
    let lower = msg.to_ascii_lowercase();
    ["finger", "fprint", "biometric", "swipe", "touch"]
        .iter()
        .any(|kw| lower.contains(kw))
}
