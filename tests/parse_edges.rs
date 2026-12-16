#[path = "../src/error.rs"]
mod error;
#[path = "../src/ulid.rs"]
mod ulid;

use error::UlidError;
use ulid::decode;

#[test]
fn empty_input_reports_length() {
    assert_eq!(decode("").unwrap_err(), UlidError::InvalidLength { found: 0 });
}

#[test]
fn long_input_reports_length() {
    let text = "0".repeat(27);
    assert_eq!(
        decode(&text).unwrap_err(),
        UlidError::InvalidLength { found: 27 }
    );
}

#[test]
fn excluded_letters_are_rejected() {
    for ch in ['I', 'L', 'O', 'U'] {
        let mut text = String::from("01ARZ3NDEKTSV4RRFFQ69G5FAV");
        text.pop();
        text.push(ch);
        assert!(matches!(
            decode(&text).unwrap_err(),
            UlidError::InvalidChar { index: 25, .. }
        ));
    }
}

#[test]
fn punctuation_is_rejected() {
    let err = decode("01ARZ3NDEKTSV4RRFFQ69G5FA-").unwrap_err();
    assert_eq!(err, UlidError::InvalidChar { ch: '-', index: 25 });
}
