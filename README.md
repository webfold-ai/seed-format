# `seed-format`

> **Preview build.** Research code, not published to crates.io (`publish = false`), no stability, compatibility or support guarantee, results not peer reviewed.

> The `.seed` model checkpoint format. Storage = execution.

A `.seed` is a sealed model checkpoint: the weights, sealed once and then loaded directly. It replaces the
`.safetensors` + hub-download path — no safetensors parse, no hub round-trip, no Python in the load path.

`seed-format` is the format definition and the Rust reader/writer for it. The inference engine that
*executes* a seed is a separate component and is not part of this repository.

## The format

A `.seed` is a flat binary, little-endian throughout:

```
[header][tensor_table]
```

**header** (20 bytes)

| field | bytes | meaning |
|---|---:|---|
| magic | 8 | `BEDROCK\0` — the format's original eight bytes |
| version | 4 | `u32`, currently `1` |
| n_tensors | 4 | `u32`, how many tensors follow |
| vocab_size | 4 | `u32` |
| order | 4 | `u32` |

**tensor_table** — one entry per tensor, in the store's iteration order:

```
[name_len][name][ndims][shape...][dtype][data_len][data]
```

`name_len` is a `u32`, `shape` is `ndims` × `u64`, `dtype` is one byte, `data_len` is a `u64` and `data` is the
raw little-endian element bytes. The element types are `F32`, `F16`, `BF16`, `I64`, `I32` and `U8`.

Two honest notes about the format as it stands:

- **The magic bytes are historical.** They are the eight bytes the format was born with, and they are part of
  every sealed checkpoint in existence. Changing them would invalidate all of them, so they stay until a
  version 2 defines a new magic. The crate name and the documentation use `seed`; the bytes do not.
- **There is no tokenizer section in the file today.** The format's vocabulary travels in the header
  (`vocab_size`, `order`); the module documentation also describes a trailing n-gram counter section, which the
  current writer does not emit. The reader and the writer agree with each other, and that agreement is what
  the round-trip test checks.

## Use it

```rust
use seed_format::{DType, Seed, Tensor};

let mut seed = Seed::new();
seed.add_tensor(Tensor {
    name: "model.layers.0.w".into(),
    shape: vec![64, 64],
    dtype: DType::F32,
    data: vec![0u8; 64 * 64 * 4],
});
seed.vocab_size = 32_000;
seed.order = 1;

seed.save("model.seed")?;              // or seed.write(&mut writer)
let loaded = Seed::load("model.seed")?; // or Seed::read(&mut reader)
let w = loaded.get("model.layers.0.w");
```

The tensor store is `wirefold::Table` from the public `webfold-ai/wirefold` crate (a git dependency).

## What this crate does not do

- It does not infer. Loading a seed gives you the tensors; running them is the engine's job.
- It does not convert checkpoints. It reads and writes the `.seed` format; sealing a Hugging Face checkpoint
  into one is the tool that produces it.
- It does not verify model provenance. A seed carries weights and two header numbers, nothing else.

## Safety

Every length field read from an untrusted file is bounded before a buffer of that size is allocated
(`MAX_REASONABLE_ALLOC`, 64 GiB): a malformed or malicious file that claims an absurd length is rejected with
an `InvalidData` error instead of being handed to the allocator. The magic and the version are checked before
anything else is parsed, and an unknown version is refused rather than guessed at.

## State

- The crate is small and complete: a reader, a writer, six element types, and the bounds above.
- Four tests: the round trip, the absurd-length rejection (without allocating), the element sizes, and the
  magic check.
- CI runs `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test`; OpenSSF
  Scorecard and a supply-chain workflow run alongside.

```sh
git clone https://github.com/webfold-ai/seed-format.git
cd seed-format
cargo test
```

There is no published measurement of this format's throughput: the crate is a serialisation format, and the
numbers that matter for it (bytes per checkpoint, load time) are properties of the checkpoints, not of the
format. Nothing is claimed here that has not been measured.

## Attribution

See [ATTRIBUTION.md](ATTRIBUTION.md) and [NOTICE](NOTICE). Extracted from an earlier in-house crate; the format, the seal path and the load path are Webfold AI work (no third-party code found; see ATTRIBUTION.md for what could not be verified).

## License, security, contributing

[Apache-2.0](./LICENSE) · [`SECURITY.md`](./SECURITY.md) · [`CONTRIBUTING.md`](./CONTRIBUTING.md)


*Not legal advice. Lifted-code and licence findings need counsel review.*
