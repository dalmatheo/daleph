pub fn format_number(val: f64) -> String {
    let clean = if val.abs() < 1e-12 { 0.0 } else { val };
    if clean.fract().abs() < 1e-10 && clean.abs() < 1e15 {
        format!("{}", clean.round() as i64)
    } else if clean.abs() >= 1e12 || (clean != 0.0 && clean.abs() < 1e-6) {
        format!("{clean:.6e}")
    } else {
        let s = format!("{clean:.10}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

pub(super) fn format_detail(expr: &str, value: f64, formatted: &str) -> String {
    if value.fract().abs() < 1e-10 && value >= 0.0 && value <= u64::MAX as f64 {
        let int_val = value.round() as u64;
        if (16..=0xFFFF_FFFF).contains(&int_val) {
            return format!("{expr} = {formatted}  (0x{int_val:X})  ·  Enter to copy");
        }
    }
    format!("{expr} = {formatted}  ·  Enter to copy")
}
