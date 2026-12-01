use std::ffi::CString;

#[derive(Debug, Clone, Default)]
pub(super) struct ClockDisplay {
    pub time: String,
    pub date: String,
}

pub(super) fn current_clock(clock_24h: bool) -> ClockDisplay {
    let time_fmt = if clock_24h { "%H:%M" } else { "%I:%M %p" };
    let Some(tm) = local_now() else {
        return ClockDisplay {
            time: "--:--".into(),
            date: String::new(),
        };
    };
    ClockDisplay {
        time: format_tm(time_fmt, &tm),
        date: format_tm("%A, %d %B", &tm),
    }
}

fn local_now() -> Option<libc::tm> {
    // SAFETY: `tm` is initialized to zero and filled by `localtime_r`.
    unsafe {
        let now = libc::time(std::ptr::null_mut());
        let mut tm: libc::tm = std::mem::zeroed();
        (!libc::localtime_r(&now, &mut tm).is_null()).then_some(tm)
    }
}

fn format_tm(fmt: &str, tm: &libc::tm) -> String {
    let Ok(c_fmt) = CString::new(fmt) else {
        return String::new();
    };
    let mut buf = [0u8; 128];
    // SAFETY: `strftime` writes at most `buf.len()` bytes.
    let n = unsafe {
        libc::strftime(
            buf.as_mut_ptr().cast::<libc::c_char>(),
            buf.len(),
            c_fmt.as_ptr(),
            tm,
        )
    };
    String::from_utf8_lossy(&buf[..n]).into_owned()
}

pub(super) fn read_hostname() -> String {
    std::fs::read_to_string("/etc/hostname")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "daleph".into())
}
