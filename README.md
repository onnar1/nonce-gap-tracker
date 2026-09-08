# nonce-gap-tracker

Nonce gaps are painful to eyeball in a raw transaction log. This walks a
JSONL export, filters one account, and prints the missing ranges so you
can tell a stuck tx from one that never landed.

## what it does

- reads one JSON object per line with `address` and `nonce` fields
- matches addresses case-insensitively
- reports gaps as `gap after N: K missing`
- lists duplicate nonces and out-of-order arrivals
- exits 1 under `--strict` when the sequence is not clean

## usage

```
nonces txs.jsonl --address 0xabc
```

one log line looks like this:

```
{"address":"0xabc","nonce":7,"hash":"0xdead"}
```

output:

```
address 0xabc: 3 nonces, span 6..9
gap after 6: 2 missing
duplicates: none
out of order: 0
```

## caveats

- the first `nonce` key on a line wins; repeats inside one object are ignored
- offline only, no RPC calls and no chain state
- nonces that fail to parse are counted and skipped, not fatal
- u64 only, which covers anything you would see on an EVM chain

## tests

```
cargo test
```
