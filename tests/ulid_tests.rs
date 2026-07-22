#[path = "../src/error.rs"]
mod error;
#[path = "../src/ulid.rs"]
mod ulid;

use ulid::{decode, encode, format_timestamp, from_parts, timestamp_ms};

#[test]
fn zero_encodes_to_zeros() {
    assert_eq!(encode(0), "0".repeat(26));
}

#[test]
fn roundtrip_max_value() {
    let value = u128::MAX;
    assert_eq!(decode(&encode(value)).unwrap(), value);
}

#[test]
fn roundtrip_various_values() {
    for value in [1u128, 42, 1 << 80, (1 << 127) + 7] {
        assert_eq!(decode(&encode(value)).unwrap(), value);
    }
}

#[test]
fn lowercase_is_accepted() {
    let value = from_parts(1_700_000_000_000, 12345);
    let text = encode(value).to_lowercase();
    assert_eq!(decode(&text).unwrap(), value);
}

#[test]
fn short_input_reports_length() {
    let err = decode("01ARZ").unwrap_err();
    assert_eq!(err, error::UlidError::InvalidLength { found: 5 });
}

#[test]
fn bad_character_is_located() {
    let err = decode("01ARZ3NDEKTSV4RRFFQ69G5FAU").unwrap_err();
    assert_eq!(err, error::UlidError::InvalidChar { ch: 'U', index: 25 });
}

#[test]
fn leading_character_over_seven_overflows() {
    let err = decode("81ARZ3NDEKTSV4RRFFQ69G5FAV").unwrap_err();
    assert_eq!(err, error::UlidError::Overflow);
}

#[test]
fn timestamp_sits_in_top_bits() {
    let value = from_parts(1_700_000_000_000, 0);
    assert_eq!(timestamp_ms(value), 1_700_000_000_000);
}

#[test]
fn epoch_formats_as_iso() {
    assert_eq!(format_timestamp(0), "1970-01-01T00:00:00.000Z");
}

#[test]
fn leap_day_formats() {
    assert_eq!(
        format_timestamp(1_709_164_800_000),
        "2024-02-29T00:00:00.000Z"
    );
}
