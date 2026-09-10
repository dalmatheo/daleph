#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    pub const TRANSPARENT: Color = Color {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 0.0,
    };
    pub const WHITE: Color = Color {
        r: 1.0,
        g: 1.0,
        b: 1.0,
        a: 1.0,
    };
    pub const BLACK: Color = Color {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 1.0,
    };

    pub(crate) fn from_u8(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self {
            r: r as f32 / 255.0,
            g: g as f32 / 255.0,
            b: b as f32 / 255.0,
            a: a as f32 / 255.0,
        }
    }

    pub fn from_hex(hex: &str) -> Option<Self> {
        let hex = hex.trim().trim_start_matches('#');
        match hex.len() {
            3 => parse_short_hex(hex),
            6 => parse_long_hex(hex, false),
            8 => parse_long_hex(hex, true),
            _ => None,
        }
    }

    #[must_use]
    pub fn with_opacity(self, factor: f32) -> Self {
        Color {
            a: (self.a * factor).clamp(0.0, 1.0),
            ..self
        }
    }

    pub fn to_rgba_f32(self) -> (f32, f32, f32, f32) {
        (self.r, self.g, self.b, self.a)
    }
}

fn expand_nibble(c: char) -> Option<f32> {
    let digit = c.to_digit(16)? as u8;
    Some((digit * 16 + digit) as f32 / 255.0)
}

fn parse_channel(pair: &str) -> Option<f32> {
    u8::from_str_radix(pair, 16).ok().map(|v| v as f32 / 255.0)
}

fn parse_short_hex(hex: &str) -> Option<Color> {
    let mut chars = hex.chars();
    Some(Color {
        r: expand_nibble(chars.next()?)?,
        g: expand_nibble(chars.next()?)?,
        b: expand_nibble(chars.next()?)?,
        a: 1.0,
    })
}

fn parse_long_hex(hex: &str, has_alpha: bool) -> Option<Color> {
    let a = if has_alpha {
        parse_channel(&hex[6..8])?
    } else {
        1.0
    };
    Some(Color {
        r: parse_channel(&hex[0..2])?,
        g: parse_channel(&hex[2..4])?,
        b: parse_channel(&hex[4..6])?,
        a,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_short_hex() {
        assert_eq!(
            Color::from_hex("#fff"),
            Some(Color {
                r: 1.0,
                g: 1.0,
                b: 1.0,
                a: 1.0
            })
        );
    }

    #[test]
    fn parses_rgb_hex() {
        let c = Color::from_hex("#ff0000").unwrap();
        assert!((c.r - 1.0).abs() < f32::EPSILON);
        assert!((c.g - 0.0).abs() < f32::EPSILON);
        assert!((c.a - 1.0).abs() < f32::EPSILON);
    }

    #[test]
    fn parses_rgba_hex() {
        let c = Color::from_hex("1e1e2e80").unwrap();
        assert!((c.a - (0x80 as f32 / 255.0)).abs() < f32::EPSILON);
    }

    #[test]
    fn rejects_garbage() {
        assert_eq!(Color::from_hex("not-a-color"), None);
        assert_eq!(Color::from_hex("#12345"), None);
    }

    #[test]
    fn opacity_multiplies_and_clamps() {
        let c = Color {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 0.8,
        }
        .with_opacity(2.0);
        assert!((c.a - 1.0).abs() < f32::EPSILON);
    }
}
