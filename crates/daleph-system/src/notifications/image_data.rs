use zbus::zvariant::{OwnedValue, Structure, Value};

struct RawImageHeader {
    width: usize,
    height: usize,
    stride: usize,
    channels: usize,
    has_alpha: bool,
}

fn value_to_i32(v: &Value<'_>) -> Option<i32> {
    match v {
        Value::I32(n) => Some(*n),
        Value::U32(n) => i32::try_from(*n).ok(),
        Value::I16(n) => Some(*n as i32),
        Value::U16(n) => Some(*n as i32),
        Value::U8(n) => Some(*n as i32),
        _ => None,
    }
}

fn parse_image_header(fields: &[Value<'_>]) -> Option<RawImageHeader> {
    let width = value_to_i32(&fields[0])?;
    let height = value_to_i32(&fields[1])?;
    let rowstride = value_to_i32(&fields[2])?;
    let has_alpha = matches!(fields[3], Value::Bool(true));
    let bits_per_sample = value_to_i32(&fields[4])?;
    let channels = value_to_i32(&fields[5])?;

    let valid = width > 0
        && height > 0
        && width <= 4096
        && height <= 4096
        && bits_per_sample == 8
        && (channels == 3 || channels == 4);
    if !valid {
        return None;
    }

    let (w, h, ch) = (width as usize, height as usize, channels as usize);
    let stride = (rowstride.max(0) as usize).max(w.checked_mul(ch)?);
    Some(RawImageHeader {
        width: w,
        height: h,
        stride,
        channels: ch,
        has_alpha,
    })
}

fn extract_u8_array(field: &Value<'_>) -> Option<Vec<u8>> {
    let Value::Array(arr) = field else {
        return None;
    };
    Some(
        arr.iter()
            .filter_map(|v| match v {
                Value::U8(b) => Some(*b),
                _ => None,
            })
            .collect(),
    )
}

fn unpack_rgba_rows(hdr: &RawImageHeader, raw: &[u8]) -> Vec<u8> {
    let row_bytes = hdr.width * hdr.channels;
    let mut rgba = Vec::with_capacity(hdr.width * hdr.height * 4);
    for y in 0..hdr.height {
        let row = &raw[y * hdr.stride..y * hdr.stride + row_bytes];
        if hdr.channels == 4 && hdr.has_alpha {
            rgba.extend_from_slice(row);
        } else if hdr.channels == 4 {
            for px in row.as_chunks::<4>().0 {
                rgba.extend_from_slice(&[px[0], px[1], px[2], 255]);
            }
        } else {
            for px in row.as_chunks::<3>().0 {
                rgba.extend_from_slice(&[px[0], px[1], px[2], 255]);
            }
        }
    }
    rgba
}

fn parse_image_structure(s: &Structure<'_>) -> Option<(u32, u32, Vec<u8>)> {
    let fields = s.fields();
    if fields.len() < 7 {
        return None;
    }
    let hdr = parse_image_header(fields)?;
    let raw = extract_u8_array(&fields[6])?;
    let needed = hdr
        .stride
        .checked_mul(hdr.height.saturating_sub(1))?
        .checked_add(hdr.width.checked_mul(hdr.channels)?)?;
    if raw.len() < needed {
        return None;
    }
    let rgba = unpack_rgba_rows(&hdr, &raw);
    Some((hdr.width as u32, hdr.height as u32, rgba))
}

pub(super) fn parse_image_data(val: &OwnedValue) -> Option<(u32, u32, Vec<u8>)> {
    let Value::Structure(structure) = &**val else {
        return None;
    };
    parse_image_structure(structure)
}

fn sample_box_pixel(width: u32, rgba: &[u8], x0: u32, x1: u32, y0: u32, y1: u32) -> [u8; 4] {
    let (mut r, mut g, mut b, mut a, mut n) = (0u64, 0u64, 0u64, 0u64, 0u64);
    for sy in y0..y1 {
        for sx in x0..x1 {
            let i = (sy as usize * width as usize + sx as usize) * 4;
            let alpha = rgba[i + 3] as u64;
            r += rgba[i] as u64 * alpha;
            g += rgba[i + 1] as u64 * alpha;
            b += rgba[i + 2] as u64 * alpha;
            a += alpha;
            n += 1;
        }
    }
    let Some(avg_r) = r.checked_div(a) else {
        return [0, 0, 0, 0];
    };
    [
        avg_r as u8,
        g.checked_div(a).unwrap_or(0) as u8,
        b.checked_div(a).unwrap_or(0) as u8,
        a.checked_div(n).unwrap_or(0) as u8,
    ]
}

pub(super) fn downscale_rgba(
    width: u32,
    height: u32,
    rgba: Vec<u8>,
    max_w: u32,
    max_h: u32,
) -> (u32, u32, Vec<u8>) {
    if width <= max_w && height <= max_h {
        return (width, height, rgba);
    }

    let scale = (max_w as f32 / width as f32).min(max_h as f32 / height as f32);
    let new_w = ((width as f32 * scale).round() as u32).max(1);
    let new_h = ((height as f32 * scale).round() as u32).max(1);
    let mut out = vec![0u8; new_w as usize * new_h as usize * 4];

    for y in 0..new_h {
        let y0 = y * height / new_h;
        let y1 = ((y + 1) * height).div_ceil(new_h).clamp(y0 + 1, height);
        for x in 0..new_w {
            let x0 = x * width / new_w;
            let x1 = ((x + 1) * width).div_ceil(new_w).clamp(x0 + 1, width);
            let o = (y as usize * new_w as usize + x as usize) * 4;
            out[o..o + 4].copy_from_slice(&sample_box_pixel(width, &rgba, x0, x1, y0, y1));
        }
    }
    (new_w, new_h, out)
}
