// SPDX-License-Identifier: MIT OR Apache-2.0

//! Conversions between [`Time`] and `jiff` types, shared by all supported
//! jiff versions.
//!
//! Each version module includes this file and provides `jiff` (the jiff
//! crate) and `ZonedDateTime` (its timezone-aware type). The code only uses
//! API that all supported jiff versions share.

use super::ZonedDateTime;
use super::jiff::civil::DateTime;
use super::jiff::tz::{Offset, TimeZone};
use crate::runtime::time::integration_common::{ConversionErrorInner, TimeConversionError};
use crate::runtime::{Time, TimeParams};

// Timezone unaware
impl TryFrom<Time> for DateTime {
    type Error = TimeConversionError;

    fn try_from(value: Time) -> Result<Self, Self::Error> {
        if let Err(e) = value.is_valid() {
            return Err(TimeConversionError(ConversionErrorInner::InvalidUefiTime(
                e,
            )));
        }

        let datetime = Self::new(
            // Cannot fail as the value is valid and in range (we checked that).
            i16::try_from(value.0.year).unwrap(),
            // Cannot fail as the value is valid and in range (we checked that).
            i8::try_from(value.0.month).unwrap(),
            // Cannot fail as the value is valid and in range (we checked that).
            i8::try_from(value.0.day).unwrap(),
            // Cannot fail as the value is valid and in range (we checked that).
            i8::try_from(value.0.hour).unwrap(),
            // Cannot fail as the value is valid and in range (we checked that).
            i8::try_from(value.0.minute).unwrap(),
            // Cannot fail as the value is valid and in range (we checked that).
            i8::try_from(value.0.second).unwrap(),
            // Cannot fail as the value is valid and in range (we checked that).
            i32::try_from(value.0.nanosecond).unwrap(),
        )
        .map_err(|e| TimeConversionError(ConversionErrorInner::JiffCrateError(e.into())))?;

        Ok(datetime)
    }
}

// Timezone aware
impl TryFrom<Time> for ZonedDateTime {
    type Error = TimeConversionError;

    fn try_from(value: Time) -> Result<Self, Self::Error> {
        if let Err(e) = value.is_valid() {
            return Err(TimeConversionError(ConversionErrorInner::InvalidUefiTime(
                e,
            )));
        }

        if value.0.time_zone == Time::UNSPECIFIED_TIMEZONE {
            return Err(TimeConversionError(
                ConversionErrorInner::UnspecifiedTimezone,
            ));
        }

        let datetime = DateTime::try_from(value)?;
        // Localtime = UTC - TimeZone, so the UTC offset has the inverted sign.
        let seconds = -(value.0.time_zone as i32) * 60 /* seconds per minute */;
        let offset = Offset::from_seconds(seconds)
            .map_err(|e| TimeConversionError(ConversionErrorInner::JiffCrateError(e.into())))?;
        let timestamp = offset
            .to_timestamp(datetime)
            .map_err(|e| TimeConversionError(ConversionErrorInner::JiffCrateError(e.into())))?;
        Ok(Self::new(timestamp, TimeZone::fixed(offset)))
    }
}

impl TryFrom<DateTime> for Time {
    type Error = TimeConversionError;

    fn try_from(value: DateTime) -> Result<Self, Self::Error> {
        let params = TimeParams {
            year: u16::try_from(value.year())
                .map_err(|_e| TimeConversionError(ConversionErrorInner::InvalidComponent))?,
            month: u8::try_from(value.month())
                .map_err(|_e| TimeConversionError(ConversionErrorInner::InvalidComponent))?,
            day: u8::try_from(value.day())
                .map_err(|_e| TimeConversionError(ConversionErrorInner::InvalidComponent))?,
            hour: u8::try_from(value.hour())
                .map_err(|_e| TimeConversionError(ConversionErrorInner::InvalidComponent))?,
            minute: u8::try_from(value.minute())
                .map_err(|_e| TimeConversionError(ConversionErrorInner::InvalidComponent))?,
            second: u8::try_from(value.second())
                .map_err(|_e| TimeConversionError(ConversionErrorInner::InvalidComponent))?,
            nanosecond: u32::try_from(value.subsec_nanosecond())
                .map_err(|_e| TimeConversionError(ConversionErrorInner::InvalidComponent))?,
            time_zone: None,
            daylight: Default::default(),
        };
        Self::new(params).map_err(|e| TimeConversionError(ConversionErrorInner::InvalidUefiTime(e)))
    }
}

impl TryFrom<ZonedDateTime> for Time {
    type Error = TimeConversionError;
    fn try_from(value: ZonedDateTime) -> Result<Self, Self::Error> {
        let params = TimeParams {
            year: u16::try_from(value.year())
                .map_err(|_e| TimeConversionError(ConversionErrorInner::InvalidComponent))?,
            month: u8::try_from(value.month())
                .map_err(|_e| TimeConversionError(ConversionErrorInner::InvalidComponent))?,
            day: u8::try_from(value.day())
                .map_err(|_e| TimeConversionError(ConversionErrorInner::InvalidComponent))?,
            hour: u8::try_from(value.hour())
                .map_err(|_e| TimeConversionError(ConversionErrorInner::InvalidComponent))?,
            minute: u8::try_from(value.minute())
                .map_err(|_e| TimeConversionError(ConversionErrorInner::InvalidComponent))?,
            second: u8::try_from(value.second())
                .map_err(|_e| TimeConversionError(ConversionErrorInner::InvalidComponent))?,
            nanosecond: u32::try_from(value.subsec_nanosecond())
                .map_err(|_e| TimeConversionError(ConversionErrorInner::InvalidComponent))?,
            // Localtime = UTC - TimeZone, so TimeZone has the inverted sign.
            time_zone: Some(
                i16::try_from(-value.offset().seconds() / 60 /* seconds per minute */)
                    .map_err(|_e| TimeConversionError(ConversionErrorInner::InvalidComponent))?,
            ),
            daylight: Default::default(),
        };
        Self::new(params).map_err(|e| TimeConversionError(ConversionErrorInner::InvalidUefiTime(e)))
    }
}

#[cfg(test)]
mod tests {
    use super::super::jiff::Timestamp;
    use super::*;
    use crate::runtime::time::integration_common::test_helpers;

    #[test]
    fn primitive_roundtrip_basic() {
        test_helpers::primitive_roundtrip::<DateTime>();
    }

    #[test]
    fn zoned_roundtrip_positive_offset() {
        test_helpers::zoned_roundtrip::<ZonedDateTime>();
    }

    #[test]
    fn zoned_roundtrip_negative_offset() {
        test_helpers::negative_offset_roundtrip::<ZonedDateTime>();
    }

    #[test]
    fn nanoseconds_preserved() {
        test_helpers::preserves_nanoseconds::<ZonedDateTime>();
    }

    #[test]
    fn unspecified_timezone_is_rejected() {
        test_helpers::unspecified_timezone_fails::<ZonedDateTime>();
    }

    #[test]
    fn invalid_date_is_rejected() {
        test_helpers::invalid_calendar_date_fails::<DateTime>();
    }

    // jiff-specific edge case: offset minute precision
    #[test]
    fn half_hour_timezone_roundtrip() {
        let t = test_helpers::sample_time(90); // UTC-01:30

        let z: ZonedDateTime = t.try_into().unwrap();
        let back: Time = z.try_into().unwrap();

        assert_eq!(back.0.time_zone, 90);
    }

    #[test]
    fn negative_half_hour_timezone_roundtrip() {
        let t = test_helpers::sample_time(-330); // UTC+05:30

        let z: ZonedDateTime = t.try_into().unwrap();
        let back: Time = z.try_into().unwrap();

        assert_eq!(back.0.time_zone, -330);
    }

    /// 480 is Pacific Standard Time (UTC-08:00), as the spec defines
    /// `Localtime = UTC - TimeZone`.
    #[test]
    fn timezone_sign_to_offset() {
        let z: ZonedDateTime = test_helpers::sample_time(480).try_into().unwrap();
        assert_eq!(z.offset().seconds(), -480 * 60);
    }

    #[test]
    fn timezone_sign_from_offset() {
        let tz = TimeZone::fixed(Offset::from_hours(-8).unwrap());
        let z = ZonedDateTime::new(Timestamp::UNIX_EPOCH, tz);
        let t: Time = z.try_into().unwrap();
        assert_eq!(t.0.time_zone, 480);
    }
}
