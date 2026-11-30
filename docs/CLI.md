# 🌈 Native CLI

The executable is named `pequalnphash`, matching the Rust crate.

Planned command interface:

```text
pequalnphash hash --variant <1|2|3> (--text TEXT | --file PATH)
  [--format raw|cid] [--codec raw|unixfs] [--blockstore DIR]
```

- Raw emits the visible `24xN` marker and hexadecimal digest.
- CIDv1 + `raw` emits an opaque raw-codec block CID (0x55).
- CIDv1 + `unixfs` uses a UnixFS file DAG profile: 256 KiB fixed-size chunks, balanced layout, raw leaves, width 174, and DAG-PB internal nodes. Every block must use the selected pequalnpHash composition as its multihash.
- `--blockstore DIR` persists the DAG blocks for later serving or CAR export.
- Every algorithm receives the exact bytes read from `--text` (UTF-8) or `--file`. No prefix, framing, domain label, context, salt, nonce, or composition identifier is added.

CID generation is deterministic for identical input bytes.

The importer profile must be pinned and tested against Kubo-compatible UnixFS fixtures before claiming byte-for-byte interoperability. UnixFS permits multiple chunkers and DAG layouts, so the profile parameters are part of the identifier semantics.
