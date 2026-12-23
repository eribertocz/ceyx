//! Colors in sRGB, linear RGB, `OKLab` and `OKLCH`, and the conversions between them (DSG-2.5).
//! The conversions between linear RGB and `OKLab` are those of the definition of `OKLab`.

use std::fmt;

/// The levels of one channel of an sRGB color, less one.
const CHANNEL_TOP: f64 = 255.0;

/// A color of sRGB, one byte per channel, written `#rrggbb` (ADM-10.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BrandColor {
    /// Red, green and blue.
    channels: [u8; 3],
}

impl BrandColor {
    /// The color of red, green and blue.
    ///
    /// ```
    /// use ceyx_configuration::brand::BrandColor;
    ///
    /// assert_eq!(BrandColor::new(0x1f, 0x5f, 0xbf).to_string(), "#1f5fbf");
    /// ```
    #[must_use]
    pub const fn new(red: u8, green: u8, blue: u8) -> Self {
        Self {
            channels: [red, green, blue],
        }
    }

    /// The color written `text`: `#` and six lowercase hexadecimal digits, or `None`.
    ///
    /// ```
    /// use ceyx_configuration::brand::BrandColor;
    ///
    /// assert_eq!(BrandColor::parse("#1f5fbf"), Some(BrandColor::new(0x1f, 0x5f, 0xbf)));
    /// assert_eq!(BrandColor::parse("#1F5FBF"), None);
    /// assert_eq!(BrandColor::parse("blue"), None);
    /// ```
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let digits = text.strip_prefix('#')?;
        let lowercase = digits
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte));
        if digits.len() != 6 || !lowercase {
            return None;
        }
        let channel = |index: usize| u8::from_str_radix(digits.get(index..index + 2)?, 16).ok();
        Some(Self::new(channel(0)?, channel(2)?, channel(4)?))
    }

    /// Each channel as a fraction from 0 to 1.
    pub(super) fn fractions(self) -> [f64; 3] {
        self.channels
            .map(|channel| f64::from(channel) / CHANNEL_TOP)
    }

    /// Each channel in linear light.
    pub(super) fn linear(self) -> [f64; 3] {
        self.fractions().map(to_linear)
    }

    /// The color in `OKLab`.
    pub(super) fn oklab(self) -> Oklab {
        Oklab::from_linear(self.linear())
    }

    /// The color of the fractions `fractions`, each brought inside 0 to 1 and rounded to the
    /// nearest of its 256 levels.
    pub(super) fn rounded(fractions: [f64; 3]) -> Self {
        let [red, green, blue] = fractions.map(|fraction| {
            let level = (fraction.clamp(0.0, 1.0) * CHANNEL_TOP).round();
            #[allow(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "the level is a whole number from 0 to 255, so the cast loses nothing"
            )]
            let byte = level as u8;
            byte
        });
        Self::new(red, green, blue)
    }
}

impl fmt::Display for BrandColor {
    /// Writes `#rrggbb`, in lowercase.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let [red, green, blue] = self.channels;
        write!(formatter, "#{red:02x}{green:02x}{blue:02x}")
    }
}

/// The sRGB fraction `encoded` in linear light.
pub(super) fn to_linear(encoded: f64) -> f64 {
    if encoded <= 0.040_45 {
        encoded / 12.92
    } else {
        ((encoded + 0.055) / 1.055).powf(2.4)
    }
}

/// The linear fraction `linear` encoded in sRGB.
pub(super) fn to_encoded(linear: f64) -> f64 {
    if linear <= 0.003_130_8 {
        12.92 * linear
    } else {
        1.055 * linear.powf(1.0 / 2.4) - 0.055
    }
}

/// A color in `OKLab`: lightness and the two axes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Oklab {
    /// Lightness.
    pub(super) lightness: f64,
    /// The green to red axis.
    pub(super) a: f64,
    /// The blue to yellow axis.
    pub(super) b: f64,
}

impl Oklab {
    /// The color of linear red, green and blue.
    pub(super) fn from_linear([red, green, blue]: [f64; 3]) -> Self {
        let long = 0.412_221_470_8 * red + 0.536_332_536_3 * green + 0.051_445_992_9 * blue;
        let medium = 0.211_903_498_2 * red + 0.680_699_545_1 * green + 0.107_396_956_6 * blue;
        let short = 0.088_302_461_9 * red + 0.281_718_837_6 * green + 0.629_978_700_5 * blue;
        let [long, medium, short] = [long, medium, short].map(f64::cbrt);
        Self {
            lightness: 0.210_454_255_3 * long + 0.793_617_785_0 * medium - 0.004_072_046_8 * short,
            a: 1.977_998_495_1 * long - 2.428_592_205_0 * medium + 0.450_593_709_9 * short,
            b: 0.025_904_037_1 * long + 0.782_771_766_2 * medium - 0.808_675_766_0 * short,
        }
    }

    /// The color in linear red, green and blue, which may lie outside 0 to 1.
    pub(super) fn linear(self) -> [f64; 3] {
        let long = self.lightness + 0.396_337_777_4 * self.a + 0.215_803_757_3 * self.b;
        let medium = self.lightness - 0.105_561_345_8 * self.a - 0.063_854_172_8 * self.b;
        let short = self.lightness - 0.089_484_177_5 * self.a - 1.291_485_548_0 * self.b;
        let [long, medium, short] = [long, medium, short].map(|value| value * value * value);
        [
            4.076_741_662_1 * long - 3.307_711_591_3 * medium + 0.230_969_929_2 * short,
            -1.268_438_004_6 * long + 2.609_757_401_1 * medium - 0.341_319_396_5 * short,
            -0.004_196_086_3 * long - 0.703_418_614_7 * medium + 1.707_614_701_0 * short,
        ]
    }

    /// The color in sRGB fractions, which may lie outside 0 to 1.
    pub(super) fn encoded(self) -> [f64; 3] {
        self.linear().map(to_encoded)
    }

    /// The `OKLab` distance to `other`.
    pub(super) fn distance(self, other: Self) -> f64 {
        let lightness = self.lightness - other.lightness;
        let a = self.a - other.a;
        let b = self.b - other.b;
        (lightness * lightness + a * a + b * b).sqrt()
    }

    /// The color in `OKLCH`.
    pub(super) fn oklch(self) -> Oklch {
        Oklch {
            lightness: self.lightness,
            chroma: self.a.hypot(self.b),
            hue: self.b.atan2(self.a).to_degrees().rem_euclid(360.0),
        }
    }
}

/// A color in `OKLCH`: lightness, chroma and hue in degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Oklch {
    /// Lightness.
    pub(super) lightness: f64,
    /// Chroma.
    pub(super) chroma: f64,
    /// Hue, in degrees from 0 to 360.
    pub(super) hue: f64,
}

impl Oklch {
    /// The color in `OKLab`.
    pub(super) fn oklab(self) -> Oklab {
        let (sine, cosine) = self.hue.to_radians().sin_cos();
        Oklab {
            lightness: self.lightness,
            a: self.chroma * cosine,
            b: self.chroma * sine,
        }
    }

    /// The same color with chroma `chroma`.
    pub(super) const fn with_chroma(self, chroma: f64) -> Self {
        Self {
            lightness: self.lightness,
            chroma,
            hue: self.hue,
        }
    }
}
