// SPDX-License-Identifier: MIT OR Apache-2.0

//! Tests the integration with `jiff` from the perspective of a user of the
//! public API.
//!
//! Each jiff version has its own test crate that includes this module. That
//! crate must provide `jiff` (the jiff crate) and `ZonedDateTime` (its
//! timezone-aware type) at the crate root. The tests only use API that all
//! supported jiff versions share.

use super::ZonedDateTime;
use super::jiff::civil::{DateTime, date};
use super::jiff::tz::{Offset, TimeZone};
use super::jiff::{Timestamp, ToSpan};
use uefi::runtime::{Daylight, Time, TimeConversionError, TimeParams};

/// Parameters for 2024-03-14 12:34:56.123456789, as a firmware RTC might
/// report it.
fn params(time_zone: Option<i16>) -> TimeParams {
    TimeParams {
        year: 2024,
        month: 3,
        day: 14,
        hour: 12,
        minute: 34,
        second: 56,
        nanosecond: 123_456_789,
        time_zone,
        daylight: Daylight::empty(),
    }
}

fn uefi_time(time_zone: Option<i16>) -> Time {
    Time::new(params(time_zone)).expect("hardcoded parameters should be valid")
}

/// Reading the RTC and getting a timezone-aware jiff value with the correct
/// instant. UEFI uses `Localtime = UTC - TimeZone`, so 120 means UTC-02:00.
#[test]
fn rtc_time_to_zoned() {
    let zoned = ZonedDateTime::try_from(uefi_time(Some(120)))
        .expect("time with a timezone should convert to ZonedDateTime");

    assert_eq!(zoned.offset(), Offset::constant(-2));
    assert_eq!(
        zoned.datetime(),
        date(2024, 3, 14).at(12, 34, 56, 123_456_789)
    );
    assert_eq!(
        zoned.timestamp().to_string(),
        "2024-03-14T14:34:56.123456789Z"
    );
}

/// Firmware often reports local time without a timezone. Users then get a
/// civil [`DateTime`] and must choose a timezone themselves.
#[test]
fn rtc_local_time_to_civil_datetime() {
    let time = uefi_time(None);

    let dt = DateTime::try_from(time).expect("valid time should convert to DateTime");
    assert_eq!(dt, date(2024, 3, 14).at(12, 34, 56, 123_456_789));

    ZonedDateTime::try_from(time).expect_err("ZonedDateTime should require a timezone");

    let timestamp = TimeZone::UTC
        .to_timestamp(dt)
        .expect("time should be representable in UTC");
    assert_eq!(timestamp.as_second(), 1_710_419_696);
}

/// Setting the RTC from a jiff value, e.g. from a network time source.
#[test]
fn zoned_to_rtc_time() {
    let timestamp = Timestamp::from_second(1_710_419_696).expect("timestamp should be in range");
    let zoned = ZonedDateTime::new(timestamp, TimeZone::fixed(Offset::constant(5)));

    let time = Time::try_from(zoned).expect("zoned time should convert to Time");

    assert_eq!(time.year(), 2024);
    assert_eq!(time.month(), 3);
    assert_eq!(time.day(), 14);
    assert_eq!(time.hour(), 17);
    assert_eq!(time.minute(), 34);
    assert_eq!(time.second(), 56);
    assert_eq!(time.nanosecond(), 0);
    assert_eq!(time.time_zone(), Some(-300));
}

/// Calendar arithmetic is done in jiff and the result goes back to UEFI.
#[test]
fn arithmetic_roundtrip() {
    let zoned =
        ZonedDateTime::try_from(uefi_time(Some(0))).expect("time should convert to ZonedDateTime");
    let later = zoned
        .checked_add(18.days().hours(12))
        .expect("addition should not overflow");

    let time = Time::try_from(later).expect("result should convert to Time");
    assert_eq!((time.year(), time.month(), time.day()), (2024, 4, 2));
    assert_eq!(time.hour(), 0);
    assert_eq!(time.time_zone(), Some(0));

    let dt = DateTime::try_from(uefi_time(None)).expect("time should convert to DateTime");
    let time = Time::try_from(dt.checked_sub(1.year()).expect("should not overflow"))
        .expect("result should convert to Time");
    assert_eq!(time.year(), 2023);
    assert_eq!(time.time_zone(), None);
}

/// Measuring elapsed time between two RTC readings.
#[test]
fn duration_between_readings() {
    let start =
        ZonedDateTime::try_from(uefi_time(Some(0))).expect("time should convert to ZonedDateTime");
    // One minute after `start`, but reported in UTC-01:00.
    let end = ZonedDateTime::try_from(
        Time::new(TimeParams {
            hour: 11,
            minute: 35,
            time_zone: Some(60),
            ..params(None)
        })
        .expect("parameters should be valid"),
    )
    .expect("time should convert to ZonedDateTime");

    assert_eq!(start.duration_until(&end).as_secs(), 60);
}

/// jiff supports dates that UEFI cannot represent (years before 1900).
#[test]
fn out_of_range_is_rejected() {
    let dt = date(1899, 12, 31).at(23, 59, 59, 0);
    let err: TimeConversionError =
        Time::try_from(dt).expect_err("year 1899 should not convert to Time");

    // The error integrates with the std error machinery.
    let err: Box<dyn core::error::Error> = Box::new(err);
    assert!(!err.to_string().is_empty());
}
