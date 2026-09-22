use std::fmt::Display;

#[cfg(feature = "ansi")]
use crate::color::ansi::{Bg, Fg};


include!("color_table.rs");

const BYTE_TO_F32: [f32; 256] = {
    let mut array = [0f32; 256];
    let mut i = 0usize;
    while i < 256 {
        array[i] = (i as f32) / 255.0;
        i += 1;
    }
    array
};

const HEX_CHARS_UPPER: [u8; 16] = [
    b'0', b'1', b'2', b'3',
    b'4', b'5', b'6', b'7',
    b'8', b'9', b'A', b'B',
    b'C', b'D', b'E', b'F',
];

const HEX_CHARS_LOWER: [u8; 16] = [
    b'0', b'1', b'2', b'3',
    b'4', b'5', b'6', b'7',
    b'8', b'9', b'a', b'b',
    b'c', b'd', b'e', b'f',
];

const BYTE_HEX_UPPER: [[u8; 2]; 256] = {
    const fn byte_hex_upper(byte: u8) -> [u8; 2] {
        [
            HEX_CHARS_UPPER[(byte >> 4) as usize],
            HEX_CHARS_UPPER[(byte & 0xF) as usize],
        ]
    }
    let mut array = [[0u8; 2]; 256];
    let mut i = 0usize;
    while i < array.len() {
        array[i] = byte_hex_upper(i as u8);
        i += 1;
    }
    array
};

const BYTE_HEX_LOWER: [[u8; 2]; 256] = {
    const fn byte_hex_lower(byte: u8) -> [u8; 2] {
        [
            HEX_CHARS_LOWER[(byte >> 4) as usize],
            HEX_CHARS_LOWER[(byte & 0xF) as usize],
        ]
    }
    let mut array = [[0u8; 2]; 256];
    let mut i = 0usize;
    while i < array.len() {
        array[i] = byte_hex_lower(i as u8);
        i += 1;
    }
    array
};

#[must_use]
#[inline(always)]
const fn byte_to_hex(upper: bool, value: u8) -> [u8; 2] {
    if upper {
        BYTE_HEX_UPPER[value as usize]
    } else {
        BYTE_HEX_LOWER[value as usize]
    }
}

#[must_use]
#[inline(always)]
const fn byte_to_f32(value: u8) -> f32 {
    BYTE_TO_F32[value as usize]
}

#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct RgbHex([u8; 6]);

impl RgbHex {
    #[must_use]
    #[inline(always)]
    pub const fn to_array(self) -> [u8; 6] {
        self.0
    }

    #[must_use]
    #[inline(always)]
    pub const fn as_str(&self) -> &str {
        let ptr = self.0.as_ptr();
        let slice = unsafe { std::slice::from_raw_parts(ptr, 6) };
        unsafe { str::from_utf8_unchecked(slice) }
    }

    pub const fn eq(self, other: Self) -> bool {
        let [a0, a1, a2, a3, a4, a5] = self.0;
        let [b0, b1, b2, b3, b4, b5] = other.0;
           a0 == b0
        && a1 == b1
        && a2 == b2
        && a3 == b3
        && a4 == b4
        && a5 == b5
    }
}

impl std::fmt::Display for RgbHex {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        <str as std::fmt::Display>::fmt(self.as_str(), f)
    }
}

impl std::fmt::Debug for RgbHex {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        <str as std::fmt::Debug>::fmt(self.as_str(), f)
    }
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Hsl {
    pub hue: f32,
    pub saturation: f32,
    pub luminance: f32,
}

#[must_use]
#[inline(always)]
pub const fn hsl(hue: f32, saturation: f32, luminance: f32) -> Hsl {
    Hsl {
        hue,
        saturation,
        luminance,
    }
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

#[must_use]
#[inline(always)]
pub const fn rgb(r: u8, g: u8, b: u8) -> Rgb {
    Rgb { r, g, b }
}

macro_rules! pretend_use {
    ($($_:tt)*) => {};
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct HtmlColorRow {
    pub readable_name: &'static str,
    pub pascal_name: &'static str,
    pub lower_snake_name: &'static str,
    pub upper_snake_name: &'static str,
    pub lower_html_name: &'static str,
    pub upper_html_name: &'static str,
    pub hex_upper: &'static str,
    pub value: Rgb,
}

macro_rules! rgb_color_consts {
    ($({
        $readable_name:literal
        $pascal_name:ident
        $rgb_hex:literal
        RGB($r:literal, $g:literal, $b:literal)
    })+) => {
        paste::paste!{
            impl Rgb {
                pub const HTML_COLOR_COUNT: usize = {
                    let mut total = 0usize;
                    $(
                        pretend_use!{$r}
                        total += 1;
                    )*
                    total
                };

                $(
                    pub const [< $pascal_name:snake:upper >]: Self = Rgb::new($r, $g, $b);
                )+

                pub const HTML_COLOR_TABLE: [HtmlColorRow; 140] = [
                    $(
                        HtmlColorRow {
                            readable_name: $readable_name,
                            pascal_name: stringify!($pascal_name),
                            lower_snake_name: stringify!([< $pascal_name:snake:lower >]),
                            upper_snake_name: stringify!([< $pascal_name:snake:upper >]),
                            lower_html_name: stringify!([< $pascal_name:camel:lower >]),
                            upper_html_name: stringify!([< $pascal_name:camel:upper >]),
                            hex_upper: $rgb_hex,
                            value: Rgb::new($r, $g, $b),
                        },
                    )*
                ];
            }
        }
    };
}

html_colors_table!(rgb_color_consts);

impl Rgb {

    #[must_use]
    #[inline(always)]
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    #[must_use]
    #[inline(always)]
    pub const fn gray(level: u8) -> Self {
        Self::new(level, level, level)
    }

    #[must_use]
    #[inline(always)]
    pub const fn average_gray(self) -> Self {
        let r = self.r;
        let g = self.g;
        let b = self.b;
        let gray = (r as u16 + g as u16 + b as u16) / 3;
        Self::gray(gray as u8)
    }

    #[must_use]
    #[inline(always)]
    pub const fn red(red: u8) -> Self {
        Self::new(red, 0, 0)
    }

    #[must_use]
    #[inline(always)]
    pub const fn green(green: u8) -> Self {
        Self::new(0, green, 0)
    }

    #[must_use]
    #[inline(always)]
    pub const fn blue(blue: u8) -> Self {
        Self::new(0, 0, blue)
    }

    #[must_use]
    #[inline(always)]
    pub const fn is_gray(self) -> bool {
        self.r == self.g && self.g == self.b
    }

    #[must_use]
    pub const fn is_near_gray(self, max_difference: u8) -> bool {
        self.r.abs_diff(self.g) <= max_difference
        && self.r.abs_diff(self.b) <= max_difference
        && self.g.abs_diff(self.b) <= max_difference
    }

    #[must_use]
    #[inline(always)]
    pub const fn invert(self) -> Self {
        Self::new(
            255 - self.r,
            255 - self.g,
            255 - self.b,
        )
    }

    /// Converts a `Display` value into an ansi foreground text formatter.
    #[cfg(feature = "ansi")]
    #[must_use]
    #[inline(always)]
    pub const fn fg<T: Display>(self, value: T) -> Fg<T> {
        Fg(value, self)
    }

    /// Converts a `Display` value into an ansi background text formatter.
    #[cfg(feature = "ansi")]
    #[must_use]
    #[inline(always)]
    pub const fn bg<T: Display>(self, value: T) -> Bg<T> {
        Bg(value, self)
    }

    #[must_use]
    #[inline(always)]
    pub const fn to_normalized(self) -> (f32, f32, f32) {
        (
            byte_to_f32(self.r),
            byte_to_f32(self.b),
            byte_to_f32(self.g),
        )
    }

    #[must_use]
    #[inline(always)]
    pub const fn from_normalized(rgb: (f32, f32, f32)) -> Self {
        let r = (rgb.0.clamp(0.0, 1.0) * 255.0) as u8;
        let g = (rgb.1.clamp(0.0, 1.0) * 255.0) as u8;
        let b = (rgb.2.clamp(0.0, 1.0) * 255.0) as u8;
        Self { r, g, b }
    }

    /// Converts an [Rgb] into a [Vec3]. X, Y, and Z will be normalized values from 0 to 1,
    /// where `0u8` becomes `0.0f32` and `255u8` becomes `1.0f32`.
    /// 
    /// [Vec3]: glam::Vec3
    #[cfg(feature = "glam")]
    #[must_use]
    #[inline(always)]
    pub const fn to_vec3(self) -> glam::Vec3 {
        let (r, g, b) = self.to_normalized();
        glam::Vec3::new(r, g, b)
    }

    /// Creates an [Rgb] from a [Vec3]. X, Y, and Z is expected to be values from 0 to 1.
    /// 
    /// [Vec3]: glam::Vec3
    #[cfg(feature = "glam")]
    #[must_use]
    #[inline(always)]
    pub const fn from_vec3(vec: glam::Vec3) -> Self {
        Self::from_normalized((vec.x, vec.y, vec.z))
    }

    #[must_use]
    #[inline(always)]
    pub const fn to_hex_array(self) -> [u8; 6] {
        unsafe {
            std::mem::transmute([
                byte_to_hex(true, self.r),
                byte_to_hex(true, self.b),
                byte_to_hex(true, self.g),
            ])
        }
    }

    #[must_use]
    pub const fn to_hsl(self) -> Hsl {
        let (r, g, b) = self.to_normalized();
        let min = r.min(g.min(b));
        let max = r.max(g.max(b));
        let luminance = (min + max) * 0.5;
        let (saturation, hue) = if self.is_gray() {
            (0.0, 0.0)
        } else {
            (   
                // Luminance
                if luminance <= 0.5 {
                    (max - min) / (max + min)
                } else {
                    (max - min) / (2.0 - max - min)
                },
                // Hue
                if r == max {
                    (g - b) / (max - min)
                } else if g == max {
                    2.0 + (b - r) / (max - min)
                } else {
                    4.0 + (r - g) / (max - min)
                }
            )
        };
        let hue = hue * 60.0;
        let hue = if hue < 0.0 {
            hue + 360.0
        } else {
            hue
        };
        Hsl {
            hue,
            saturation,
            luminance,
        }
    }
}

impl Display for Rgb {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Rgb({}, {}, {})", self.r, self.g, self.b)
    }
}
