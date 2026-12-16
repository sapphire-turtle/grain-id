# Contributing

Thanks for taking a look at grain-id. The crate is small and deliberately
conservative, so most contributions are small too — which is exactly what makes
them easy to land.

## Before you start

- **Format changes are spec changes.** The 7-character, 35-bit, BASE32-with-
  aliases format is described in [SPECS.md](SPECS.md) and is what makes IDs
  interoperable between implementations. Anything that changes the encoding,
  the alphabet or the alias table needs a SPECS.md change in the same pull
  request, plus a discussion in an issue first — it is a breaking change for
  every ID already stored.
- **Entropy is a budget, not a free variable.** 35 bits is the whole design.
  Adding a prefix, a checksum or a longer form costs readability, so propose it
  in an issue with the trade-off spelled out rather than in a pull request.
- **Bug reports with a repro are the most useful things here.** "This string
  parses to X but should be Y" or "these two conversions disagree" is enough.

## Language

- **Code, comments, commit messages, specs and docs are in English.** These
  projects are open source, and English keeps the entry point low for outside
  contributors.
- **Existing Japanese comments and docs are grandfathered.** Leave them as they
  are, but convert a file to English when you touch it for another reason (the
  "boy-scout rule"). A translation-only commit is not required. **New**
  comments must be in English.

## Repository layout

- `crates/grain-id/` — the library crate.
- `cli/` — the `grain-id` reference binary (published as `grain-id-cli`).
- `fuzz/` — its own Cargo workspace holding the cargo-fuzz targets. The shared
  `cargo fmt` job does not cover it, so format it separately (see below).
- `SPECS.md` — the language-agnostic format specification.
- `RELEASING.md` — how releases are cut. Read it before touching versions.

## Local checks

The toolchain is pinned in `rust-toolchain.toml` so CI and local runs agree;
rustup picks it up automatically.

```sh
cargo fmt --all --check
cargo fmt --manifest-path fuzz/Cargo.toml --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all
cargo test -p grain-id --no-default-features --locked   # no_std path
cargo doc -p grain-id --no-deps --all-features          # must be warning-free
cargo deny check                                        # licenses, bans, sources, advisories
```

CI additionally builds for `thumbv7em-none-eabihf` and runs each fuzz target
for 60 seconds, so a change that only compiles with `std` will be caught.

### Fuzzing

```sh
cargo install cargo-fuzz
cd fuzz
cargo +nightly fuzz run parse -- -max_total_time=60
```

See [fuzz/README.md](fuzz/README.md) for what each target covers. Run the one
closest to your change: `parse` for anything touching decoding, `roundtrip` for
conversions, `serde` for the serde implementation.

### Benchmarks

```sh
cargo bench -p grain-id
```

The suite lives in `crates/grain-id/benches/grain_id.rs`. If you change the
encoding or decoding path, put the before/after numbers in the pull request —
being cheap is the whole point of the format.

## Keeping README.md and the crate docs in sync

`README.md` is generated from the crate documentation of `crates/grain-id`
between the `<!-- cargo-rdme start -->` and `<!-- cargo-rdme end -->` markers.
Edit the doc comment at the top of `crates/grain-id/src/lib.rs`, then run:

```sh
cargo install cargo-rdme
cargo rdme
```

Commit both files together. A README-only edit that the crate docs do not
contain will be overwritten by the next `cargo rdme` run.

## Commit messages and pull requests

- Use [conventional commits](https://www.conventionalcommits.org/) — `feat:`,
  `fix:`, `docs:`, `chore:`, `refactor:`, `test:`, `ci:`. release-plz reads
  them to pick the version bump: non-breaking changes are a patch, and a
  breaking change needs `!` (or a `BREAKING CHANGE:` footer) to become a minor.
  See [RELEASING.md](RELEASING.md).
- Reference the issue you close (`Closes #123`) in the pull request body.
- One concern per pull request. A formatting change and a behaviour change in
  the same commit makes the review harder and the revert worse.
- Pull requests are squash-merged, so the commit title becomes the changelog
  entry — write it as something a user would recognise.

## Releasing

You do not cut releases by hand. Pushing to `main` makes release-plz open or
update a release PR; the maintainer reviews and merges it. If your change is
breaking, say so in the pull request so the version bump is right.

## License

By contributing, you agree that your contributions are dual-licensed under
MIT or Apache-2.0, at the option of the user.
