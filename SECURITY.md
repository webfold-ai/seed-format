# Security policy

> Preview build: no support or response-time guarantee; reports are handled on a best-effort basis.

## Report a vulnerability

Contact: `security@webfold.ai`, or use GitHub private vulnerability reporting as described below.
Use GitHub's private vulnerability reporting: the **Security** tab of
https://github.com/webfold-ai/seed-format, then **Report a vulnerability**. Do not
open a public issue for an unpatched vulnerability. Include the affected
version or commit, impact, and steps to reproduce.

## Supported versions

Pre-1.0: only the latest `main` is supported.

## Security-relevant behavior

`.seed` is a checkpoint format explicitly meant to replace downloading and
parsing `.safetensors` files from sources like the HuggingFace Hub — in other
words, `Seed::read`/`Seed::load` are meant to be pointed at files whose
provenance you may not fully control. There is no `unsafe` code in this crate.

`Seed::read` parses several attacker-influenced length fields directly from
the file (`name_len`, `ndims`, `data_len`) before allocating buffers of that
size. Each is checked against `MAX_REASONABLE_ALLOC` (64 GiB) before any
allocation happens, specifically to reject a malformed or malicious file that
claims an absurd length and would otherwise cause an out-of-memory abort —
see the `rejects_absurd_tensor_data_len_without_allocating` test. This bound
is generous relative to any real tensor or name; if a legitimate use case
ever needs more, raise the constant deliberately rather than removing the
check.

`Seed::read` does not otherwise validate tensor shape against `data_len`
(e.g. that `shape.iter().product() * dtype.size_bytes() == data.len()`) —
a malformed file can produce a `Tensor` whose `data` doesn't match its
declared `shape`/`dtype`. Callers that compute over the tensor data should
not assume this invariant holds for files from an untrusted source.

## Dependency and release security

Rust dependencies are recorded in `Cargo.lock`; CI builds against it. Pull
requests and scheduled workflows run RustSec advisory checks, cargo-deny
policy checks, and SBOM generation.
