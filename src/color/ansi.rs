pub use crate::color::*;

pub mod ansi {
    pub const ESC: &'static str = "\x1b[";
    pub const FG_RGB: &'static str = "\x1b[38;2;";
    pub const BG_RGB: &'static str = "\x1b[48;2;";
    pub const RESET_STYLE: &'static str = "\x1b[0m";
    pub const RESET_FG: &'static str = "\x1b[39m";
    pub const RESET_BG: &'static str = "\x1b[49m";
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Fg<T>(pub T, pub Rgb);
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Bg<T>(pub T, pub Rgb);


#[repr(transparent)]
pub struct AnsiFgRgb(pub Rgb);
#[repr(transparent)]
pub struct AnsiBgRgb(pub Rgb);

impl Display for AnsiFgRgb {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use ansi::FG_RGB;
        write!(f, "{FG_RGB}{};{};{}m", self.0.r, self.0.g, self.0.b)
    }
}

impl Display for AnsiBgRgb {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use ansi::BG_RGB;
        write!(f, "{BG_RGB}{};{};{}m", self.0.r, self.0.g, self.0.b)
    }
}

macro_rules! impl_fmt {
    ($trait:ident) => {
        impl<T: $trait> $trait for Fg<T> {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                use ansi::*;
                write!(f, "{}", AnsiFgRgb(self.1))?;
                <T as $trait>::fmt(&self.0, f)?;
                write!(f, "{RESET_FG}")
            }
        }

        impl<T: $trait> $trait for Bg<T> {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                use ansi::*;
                write!(f, "{}", AnsiBgRgb(self.1))?;
                <T as $trait>::fmt(&self.0, f)?;
                write!(f, "{RESET_BG}")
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
