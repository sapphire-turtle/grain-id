# Contributing to grain-id

Thanks for wanting to contribute! This guide covers how to get set up,
how the repository is laid out, and what we expect from a pull request.

## Ground rules

- **Issues first for anything non-trivial.** A bug fix, a new API surface, a
  behavior change: open an issue describing it before writing code, so the
  design can be discussed before it is built. Typos, doc gaps and small
  obvious fixes are fine to send directly.
- **The spec is the source of truth.** `SPECS.md` defines the grain-id format
  (alphabet, encoding, range). If your change alters the *format* — not just
  the implementation — it needs a spec change too, and that is always
  discussed in an issue first.
- **One concern per branch/PR.** A PR does one thing: one feature, one fix,
  one doc pass. Small, reviewable PRs get merged; big ones rot.

## Development setup

You need a stable Rust toolchain (see `rust-toolchain.toml`) and `cargo`.
The workspace is small:

```bash
git clone git@github.com:sapphire-turtle/grain-id.git
cd grain-id
cargo build --workspace --all-features
cargo test --workspace --all-features
```

There are no code generators or submodules — the `prost` and `rusqlite`
integrations (and the `grain-id-proto` submodule they needed) were dropped in
0.18-era work; see the crate docs for the current feature list.

### Repository layout

| Path | What it is |
|------|------------|
| `crates/grain-id/` | the library crate |
| `cli/` | the `grain-id` command-line tool |
| `fuzz/` | libFuzzer targets (nightly toolchain) |
| `SPECS.md` | the format specification |
| `README.md` | overview and quick start |

### Feature flags

The library is `no_std`-compatible (no allocator needed). Its features:

- `std` (default) — standard-library conveniences
- `rand` (default) — random ID generation
- `serde` — serialization support
- `schemars` — JSON Schema support
- `arbitrary` — fuzzing support

Always test with `--all-features` **and** with `--no-default-features` when
touching feature-gated code; a change that breaks the `no_std` build is the
classic failure mode here.

## Before opening a PR

Run the full local gate:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test --workspace --no-default-features   # the no_std path
```

CI runs fmt, tests, clippy, cargo-deny and a semver check on top of the
three platform test jobs; a PR that passes the gate above should come out
clean.

## Commits and pull requests

- Commit messages and PR titles use the conventional-commit style
  (`feat:`, `fix:`, `docs:`, `refactor:`, `test:`, `chore:`), with an optional
  scope such as `fix(cli):`.
- Describe *why* in the PR body, not just *what*. Link the issue it closes.
- Tests: new behavior comes with tests. The integration tests live in
  `crates/grain-id/tests/` and `cli/tests/`; unit tests live next to the code.
- Don't merge your own PR — releases and merges are handled by the
  maintainer through release-plz (see `RELEASING.md`).

## Fuzzing

The `fuzz/` directory holds libFuzzer targets. They need a nightly
toolchain and `cargo-fuzz`:

```bash
cd fuzz
cargo +nightly fuzz run <target>
```

Findings from fuzzing make excellent issues — include the minimized input and
the crash reproducer command.

## Releasing

Handled by the maintainer with release-plz; see `RELEASING.md`. Contributors
do not need to touch versions or the changelog.

## Code of conduct

Be decent to each other. Disagree with arguments, not people. Review
comments are about the code.
