pub use crate::color::*;

pub mod ansi {
    pub const ESC: &'static str = "\x1b[";
    pub const FG_RGB: &'static str = "\x1b[38;2;";
    pub const BG_RGB: &'static str = "\x1b[48;2;";
    pub const RESET_STYLE: &'static str = "\x1b[0m";
    pub const RESET_FG: &'static str = "\x1b[39m";
    pub const RESET_BG: &'static str = "\x1b[49m";
}

/// value to print: T,
/// color: Rgb,
/// wrap_ansi: bool (surround ansi with 0x01 and 0x02),
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Fg<T>(pub T, pub Rgb, pub bool);
/// value to print: T,
/// color: Rgb,
/// wrap_ansi: bool (surround ansi with 0x01 and 0x02),
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Bg<T>(pub T, pub Rgb, pub bool);


#[repr(C, align(4))]
pub struct AnsiFgRgb(pub Rgb, pub bool);
#[repr(C, align(4))]
pub struct AnsiBgRgb(pub Rgb, pub bool);

impl Display for AnsiFgRgb {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use ansi::FG_RGB;
        if self.1 {
            write!(f, "\x01{FG_RGB}{};{};{}m\x02", self.0.r, self.0.g, self.0.b)
        } else {
            write!(f, "{FG_RGB}{};{};{}m", self.0.r, self.0.g, self.0.b)
        }
    }
}

impl Display for AnsiBgRgb {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use ansi::BG_RGB;
        if self.1 {
            write!(f, "\x01{BG_RGB}{};{};{}m\0x02", self.0.r, self.0.g, self.0.b)
        } else {
            write!(f, "{BG_RGB}{};{};{}m", self.0.r, self.0.g, self.0.b)
        }
    }
}

macro_rules! impl_fmt {
    ($trait:ident) => {
        impl<T: $trait> $trait for Fg<T> {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                use ansi::*;
                write!(f, "{}", AnsiFgRgb(self.1, self.2))?;
                <T as $trait>::fmt(&self.0, f)?;
                if self.2 {
                    write!(f, "\x01{RESET_FG}\x02")
                } else {
                    write!(f, "{RESET_FG}")
                }
            }
        }

        impl<T: $trait> $trait for Bg<T> {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                use ansi::*;
                write!(f, "{}", AnsiBgRgb(self.1, self.2))?;
                <T as $trait>::fmt(&self.0, f)?;
                if self.2 {
                    write!(f, "\x01{RESET_BG}\x02")
                } else {
                    write!(f, "{RESET_BG}")
                }
            }
        }
    }
}

impl_fmt!(Display);
impl_fmt!(Debug);
impl_fmt!(LowerExp);
impl_fmt!(LowerHex);
impl_fmt!(UpperExp);
impl_fmt!(UpperHex);
impl_fmt!(Binary);
impl_fmt!(Octal);
impl_fmt!(Pointer);
