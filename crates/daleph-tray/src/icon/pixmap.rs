use super::TARGET_SIZE;

pub(super) fn argb_to_rgba(width: u32, height: u32, argb: &[u8]) -> Option<Vec<u8>> {
    let len = (width as usize)
        .checked_mul(height as usize)?
        .checked_mul(4)?;
    if width == 0 || height == 0 || argb.len() < len {
        return None;
    }
    let mut rgba = Vec::with_capacity(len);
    for px in argb[..len].as_chunks::<4>().0 {
        rgba.extend_from_slice(&[px[1], px[2], px[3], px[0]]);
    }
    Some(rgba)
}

pub(super) fn downscale(width: u32, height: u32, rgba: Vec<u8>, max: u32) -> (u32, u32, Vec<u8>) {
    if width <= max && height <= max {
        return (width, height, rgba);
    }

    let scale = max as f32 / width.max(height) as f32;
    let new_w = ((width as f32 * scale).round() as u32).max(1);
    let new_h = ((height as f32 * scale).round() as u32).max(1);
    let mut out = vec![0u8; new_w as usize * new_h as usize * 4];

    for y in 0..new_h {
        let y0 = y * height / new_h;
        let y1 = ((y + 1) * height).div_ceil(new_h).clamp(y0 + 1, height);
        for x in 0..new_w {
            let x0 = x * width / new_w;
            let x1 = ((x + 1) * width).div_ceil(new_w).clamp(x0 + 1, width);
            let px = sample_box_pixel(&rgba, width, x0..x1, y0..y1);
            let o = (y as usize * new_w as usize + x as usize) * 4;
            out[o..o + 4].copy_from_slice(&px);
        }
    }
    (new_w, new_h, out)
}

fn sample_box_pixel(
    rgba: &[u8],
    width: u32,
    xs: std::ops::Range<u32>,
    ys: std::ops::Range<u32>,
) -> [u8; 4] {
    let (mut r, mut g, mut b, mut a, mut n) = (0u64, 0u64, 0u64, 0u64, 0u64);
    for sy in ys {
        for sx in xs.clone() {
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

pub(super) fn pick_pixmap(widths: &[i32]) -> Option<usize> {
    let target = TARGET_SIZE as i64;
    widths
        .iter()
        .enumerate()
        .filter(|(_, w)| **w > 0)
        .min_by_key(|(_, w)| {
            let w = **w as i64;
            if w >= target {
                w - target
            } else {
                (target - w) * 4
            }
        })
        .map(|(index, _)| index)
}
