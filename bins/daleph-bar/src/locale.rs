use std::ffi::{c_char, CStr, CString};
use std::sync::OnceLock;

pub fn init() {
    let empty = CString::default();
    // SAFETY: called once at startup, single-threaded; valid C string.
    unsafe {
        libc::setlocale(libc::LC_TIME, empty.as_ptr());
    }
}

fn local_now() -> Option<libc::tm> {
    // SAFETY: `tm` is plain data filled in by `localtime_r`.
    unsafe {
        let now = libc::time(std::ptr::null_mut());
        let mut tm: libc::tm = std::mem::zeroed();
        if libc::localtime_r(&now, &mut tm).is_null() {
            None
        } else {
            Some(tm)
        }
    }
}

fn format_tm(format: &str, tm: &libc::tm) -> String {
    let Ok(format) = CString::new(format) else {
        return String::new();
    };
    let mut buf = [0u8; 128];
    // SAFETY: strftime writes at most `buf.len()` bytes and returns the count.
    let len = unsafe {
        libc::strftime(
            buf.as_mut_ptr() as *mut c_char,
            buf.len(),
            format.as_ptr(),
            tm,
        )
    };
    String::from_utf8_lossy(&buf[..len]).into_owned()
}

fn capitalize(s: String) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => s,
    }
}

fn query_langinfo(item: libc::nl_item) -> String {
    // SAFETY: nl_langinfo returns a valid C string (or null).
    unsafe {
        let ptr = libc::nl_langinfo(item);
        if ptr.is_null() {
            String::new()
        } else {
            CStr::from_ptr(ptr).to_string_lossy().into_owned()
        }
    }
}

fn time_format() -> &'static str {
    static FORMAT: OnceLock<String> = OnceLock::new();
    FORMAT.get_or_init(|| {
        let ampm = match query_langinfo(libc::T_FMT_AMPM) {
            f if f.is_empty() => "%I:%M:%S %p".to_string(),
            f => f,
        };
        let mut format = query_langinfo(libc::T_FMT);
        if format.is_empty() {
            format = "%H:%M:%S".to_string();
        }
        format
            .replace("%T", "%H:%M:%S")
            .replace("%r", &ampm)
            .replace(":%S", "")
    })
}

pub fn current_time() -> String {
    local_now()
        .map(|tm| format_tm(time_format(), &tm))
        .unwrap_or_default()
}

pub fn today() -> (i32, u32, u32) {
    match local_now() {
        Some(tm) => (tm.tm_year + 1900, tm.tm_mon as u32 + 1, tm.tm_mday as u32),
        None => (1970, 1, 1),
    }
}

pub fn month_title(year: i32, month: u32) -> String {
    // SAFETY: plain-data struct, all-zero is a valid value.
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    tm.tm_year = year - 1900;
    tm.tm_mon = month as i32 - 1;
    tm.tm_mday = 1;
    capitalize(format_tm("%B %Y", &tm))
}

pub fn weekday_short(weekday: u32) -> &'static str {
    static WEEKDAYS: OnceLock<[String; 7]> = OnceLock::new();
    let names = WEEKDAYS.get_or_init(|| {
        std::array::from_fn(|day| {
            // SAFETY: plain-data struct, all-zero is a valid value.
            let mut tm: libc::tm = unsafe { std::mem::zeroed() };
            tm.tm_wday = day as i32;
            capitalize(format_tm("%a", &tm)).chars().take(2).collect()
        })
    });
    &names[(weekday % 7) as usize]
}

pub fn week_starts_on_sunday() -> bool {
    let value = ["LC_ALL", "LC_TIME", "LANG"]
        .iter()
        .filter_map(|key| std::env::var(key).ok())
        .find(|v| !v.is_empty());

    let territory = value
        .as_deref()
        .and_then(|v| v.split(['.', '@']).next())
        .and_then(|v| v.split('_').nth(1));

    matches!(
        territory,
        Some(
            "US" | "CA"
                | "MX"
                | "BR"
                | "JP"
                | "IL"
                | "IN"
                | "PH"
                | "KR"
                | "TW"
                | "ZA"
                | "SA"
                | "AR"
        )
    )
}
