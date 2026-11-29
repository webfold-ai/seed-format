# Attribution

Preview build. Priors, algorithms, lifted code and dependencies behind `seed-format`. Anything not verifiable
from this repository alone is **UNVERIFIED**; it is never assumed fine.

*Not legal advice. Lifted-code findings need counsel review.*

Method: source headers and comments searched for `ported / adapted / based on / derived from / copied /
vendored`; format and code compared with the public formats it replaces. No external repository was diffed.

## A. Lifted or adapted code

None found. `src/lib.rs` (a reader, a writer and a bounds check) carries no copy or adaptation notice. The crate
was extracted from an earlier in-house crate (the repository's first commits record the extraction, and the
earlier crate is not public); the licence and authorship of that earlier crate are **UNVERIFIED** from here.

## B. Formats and priors (concepts only, no code taken)

| what | source | licence | how much | status |
|---|---|---|---|---|
| `.safetensors` (the format this one replaces) | Hugging Face `safetensors`, https://github.com/huggingface/safetensors | Apache-2.0 | none; the `.seed` byte layout is different (20-byte header, tensor table) | no code or layout copied; conceptual prior |
| GGUF / `.gguf` | ggml-org / llama.cpp | MIT | none | conceptual prior |
| bounded-allocation parsing of untrusted length fields | common secure-parsing practice | n/a | reimplemented | n/a |

The magic bytes `BEDROCK\0` are the format's historical eight bytes (from the earlier in-house crate) and are
kept for compatibility with existing sealed checkpoints; they imply no third-party origin.

## C. Dependencies

Listed from `cargo metadata` on the committed `Cargo.lock` (no copyleft, no unknown licences):

| crate | version | licence | source |
|---|---|---|---|
| wirefold | 0.1.0 | Apache-2.0 | git, `webfold-ai/wirefold` (public) |
| apeiron (transitive) | 0.1.0 | Apache-2.0 | git, `webfold-ai/apeiron` (public; a GitHub fork of `sanguinehost/apeiron`, upstream licence terms **UNVERIFIED**) |
| libc (transitive) | 0.2.191 | MIT OR Apache-2.0 | crates.io |

## D. Relicensing

`Cargo.toml` was `MIT OR Apache-2.0` and was changed to `Apache-2.0` only (with `LICENSE-MIT` removed) on
2026-11-07. Whether every contributor consented is **UNVERIFIED** (owner action). `LICENSE` has no copyright
holder line; `NOTICE` carries a placeholder the owner must confirm.
