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

## Commit sign-off

For new contributions, read the [Developer Certificate of Origin 1.1](DCO) and add your own sign-off to each commit you submit. Contributions stay under the existing open-source license applicable to the files. You retain your copyright. The DCO requires no separate CLA, copyright assignment, additional patent waiver or general permission to relicense your work.

Sign only when you can certify one of clauses (a)–(c) and acknowledge clause (d). Check any employer or third-party rights that affect your authority to submit the work. Use your own contributor details with Git:

```sh
git commit -s
```

Git adds a trailer like this fictional example:

```text
Signed-off-by: Example Contributor <contributor@example.invalid>
```

For your own most recent unpublished commit, use `git commit --amend --no-edit -s`. For a shared branch or an open pull request, ask a maintainer how to correct a missing sign-off while preserving shared history. Only the contributor can certify their authority. Never add a sign-off on behalf of another person or automatically sign third-party, bot or AI-assisted work.

The trailer records this certification. Cryptographic signing, tests, review and security reporting follow the repository's existing procedures. The policy applies prospectively and leaves earlier commits and agreements intact.
