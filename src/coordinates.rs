use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Latitude(i32);

impl Latitude {
    pub(crate) fn from_raw(value: i32) -> Self {
        Self(value)
    }

    pub fn get_degrees(self) -> f64 {
        coordinate_degrees(self.0)
    }

    pub fn get_raw(self) -> i32 {
        self.0
    }
}

impl fmt::Display for Latitude {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.get_degrees(), formatter)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Longitude(i32);

impl Longitude {
    pub(crate) fn from_raw(value: i32) -> Self {
        Self(value)
    }

    pub fn get_degrees(self) -> f64 {
        coordinate_degrees(self.0)
    }

    pub fn get_raw(self) -> i32 {
        self.0
    }
}

impl fmt::Display for Longitude {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.get_degrees(), formatter)
    }
}

fn coordinate_degrees(raw: i32) -> f64 {
    const UNITS_PER_DEGREE: f64 = 10_000_000.0;
    f64::from(raw) / UNITS_PER_DEGREE
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Altitude(i16);

impl Altitude {
    pub(crate) fn from_raw(value: i16) -> Self {
        Self(value)
    }

    pub fn get_meters(self) -> i16 {
        self.0
    }
}

impl fmt::Display for Altitude {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.get_meters(), formatter)
    }
}

#[cfg(test)]
mod tests {
    use super::{Latitude, Longitude};

    #[test]
    fn converts_latitude_to_decimal_degrees() {
        // Arrange
        let latitude = Latitude::from_raw(-407_128_001);
        let expected = -40.7128001;

        // Act
        let actual = latitude.get_degrees();

        // Assert
        assert!((actual - expected).abs() <= 1e-10);
    }

    #[test]
    fn converts_longitude_to_decimal_degrees() {
        // Arrange
        let longitude = Longitude::from_raw(-740_060_002);
        let expected = -74.0060002;

        // Act
        let actual = longitude.get_degrees();

        // Assert
        assert!((actual - expected).abs() <= 1e-10);
    }
}
