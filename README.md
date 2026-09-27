# seed-format

seed-format extracted from fold monorepo. Ptyktos primitives underneath.

## What it is

seed-format is part of the Ptyktos substrate — a Rust-native stack extracted from
the Ptyktos fold monorepo and now published as a stand-alone crate.

## Build

```sh
cargo build --release
```

## Surfaces

| Surface | Where |
|---|---|
| Crate root | `src/lib.rs` |
| Binary (if any) | `src/bin/<bin>` |

## Integration

Pin via Cargo:

```toml
[dependencies]
seed-format = { path = "../seed-format" }
```

Ptyktos substrate: crates.io: `seed-format`

## License

SPDX: `MIT OR Apache-2.0`. Ptyktos substrate (fold-extracted).
