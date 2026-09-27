# Contributing

Thanks for considering a contribution. Issues and pull requests are welcome for
bug fixes, format changes, and documentation.

## Before opening a pull request

- Search existing issues and pull requests; describe the user-visible problem
  and expected behavior.
- Keep changes focused. Include or update a round-trip test when the on-disk
  format changes (`src/lib.rs`'s `tests` module round-trips a `Seed` through
  `write`/`read`).
- Any change to the binary layout (`SEED_MAGIC`, `SEED_VERSION`, or the
  tensor-table encoding) is a breaking format change — bump `SEED_VERSION` and
  say so explicitly in the pull request description.
- Never include real model weights, checkpoints, or other large binary
  artifacts in commits.

## Development setup

```sh
cargo build --release
cargo test
cargo fmt --check
cargo clippy --all-targets -- -D warnings
```

## Pull requests

Open a pull request against `main`. Include a concise summary and the commands
run. CI must pass before merge.

## Security reports

Do not report vulnerabilities in public issues or pull requests. Follow
[SECURITY.md](SECURITY.md) for private reporting.

## License

By contributing, you agree that your contribution is offered under the
repository's MIT OR Apache-2.0 license.
