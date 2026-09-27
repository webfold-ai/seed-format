# Security policy

## Report a vulnerability

Email **security@ptyktos.com** to report a suspected vulnerability. Do not
open a public issue for an unpatched vulnerability. Include the affected
version or commit, impact, and steps to reproduce.

Once GitHub private vulnerability reporting is enabled in repository settings,
reports can also be submitted through
[GitHub Security Advisories](https://github.com/Ptyktos/seed-format/security/advisories/new).

## Supported versions

Pre-1.0; only the latest `main` is supported.

## Security-relevant behavior

`Seed::read` (and `Seed::load`) deserialize a `.seed` file's binary layout
directly: tensor name length, dimension count, and per-tensor byte-length
fields are read from the file and used immediately to size allocations
(`vec![0u8; name_len]`, `Vec::with_capacity(ndims)`, `vec![0u8; data_len]`)
with no upper bound. **A corrupted or maliciously crafted `.seed` file can
claim an arbitrarily large `data_len`/`ndims` and drive an out-of-memory
allocation before any content is validated.** Only load `.seed` files you
trust the origin of (files you sealed yourself, or that came from a trusted
pipeline) — do not parse `.seed` files sourced directly from untrusted
network input without a size cap in front of this crate.

Beyond that, the format has no cryptographic signing or integrity check of
its own: `SEED_MAGIC`/`SEED_VERSION` catch gross corruption, not tampering.

## Dependency and release security

Rust dependencies are recorded in `Cargo.lock`. Pull requests and scheduled
workflows run RustSec advisory checks, cargo-deny policy checks, SBOM
generation, and OpenSSF Scorecard.
