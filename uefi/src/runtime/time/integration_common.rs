// SPDX-License-Identifier: MIT OR Apache-2.0

//! Provides common helpers for the integration and conversion with
//! different time crates from the ecosystem.

use crate::runtime::TimeError;
use core::error::Error;
use core::fmt;
use core::fmt::{Display, Formatter};

/// Opaque error type indicating a UEFI [`Time`] could not be converted.
///
/// [`Time`]: super::Time
#[derive(Debug)]
pub struct TimeConversionError(pub(super) ConversionErrorInner);

impl Display for TimeConversionError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "Time conversion error: {}", self.0)
    }
}

impl Error for TimeConversionError {}

#[cfg(any(feature = "jiff02", feature = "jiff10"))]
#[derive(Debug)]
pub(super) enum VersionedJiffCrateError {
    #[cfg(feature = "jiff02")]
    V02(jiff_02::Error),
    #[cfg(feature = "jiff10")]
    V10(jiff_10::Error),
}

#[cfg(any(feature = "jiff02", feature = "jiff10"))]
impl Display for VersionedJiffCrateError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            #[cfg(feature = "jiff02")]
            Self::V02(e) => Display::fmt(e, f),
            #[cfg(feature = "jiff10")]
            Self::V10(e) => Display::fmt(e, f),
        }
    }
}

#[cfg(any(feature = "jiff02", feature = "jiff10"))]
impl Error for VersionedJiffCrateError {}

#[cfg(feature = "jiff02")]
impl From<jiff_02::Error> for VersionedJiffCrateError {
    fn from(err: jiff_02::Error) -> Self {
        Self::V02(err)
    }
}

#[cfg(feature = "jiff10")]
impl From<jiff_10::Error> for VersionedJiffCrateError {
    fn from(err: jiff_10::Error) -> Self {
        Self::V10(err)
    }
}

#[derive(Debug)]
pub(super) enum ConversionErrorInner {
    /// Invalid component.
    InvalidComponent,
    /// Invalid UEFI time: [`Time::is_valid`] reported an error.
    ///
    /// [`Time::is_valid`]: super::Time::is_valid
    InvalidUefiTime(TimeError),
    /// A timezone was required for the conversion, but the UEFI time indicates
    /// [`Time::UNSPECIFIED_TIMEZONE`].
    ///
    /// [`Time::UNSPECIFIED_TIMEZONE`]: super::Time::UNSPECIFIED_TIMEZONE
    UnspecifiedTimezone,
    /// Errors raised in the [`time`] crate.
    #[cfg(feature = "time03")]
    TimeCrateError(time::Error),
    /// Errors raised in the [`jiff`] crate.
    ///
    /// [`jiff`]: https://docs.rs/jiff/latest/jiff/
    #[cfg(any(feature = "jiff02", feature = "jiff10"))]
    JiffCrateError(VersionedJiffCrateError),
}

impl Display for ConversionErrorInner {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidComponent => write!(f, "Invalid component"),
            Self::InvalidUefiTime(e) => write!(f, "Invalid UEFI time: {e}"),
            Self::UnspecifiedTimezone => write!(f, "Unspecified timezone"),
            #[cfg(feature = "time03")]
            Self::TimeCrateError(e) => write!(f, "Time crate error: {}", e),
            #[cfg(any(feature = "jiff02", feature = "jiff10"))]
            Self::JiffCrateError(e) => write!(f, "Jiff crate error: {}", e),
        }
    }
}

impl Error for ConversionErrorInner {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidComponent => None,
            Self::InvalidUefiTime(e) => Some(e),
            Self::UnspecifiedTimezone => None,
            #[cfg(feature = "time03")]
            Self::TimeCrateError(e) => Some(e),
            // None: Missing Error trait
            #[cfg(any(feature = "jiff02", feature = "jiff10"))]
            Self::JiffCrateError(_e) => None,
        }
    }
}

#[cfg(test)]
pub(super) mod test_helpers {
    use super::*;
    use crate::runtime::TimeParams;
    use uefi::runtime::Time;
    use uefi_raw::time::Daylight;

    pub fn sample_time(tz: i16) -> Time {
        let params = TimeParams {
            year: 2024,
            month: 3,
            day: 14,
            hour: 12,
            minute: 34,
            second: 56,
            nanosecond: 123_456_789,
            time_zone: Some(tz),
            daylight: Daylight::default(),
        };
        Time::new(params).unwrap()
    }

    fn invalid_date() -> Time {
        let mut t = sample_time(0);
        t.0.month = 2;
        t.0.day = 31;
        t
    }

    pub fn primitive_roundtrip<T>()
    where
        T: TryFrom<Time, Error = TimeConversionError> + TryInto<Time, Error = TimeConversionError>,
    {
        let t = sample_time(Time::UNSPECIFIED_TIMEZONE);

        let dt: T = t.try_into().unwrap();
        let back: Time = dt.try_into().unwrap();

        assert_eq!(back.0.year, t.0.year);
        assert_eq!(back.0.month, t.0.month);
        assert_eq!(back.0.day, t.0.day);
        assert_eq!(back.0.hour, t.0.hour);
        assert_eq!(back.0.minute, t.0.minute);
        assert_eq!(back.0.second, t.0.second);
        assert_eq!(back.0.nanosecond, t.0.nanosecond);
    }

    pub fn zoned_roundtrip<T>()
    where
        T: TryFrom<Time, Error = TimeConversionError> + TryInto<Time, Error = TimeConversionError>,
    {
        let t = sample_time(120);

        let dt: T = t.try_into().unwrap();
        let back: Time = dt.try_into().unwrap();

        assert_eq!(back.0.time_zone, 120);
        assert_eq!(back.0.hour, t.0.hour);
        assert_eq!(back.0.minute, t.0.minute);
    }

    pub fn negative_offset_roundtrip<T>()
    where
        T: TryFrom<Time, Error = TimeConversionError> + TryInto<Time, Error = TimeConversionError>,
    {
        let t = sample_time(-330);

        let dt: T = t.try_into().unwrap();
        let back: Time = dt.try_into().unwrap();

        assert_eq!(back.0.time_zone, -330);
    }

    pub fn preserves_nanoseconds<T>()
    where
        T: TryFrom<Time, Error = TimeConversionError> + TryInto<Time, Error = TimeConversionError>,
    {
        let t = sample_time(60);

        let dt: T = t.try_into().unwrap();
        let back: Time = dt.try_into().unwrap();

        assert_eq!(back.0.nanosecond, 123_456_789);
    }

    pub fn unspecified_timezone_fails<T>()
    where
        T: TryFrom<Time, Error = TimeConversionError>,
    {
        let t = sample_time(Time::UNSPECIFIED_TIMEZONE);
        let result: Result<T, _> = t.try_into();
        assert!(result.is_err());
    }

    pub fn invalid_calendar_date_fails<T>()
    where
        T: TryFrom<Time, Error = TimeConversionError>,
    {
        let result: Result<T, _> = invalid_date().try_into();
        assert!(result.is_err());
    }
}
