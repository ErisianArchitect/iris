use std::fmt::Display;

#[cfg(feature = "ansi")]
use crate::color::ansi::{Bg, Fg};

use crate::util::{
    substr_unchecked,
};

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

#[must_use]
const fn is_hex_bytes(bytes: &[u8]) -> bool {
    let mut i = 0;
    while i < bytes.len() {
        if !bytes[i].is_ascii_hexdigit() {
            return false;
        }
        i += 1;
    }
    true
}

#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct RgbHex([u8; 6]);

#[repr(C)]
#[derive(Clone, Copy)]
struct HexPairsRgb {
    r: [u8; 2],
    g: [u8; 2],
    b: [u8; 2],
}

impl HexPairsRgb {
    #[must_use]
    #[inline(always)]
    pub const fn to_bytes(self) -> [u8; 6] {
        unsafe { ::core::mem::transmute(self) }
    }
}

impl RgbHex {
    pub const fn from_str(s: &str) -> RgbHex {
        if s.len() != 6 || !is_hex_bytes(s.as_bytes()) {
            panic!("Invalid hex.");
        }
        let mut hex = RgbHex([0u8; 6]);
        hex.0.copy_from_slice(s.as_bytes());
        hex
    }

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

    #[must_use]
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

    #[must_use]
    #[inline]
    pub const fn from_rgb(rgb: Rgb) -> Self {
        Self(HexPairsRgb {
            r: byte_to_hex(true, rgb.r),
            g: byte_to_hex(true, rgb.g),
            b: byte_to_hex(true, rgb.b),
        }.to_bytes())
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

/// This represents the min and max lengths and everything
/// in-between of all HTML color names.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum HtmlColorNameLen {
    _3 = 3, _4 = 4,
    _5 = 5, _6 = 6, _7 = 7, _8 = 8,
    _9 = 9, _10 = 10, _11 = 11, _12 = 12,
    _13 = 13, _14 = 14, _15 = 15, _16 = 16,
    _17 = 17, _18 = 18, _19 = 19, _20 = 20,
    _21 = 21, _22 = 22,
}

impl HtmlColorNameLen {
    pub const MIN: usize = Self::_3 as usize;
    pub const MAX: usize = Self::_22 as usize;
    #[must_use]
    #[inline(always)]
    pub const unsafe fn new_unchecked(len: u8) -> Self {
        unsafe { ::core::mem::transmute(len) }
    }

    #[must_use]
    #[inline(always)]
    pub const fn len(self) -> usize {
        self as usize
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct HtmlColorName {
    bytes: [u8; 23],
    len: HtmlColorNameLen,
}

impl HtmlColorName {
    #[must_use]
    pub const fn new(name: &str) -> Self {
        if name.len() < HtmlColorNameLen::MIN
        || name.len() > HtmlColorNameLen::MAX {
            panic!("Name either too short or too long. Check HtmlColorNameLen::MIN and MAX.");
        }
        let mut new_name = Self {
            bytes: [0u8; 23],
            len: unsafe { HtmlColorNameLen::new_unchecked(name.len() as u8) },
        };
        unsafe {
            ::core::ptr::copy(name.as_ptr(), new_name.bytes.as_mut_ptr(), name.len());
        }
        new_name
    }

    #[must_use]
    #[inline(always)]
    pub const fn len(&self) -> usize {
        self.len.len()
    }

    #[must_use]
    pub const fn as_str(&self) -> &str {
        let len = self.len();
        unsafe {
            let bytes = ::core::slice::from_raw_parts(self.bytes.as_ptr(), len);
            str::from_utf8_unchecked(bytes)
        }
    }
}

impl std::fmt::Debug for HtmlColorName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HtmlColorName").field("name", &self.as_str()).field("len", &self.len).finish()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct HtmlColorRow {
    pub readable_name: HtmlColorName,
    pub pascal_name: HtmlColorName,
    pub lower_snake_name: HtmlColorName,
    pub upper_snake_name: HtmlColorName,
    pub lower_html_name: HtmlColorName,
    pub upper_html_name: HtmlColorName,
    pub hex_upper: RgbHex,
    pub value: Rgb,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum NameFormat {
    Readable,
    Snake,
    Alpha,
}

const fn cmp_ascii_alpha_case_insensitive(a: u8, b: u8) -> std::cmp::Ordering {
    let a = a.to_ascii_lowercase();
    let b = b.to_ascii_lowercase();
    if a == b {
        std::cmp::Ordering::Equal
    } else if a < b {
        std::cmp::Ordering::Less
    } else {
        std::cmp::Ordering::Greater
    }
}

const fn str_cmp_case_insensitive(lhs: &str, rhs: &str) -> std::cmp::Ordering {
    use std::cmp::Ordering::{Less, Equal, Greater};
    let (max_len, lhs_is_le) = if lhs.len() <= rhs.len() {
        (lhs.len(), true)
    } else {
        (rhs.len(), false)
    };
    let mut i = 0usize;
    let lhs = lhs.as_bytes();
    let rhs = rhs.as_bytes();
    while i < max_len {
        let lhs = lhs[i];
        let rhs = rhs[i];
        let order = cmp_ascii_alpha_case_insensitive(lhs, rhs);
        if !matches!(order, Equal) {
            return order;
        }
        i += 1;
    }
    if lhs_is_le {
        if lhs.len() == rhs.len() {
            Equal
        } else {
            Less
        }
    } else {
        Greater
    }
}

impl NameFormat {
    pub const fn determine(name: &str) -> Option<Self> {
        let mut has_space = false;
        let mut has_lower = false;
        let mut has_upper = false;
        let mut has_under = false;
        let mut i = 0usize;
        let b = name.as_bytes();
        while i < name.len() {
            let c = b[i];
            if !c.is_ascii() {
                return None;
            }
            if c == b' ' {
                has_space = true;
            } else if c == b'_' {
                has_under = true;
            } else if c.is_ascii_uppercase() {
                has_upper = true;
            } else if c.is_ascii_lowercase() {
                has_lower = true;
            } else {
                return None;
            }
            i += 1;
        }
        // Split into two tuples because I'm assuming it will
        // match on the entire tuple instead of each individual
        // boolean.
        type State = (
            (
                bool, // has_space
                bool, // has_under
            ),
            (
                bool, // has_lower
                bool, // has_upper
            ),
        );
        const LOWER_READABLE: State = ((true, false), (true, false));
        const UPPER_READABLE: State = ((true, false), (false, true));
        const MIXED_READABLE: State = ((true, false), (true, true));
        const LOWER_SNAKE: State = ((false, true), (true, false));
        const UPPER_SNAKE: State = ((false, true), (false, true));
        const MIXED_SNAKE: State = ((false, true), (true, true));
        const LOWER: State = ((false, false), (true, false));
        const UPPER: State = ((false, false), (false, true));
        const MIXED: State = ((false, false), (true, true));
        Some(match ((has_space, has_under), (has_lower, has_upper)) {
              LOWER_READABLE
            | UPPER_READABLE
            | MIXED_READABLE => Self::Readable,
              LOWER_SNAKE
            | UPPER_SNAKE
            | MIXED_SNAKE => Self::Snake,
              LOWER
            | UPPER
            | MIXED => Self::Alpha,
            _ => return None,
        })
    }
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
                            readable_name: HtmlColorName::new($readable_name),
                            pascal_name: HtmlColorName::new(stringify!($pascal_name)),
                            lower_snake_name: HtmlColorName::new(stringify!([< $pascal_name:snake:lower >])),
                            upper_snake_name: HtmlColorName::new(stringify!([< $pascal_name:snake:upper >])),
                            lower_html_name: HtmlColorName::new(stringify!([< $pascal_name:lower >])),
                            upper_html_name: HtmlColorName::new(stringify!([< $pascal_name:upper >])),
                            hex_upper: RgbHex::from_str($rgb_hex),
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
        self.r == self.g && self.r == self.b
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
    pub const fn fg<T: Display>(self, measured: bool, value: T) -> Fg<T> {
        Fg(value, self, measured)
    }

    /// Converts a `Display` value into an ansi background text formatter.
    #[cfg(feature = "ansi")]
    #[must_use]
    #[inline(always)]
    pub const fn bg<T: Display>(self, measured: bool, value: T) -> Bg<T> {
        Bg(value, self, measured)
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

    pub const fn is_4bit(self) -> bool {
        const fn is_4bit_channel(chan: u8) -> bool {
            (chan >> 4) == (chan & 0xF)
        }
        if self.is_gray() {
            is_4bit_channel(self.r)
        } else {
            is_4bit_channel(self.r)
            && is_4bit_channel(self.g)
            && is_4bit_channel(self.b)
        }
    }

    #[must_use]
    #[inline]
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
    #[inline(always)]
    pub const fn to_hex(self) -> RgbHex {
        RgbHex::from_rgb(self)
    }

    #[must_use]
    pub const fn from_hex(hex: &str) -> Option<Self> {
        if hex.is_empty() {
            return None;
        }
        let hex =if hex.as_bytes()[0] == b'#' {
            unsafe { crate::util::substr_unchecked(hex, 1..hex.len()) }
        } else {
            hex
        }; 
        match hex.len() {
            1 if is_hex_bytes(hex.as_bytes()) => {
                let Ok(g) = u8::from_str_radix(hex, 16) else {
                    unreachable!();
                };
                let g = g | (g << 4);
                Some(Self::new(g, g, g))
            },
            2 if is_hex_bytes(hex.as_bytes()) => {
                let Ok(g) = u8::from_str_radix(hex, 16) else {
                    unreachable!();
                };
                Some(Self::new(g, g, g))
            },
            3 if is_hex_bytes(hex.as_bytes()) => {
                let Ok(r) = u8::from_str_radix(unsafe { substr_unchecked(hex, 0..1) }, 16) else {
                    unreachable!();
                };
                let Ok(g) = u8::from_str_radix(unsafe { substr_unchecked(hex, 1..2) }, 16) else {
                    unreachable!();
                };
                let Ok(b) = u8::from_str_radix(unsafe { substr_unchecked(hex, 2..3) }, 16) else {
                    unreachable!();
                };
                let r = r | (r << 4);
                let g = g | (g << 4);
                let b = b | (b << 4);
                Some(Self::new(r, g, b))
            },
            6 if is_hex_bytes(hex.as_bytes()) => {
                let Ok(r) = u8::from_str_radix(unsafe { substr_unchecked(hex, 0..2) }, 16) else {
                    unreachable!();
                };
                let Ok(g) = u8::from_str_radix(unsafe { substr_unchecked(hex, 2..4) }, 16) else {
                    unreachable!();
                };
                let Ok(b) = u8::from_str_radix(unsafe { substr_unchecked(hex, 4..6) }, 16) else {
                    unreachable!();
                };
                Some(Self::new(r, g, b))
            },
            _ => None,
        }
    }

    #[must_use]
    pub const fn from_name(name: &str) -> Option<Self> {
        let Some(format) = NameFormat::determine(name) else {
            return None;
        };
        let mut l = 0usize;
        let mut h = Self::HTML_COLOR_COUNT;
        while l < h {
            let mid = (h - l) / 2 + l;
            let color_name = match format {
                NameFormat::Readable => Self::HTML_COLOR_TABLE[mid].readable_name.as_str(),
                NameFormat::Snake => Self::HTML_COLOR_TABLE[mid].lower_snake_name.as_str(),
                NameFormat::Alpha => Self::HTML_COLOR_TABLE[mid].lower_html_name.as_str(),
            };
            match str_cmp_case_insensitive(name, color_name) {
                std::cmp::Ordering::Less => h = mid,
                std::cmp::Ordering::Equal => return Some(Self::HTML_COLOR_TABLE[mid].value),
                std::cmp::Ordering::Greater => l = mid + 1,
            }
        }
        None
    }

    pub const fn from_rgb_str(rgb: &str) -> Option<Self> {
        const fn read_num(s: &str, mut i: usize) -> Option<(u8, usize)> {
            while i < s.len() && s.as_bytes()[i] == b' ' {
                i += 1;
            }
            let start = i;
            while i < s.len() && s.as_bytes()[i].is_ascii_digit() {
                i += 1;
            }
            let end = i;
            let len = end - start;
            if len > 3 {
                return None;
            }
            let sub = unsafe { crate::util::substr_unchecked(s, start..end) };
            let Ok(value) = u8::from_str_radix(sub, 10) else {
                return None;
            };
            while i < s.len() && s.as_bytes()[i] == b' ' {
                i += 1;
            }
            Some((
                value,
                i,
            ))
        }
        let cb = rgb.as_bytes();
        if rgb.len() < 10
        || !matches!(
            [cb[0], cb[1], cb[2], cb[3], cb[cb.len() - 1]],
            [b'r' | b'R', b'g' | b'G', b'b' | b'B', b'(', b')']
        ) {
            return None;
        }
        let Some((r, index)) = read_num(rgb, 4) else {
            return None;
        };
        if rgb.as_bytes()[index] != b',' {
            return None;
        }
        let index = index + 1;
        let red = r;
        let Some((g, index)) = read_num(rgb, index) else {
            return None;
        };
        if rgb.as_bytes()[index] != b',' {
            return None;
        }
        let index = index + 1;
        let green = g;
        let Some((b, index)) = read_num(rgb, index) else {
            return None;
        };
        if rgb.as_bytes()[index] != b')'
        || index + 1 != rgb.len() {
            return None;
        }
        Some(Self::new(red, green, b))
    }

    pub const fn from_str(color: &str) -> Option<Self> {
        if let result @ Some(_) = Self::from_hex(color) {
            return result;
        }
        if let result @ Some(_) = Self::from_rgb_str(color) {
            return result;
        }
        // Last resort, try to get the color from the html name.
        Self::from_name(color)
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
