# Contributing

Thanks for taking a look at grain-id. The crate is small and deliberately
conservative, so most contributions are small too — which is exactly what makes
them easy to land.

## Before you start

- **Format changes are spec changes.** The 7-character, 35-bit, BASE32-with-
  aliases format is described in [SPECS.md](SPECS.md) and is what makes IDs
  interoperable between implementations. Changing the encoding, the alphabet or
  an existing alias mapping changes the meaning of IDs already stored, so open
  an issue and change SPECS.md in the same pull request. Adding a *new* decode
  alias that does not move an existing mapping is not breaking, but it still
  belongs in SPECS.md.
- **Entropy is a budget, not a free variable.** 35 bits is the whole design.
  Adding a prefix, a checksum or a longer form costs readability, so propose it
  in an issue with the trade-off spelled out rather than in a pull request.
  Note that 35 bits is the format's *capacity*: an ID derived from a timestamp
  or a hash does not carry that much randomness.
- **Bug reports with a repro are the most useful things here.** "This string
  parses to X but should be Y" or "these two conversions disagree" is enough.

## Language

- **Code, comments, commit messages, specs and docs are in English.** These
  projects are open source, and English keeps the entry point low for outside
  contributors.
- **Existing Japanese comments and docs are grandfathered.** You do not have to
  translate a file you happen to touch; when you do write a comment or a doc
  paragraph, write it in English.

## Repository layout

- `crates/grain-id/` — the library crate.
- `cli/` — the `grain-id` reference binary (published as `grain-id-cli`).
- `fuzz/` — its own Cargo workspace holding the cargo-fuzz targets. Neither the
  shared `cargo fmt` job nor the workspace test run covers it, so handle it
  separately (below).
- `SPECS.md` — the language-agnostic format specification.
- `RELEASING.md` — how releases are cut. Read it before touching versions.

## Local checks

The toolchain is pinned in `rust-toolchain.toml` so CI and local runs agree;
rustup picks it up automatically. `.rustfmt.toml` uses a nightly-only option,
so formatting needs a nightly rustfmt even though everything else runs on the
pinned stable toolchain:

```sh
rustup toolchain install nightly --profile minimal --component rustfmt
cargo +nightly fmt --all -- --check
cargo +nightly fmt --check --manifest-path fuzz/Cargo.toml

cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --all-features --locked
cargo test -p grain-id --no-default-features --locked   # no_std path
cargo deny check                                        # licenses, bans, sources, advisories
```

CI runs clippy and the tests on Linux x86_64 and then repeats them on Linux
aarch64, macOS aarch64 and Windows x86_64, so a platform-only break shows up on
the pull request. Two more CI jobs go beyond what the commands above cover:

```sh
# no_std builds (CI runs both feature sets)
rustup target add thumbv7em-none-eabihf
cargo build -p grain-id --no-default-features --target thumbv7em-none-eabihf --locked
cargo build -p grain-id --no-default-features --features rand,serde,schemars \
  --target thumbv7em-none-eabihf --locked

# fuzz targets, 60s each (CI runs all three against the gnu target)
cargo install cargo-fuzz
cd fuzz
cargo +nightly fuzz run --target x86_64-unknown-linux-gnu parse -- -max_total_time=60
```

See [fuzz/README.md](fuzz/README.md) for what each target covers. Pick the one
closest to your change: `parse` for anything touching decoding, `roundtrip` for
conversions, `serde` for the serde implementation.

`cargo deny check` is not a per-PR gate: that workflow runs on pushes to `main`,
on changes to any `Cargo.toml`, `Cargo.lock` or `deny.toml`, on a weekly
schedule, and on manual dispatch. Run it yourself when you touch dependencies.
`cargo doc -p grain-id --no-deps --all-features` is likewise not a CI step, but
the crate docs are published, so keep them warning-free.

## Keeping README.md and the crate docs in sync

`README.md` is generated from the crate documentation of `crates/grain-id`
between the `<!-- cargo-rdme start -->` and `<!-- cargo-rdme end -->` markers.
Edit the doc comment at the top of `crates/grain-id/src/lib.rs`, then regenerate:

```sh
cargo install cargo-rdme
cargo rdme --workspace-project grain-id --intralinks-strip-links
```

The root manifest is a virtual workspace, so `--workspace-project` is required;
`--intralinks-strip-links` matches how the current README renders intra-doc
links (without it, cargo-rdme wants its own pinned nightly toolchain). Commit
both files together. Everything *between* the markers is regenerated from the
crate docs, so a hand edit there is silently reverted on the next run; edits
*outside* the markers (the License section, for instance) are yours to keep.

## Commit messages and pull requests

- Use [conventional commits](https://www.conventionalcommits.org/) — `feat:`,
  `fix:`, `docs:`, `chore:`, `refactor:`, `test:`, `ci:`. release-plz reads
  them to pick the version bump. Under the current pre-1.0 policy, non-breaking
  changes are a patch and `!` (or a `BREAKING CHANGE:` footer) makes it a minor;
  see [RELEASING.md](RELEASING.md) for the full rules, including the separate
  rule that a major update to a `links`-bearing `-sys` dependency must become a
  minor.
- Put the `!` or the `BREAKING CHANGE:` footer on the commit that actually
  lands, not only in the pull request description — release-plz reads commits.
- Reference the issue you close (`Closes #123`) in the pull request body.
- One concern per pull request. A formatting change and a behaviour change in
  the same commit makes the review harder and the revert worse.

## Releasing

You do not cut releases by hand. Pushing to `main` makes release-plz open or
update a release PR; the maintainer reviews and merges it. If your change is
breaking, say so in the pull request so the version bump is right.

## License

By contributing, you agree that your contributions are dual-licensed under
MIT or Apache-2.0, at the option of the user.
