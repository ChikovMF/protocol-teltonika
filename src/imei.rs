use std::{fmt, str::FromStr};

use crate::ImeiValidationError;

/// A device's International Mobile Equipment Identity (IMEI).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Imei([u8; Imei::LEN]);

impl Imei {
    /// Number of digits in an IMEI.
    pub const LEN: usize = 15;

    /// Returns the IMEI as text.
    pub fn as_str(&self) -> &str {
        str::from_utf8(&self.0).expect("IMEI contains only ASCII digits")
    }

    /// Returns the ASCII bytes of the IMEI.
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }
}

impl TryFrom<&[u8]> for Imei {
    type Error = ImeiValidationError;

    fn try_from(bytes: &[u8]) -> Result<Self, Self::Error> {
        let digits: [u8; Self::LEN] =
            bytes
                .try_into()
                .map_err(|_| ImeiValidationError::InvalidLength {
                    expected: Self::LEN,
                    actual: bytes.len(),
                })?;
        let text = str::from_utf8(&digits).map_err(|_| ImeiValidationError::InvalidEncoding)?;
        if let Some(value) = text.chars().find(|c| !c.is_ascii_digit()) {
            return Err(ImeiValidationError::InvalidCharacter { value });
        }
        Ok(Self(digits))
    }
}

impl TryFrom<&str> for Imei {
    type Error = ImeiValidationError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::try_from(value.as_bytes())
    }
}

impl FromStr for Imei {
    type Err = ImeiValidationError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::try_from(value)
    }
}

impl AsRef<str> for Imei {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl fmt::Display for Imei {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}
