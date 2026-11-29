# Contributing

> Preview build: research code, no stability, compatibility or support guarantee. Record the source and licence of any code you did not write in `ATTRIBUTION.md`.

Thanks for considering a contribution. Issues and pull requests are welcome for
bug fixes, new dtypes, format changes, and documentation.

## Before opening a pull request

- Search existing issues and pull requests; describe the user-visible problem
  and expected behavior.
- Keep changes focused. Add or update a round-trip test in `src/lib.rs` when
  changing the on-disk format (`write`/`read`).
- Any change to a length field's meaning or bound (`name_len`, `ndims`,
  `data_len`, `MAX_REASONABLE_ALLOC`) must keep or extend the
  `rejects_absurd_tensor_data_len_without_allocating`-style test that proves a
  malformed file is rejected before an unbounded allocation is attempted — see
  [SECURITY.md](SECURITY.md).
- `SEED_VERSION` gates the format on read; bump it if you change the wire
  layout in a way older readers can't handle, rather than silently reinterpreting
  bytes.
- Never include real model weights, checkpoints, or other large binary
  artifacts in commits.

## Development setup

```sh
cargo build
cargo test
cargo fmt --check
cargo clippy --all-targets -- -D warnings
```

## Pull requests

Open a pull request against `main`. Include a concise summary, the commands
run and their outcomes, and note any format/compatibility impact. CI must pass
before merge.

## Security reports

Do not report vulnerabilities in public issues or pull requests. Follow
[SECURITY.md](SECURITY.md) for private reporting.

## License

By contributing, you agree that your contribution is offered under the
repository's Apache-2.0 license.
