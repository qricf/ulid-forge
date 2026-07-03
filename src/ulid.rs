//! Crockford base32 codec, clock, and timestamp helpers for 128-bit ULIDs.

use std::time::{SystemTime, UNIX_EPOCH};

use crate::error::UlidError;

/// Number of characters in an encoded ULID.
pub const ENCODED_LEN: usize = 26;

const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
const RAND_MASK: u128 = (1u128 << 80) - 1;
const MAX_LEAD: u8 = 7;

/// Encode a 128-bit value as a 26 character ULID string.
pub fn encode(value: u128) -> String {
    let mut out = [0u8; ENCODED_LEN];
    let mut rest = value;
    for slot in (1..ENCODED_LEN).rev() {
        out[slot] = ALPHABET[(rest & 0x1f) as usize];
        rest >>= 5;
    }
    out[0] = ALPHABET[(rest & 0x07) as usize];
    String::from_utf8(out.to_vec()).expect("alphabet is ascii")
}

/// Decode a ULID string back into its 128-bit value.
pub fn decode(text: &str) -> Result<u128, UlidError> {
    let bytes = text.as_bytes();
    if bytes.len() != ENCODED_LEN {
        return Err(UlidError::InvalidLength { found: bytes.len() });
    }
    let mut value = 0u128;
    for (index, raw) in bytes.iter().enumerate() {
        let digit = digit_of(*raw, index)?;
        if index == 0 && digit > MAX_LEAD {
            return Err(UlidError::Overflow);
        }
        value = (value << 5) | digit as u128;
    }
    Ok(value)
}

fn digit_of(raw: u8, index: usize) -> Result<u8, UlidError> {
    let ch = raw.to_ascii_uppercase();
    let digit = match ch {
        b'0'..=b'9' => ch - b'0',
        b'A'..=b'H' => ch - b'A' + 10,
        b'J'..=b'K' => ch - b'J' + 18,
        b'M'..=b'N' => ch - b'M' + 20,
        b'P'..=b'T' => ch - b'P' + 22,
        b'V'..=b'Z' => ch - b'V' + 27,
        _ => {
            return Err(UlidError::InvalidChar {
                ch: raw as char,
                index,
            })
        }
    };
    Ok(digit)
}

/// Combine a millisecond timestamp with 80 bits of randomness.
pub fn from_parts(timestamp_ms: u64, randomness: u128) -> u128 {
    ((timestamp_ms as u128 & ((1u128 << 48) - 1)) << 80) | (randomness & RAND_MASK)
}

/// Read the 48-bit millisecond timestamp out of a ULID value.
pub fn timestamp_ms(value: u128) -> u64 {
    (value >> 80) as u64
}

/// Current wall clock in milliseconds since the Unix epoch.
pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|span| span.as_millis() as u64)
        .unwrap_or(0)
}

/// Small xorshift generator seeded from the clock and the process id.
pub struct Rng {
    state: u128,
}

impl Rng {
    pub fn from_entropy() -> Self {
        let seed = ((now_ms() as u128) << 64)
            ^ ((std::process::id() as u128) << 32)
            ^ 0x9e37_79b9_7f4a_7c15;
        Rng { state: seed | 1 }
    }

    pub fn next_u128(&mut self) -> u128 {
        let mut x = self.state;
        x ^= x << 23;
        x ^= x >> 17;
        x ^= x << 26;
        self.state = x;
        x
    }
}

/// Build a fresh ULID for the current millisecond.
pub fn generate(rng: &mut Rng) -> u128 {
    from_parts(now_ms(), rng.next_u128())
}

/// Render a millisecond timestamp as RFC 3339 in UTC.
pub fn format_timestamp(ms: u64) -> String {
    let seconds = (ms / 1000) as i64;
    let millis = ms % 1000;
    let days = seconds.div_euclid(86_400);
    let rest = seconds.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{:03}Z",
        year,
        month,
        day,
        rest / 3600,
        (rest % 3600) / 60,
        rest % 60,
        millis
    )
}

fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    (if month <= 2 { year + 1 } else { year }, month, day)
}
