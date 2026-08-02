# ulid-forge

A small ULID generator and parser for webhook payload ids. Every event that
leaves a service gets a sortable 26 character id, so consumers can order
deliveries by creation time without carrying a second timestamp field.

## Quick start

cargo run --quiet -- --count 3

```
01J8Z0R4TQ7X3M2K5V9BN6HDAC
01J8Z0R4TQ7X3M2K5V9BN6HDAE
01J8Z0R4TQ7X3M2K5V9BN6HDAH
```

Decode one id instead of generating:

```
cargo run --quiet -- --parse 01J8Z0R4TQ7X3M2K5V9BN6HDAC
```

```
ulid      01J8Z0R4TQ7X3M2K5V9BN6HDAC
timestamp 1724000000123
datetime  2024-08-18T16:53:20.123Z
```

## How it works

A ULID is 128 bits written as 26 Crockford base32 characters. The top 48 bits
are a millisecond clock and the remaining 80 bits are random. Because the
clock sits first, lexicographic order matches creation order, which keeps
webhook queues and log files naturally sorted.

The crate has no dependencies. `src/ulid.rs` holds the codec, the clock, the
xorshift generator, and the timestamp formatter. `src/error.rs` holds the one
error enum. `src/main.rs` is a thin flag parser around both.

## Options

| flag | default | meaning |
| --- | --- | --- |
| `--count`, `-c` | `1` | number of ids to print, from 1 to 1000 |
| `--parse`, `-p` | none | decode one id and print its timestamp |
| `--help`, `-h` | none | print the flag summary |

Exit codes are `0` on success and `2` for a bad flag, a bad count, or an id
that fails to decode. Errors go to stderr.

## Output format

Generation prints one id per line and nothing else, so the output pipes into
`xargs` or `jq -R` cleanly. Parsing prints three aligned fields: the
normalised id, the raw millisecond value, and an RFC 3339 UTC timestamp.
Lowercase input is accepted when parsing; the printed id is always uppercase.

## Project layout

```
Cargo.toml
src/error.rs         error enum shared by codec and cli
src/ulid.rs          codec, clock, rng, timestamp formatting
src/main.rs          flag parsing and output
tests/ulid_tests.rs
```

## Development

```
git clone https://github.com/qricf/ulid-forge
cd ulid-forge
cargo test
cargo check --all-targets
```

## Limitations

Randomness comes from a xorshift generator seeded with the clock and the
process id, so ids are unique enough for payload keys but not suitable as
secrets. Two ids made in the same millisecond are not monotonic.

MIT licensed, see `LICENSE`.
