# nonce-gap-tracker

Reads a JSONL transaction log, keeps only the entries for one account and
reports where the sequential nonce series breaks. Missing values, duplicates
and out-of-order entries are all called out, which makes a stuck transaction
easier to spot after an RPC endpoint drops a response.

## Quick start

```
cargo build --release
./target/release/nonce-gap-tracker txs.jsonl --address 0xabc
```

Examples below abbreviate the binary as `nonces`.

## Usage

```
nonces <log.jsonl> --address <addr>
```

| Flag | Value | Notes |
| --- | --- | --- |
| `--address`, `-a` | `0x...` | account to inspect, required |
| `--help`, `-h` | none | print usage and exit 0 |

## Input format

One JSON object per line. Only `address` and `nonce` are read; every other key
is ignored, so raw RPC responses can be piped in unchanged.

```
{"address":"0xabc","nonce":4}
{"address":"0xabc","nonce":5}
{"address":"0xabc","nonce":7}
{"address":"0xdef","nonce":0}
```

## Output

```
$ nonces txs.jsonl --address 0xabc
address 0xabc
transactions 3
range 4..=7
gap 6..=6 missing 1
```

A `duplicates` line lists repeated nonces once each, and `regressions` counts
entries that arrive below the previous nonce in log order.

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | nonce series is complete and ordered |
| 1 | gaps, duplicates or regressions found |
| 2 | bad arguments or unreadable log |

## Tests

```
cargo test
```

Unit tests cover parsing, gap ranges, duplicate collapsing and the empty-result
error path; no network access is required.
