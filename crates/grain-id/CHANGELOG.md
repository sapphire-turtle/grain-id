# Changelog

All notable changes to this workspace will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.17.4](https://github.com/sapphire-turtle/grain-id/compare/v0.17.3...v0.17.4) - 2026-12-30

### Other

- Merge pull request #169 from sapphire-turtle/dependabot/cargo/cargo-7433df1a81
- *(deps)* Bump jsonschema from 0.66.1 to 0.67.0 in the cargo group

## [0.17.3](https://github.com/sapphire-turtle/grain-id/compare/v0.17.2...v0.17.3) - 2026-12-21

### Other

- review-gate fixes — from_byte_suffix, total-parsing wording, 2^17.7, feature note, blank line
- ID-system comparison in README, SECURITY.md (#17, #19)

## [0.17.2](https://github.com/sapphire-turtle/grain-id/compare/v0.17.1...v0.17.2) - 2026-12-18

### Other

- *(deps)* Bump the cargo group across 1 directory with 7 updates
- correct the benchmark table — grain-id's encode is slower than a fixed UUID's
- review round 2 — move stored_sizes to an integration test, fix claims
- address review round 1 — symmetric encode rows, honest README table
- add criterion benchmarks for encode/decode/random/size ([#18](https://github.com/sapphire-turtle/grain-id/pull/18))

## [0.17.1](https://github.com/sapphire-turtle/grain-id/compare/v0.17.0...v0.17.1) - 2026-11-19

### Other

- *(deps)* migrate from chrono to jiff
- *(deps)* Bump jsonschema from 0.59.0 to 0.61.1

## [0.17.0](https://github.com/sapphire-turtle/grain-id/compare/v0.16.0...v0.17.0) - 2026-10-25

### Other

- drop package.homepage, which duplicates repository
- *(deps)* update jsonschema requirement from 0.52 to 0.59
- deprecate GrainId::as_u64 in favour of to_u64
- [**breaking**] clean up the grain-id crate and fix panics found by fuzzing
- [**breaking**] drop prost, rusqlite, sea-orm and digest integrations
- update repository URLs to sapphire-turtle
- move to a virtual workspace (crates/grain-id, cli)

## [0.16.0](https://github.com/fluo10/grain-id/compare/v0.15.0...v0.16.0) - 2026-08-29

### Other

- test and lint with --all-features
- *(deps)* [**breaking**] update rusqlite to 0.40, sea-orm to 2.0, sha3 to 0.12
- bump actions/checkout from 6 to 7
- add cargo-deny for license and advisory checks
- add RELEASING.md describing release-plz flow and -sys policy
- *(release)* introduce release-plz for version bumps and crates.io publishing
- *(deps)* Bump softprops/action-gh-release from 2 to 3

## 0.15.0 - 2026-04-14

### Added

- `GrainId::from_byte_prefix` public method for constructing an ID from a byte prefix
- Byte prefix/suffix API for range-based queries

### Changed

- Deprecate legacy bytes methods in favor of new prefix/suffix API

### Removed

- `redb` feature and its integration

## 0.14.2 - 2026-04-12

### Changed

- Bump `redb` from 3.1.0 to 4.0.0
- Bump `jsonschema` (dev) from 0.45 to 0.46
- Bump `actions/checkout` from v4 to v6
- Bump `actions/upload-artifact` from v4 to v7
- Bump `actions/download-artifact` from v4 to v8

### Added

- Add `publish` job to release workflow for automatic publishing to crates.io
- Add Dependabot configuration for GitHub Actions
- Add workflow to auto-merge Dependabot patch updates
- Group Cargo patch dependency updates in Dependabot

## 0.14.1 - 2026-04-03

### Changed

- Upgrade `digest` to v0.11
- Consolidate `md-5`, `sha1`, `sha2`, `sha3` as workspace dependencies

## 0.14.0 - 2026-03-29

### Added

- `GrainIdPrefix` type for prefix-based range filtering
- `GrainIdPrefix` support for `prost`, `serde`, and `schemars` features
- Hash-based `GrainId` generation via `digest` feature (`GrainId::from_digest`)
- (`grain-id-cli`) `md5`, `sha1`, `sha256` subcommands for hash-based ID generation

### Changed

- (`grain-id-cli`) Rename binary from `grain-id-cli` to `grain-id`

## 0.13.0 - 2026-03-28

### Changed

- Rename crate from `caretta-id` to `grain-id`
- Rename type `CarettaId` to `GrainId`
- Rename module `caretta_id` to `grain_id`
- Rename example `caretta-id-cli` to `grain-id-cli`
- Rename example `caretta-id-prost-example` to `grain-id-prost-example`
- Update proto submodule to `grain-id-proto`

## 0.12.1 - 2026-03-25

### Changed

- Bump `rusqlite` from 0.37.0 to 0.39.0
- Bump `jsonschema` from 0.37 to 0.45

### Fixed

- Update `rusqlite` implementation to be compatible with 0.39.0 API changes

## 0.12.0 - 2026-03-14

### Added

- `increment()` method to `CarettaId` for wrapping increment by 1, enabling collision-free ID generation without sleeping when two IDs are generated within the same decisecond.

### Changed

- Fix CI workflows
- Run `cargo fmt` and `cargo clippy`

### Removed

- (`caretta-id-cli`) Deprecated `generate` subcommand test

## 0.11.0 - 2026-03-11

### Changed

- Bump versions of dependencies

### Removed

- Deprecated old caretta id format
  - `CarettaIdS`
  - `CarettaIdD`
  - `CarettaIdT`
  - `CarettaIdQ`

## 0.10.0 - 2025-12-01

### Added

- Convertion from `core::time::Duration` and `std::time::SystemTime`
- `wrapping_sub` function for handling negative duration.
- (`caretta-id-cli`) Add `random` and `timestamp` subcommand.

### Deprecated

- (`caretta-id-cli`) `generate` subcommand.

## 0.9.1 - 2025-11-19

- Fix errors about `no_std` and `serde` feature 

## 0.9.0 - 2025-11-19

### Changed

- For non human readable format, update implemention of `Serialize`/`Deserialize` trait to serialize to ( and deserialize from ) `u64` if `is_human_readable` returns false.
- Update tests and documents about serde and bytes conversion.

### Removed

- Tests for deprecated triplet-based IDs

## 0.8.1 - 2025-11-18

### Added

- bytes conversion

## 0.8.0 - 2025-11-16

### Added

- New `CarettaId` format like `0123abc`

### Deprecated
- All old caretta id format
  - `CarettaIdS`
  - `CarettaIdD`
  - `CarettaIdT`
  - `CarettaIdQ`

## 0.7.0 - 2025-11-14

### Added

- `redb` feature

### Changed

- **Rename `mtid` to `caretta-id`**

## 0.6.0 - 2025-10-21

### Added

- `from_proto_lossy` method for lossy conversion between rust struct and protobuf definition.

### Changed

- Rename `from_int_lossy` to `from_uint_lossy`
- Move protobuf conversion implemention to each mtid's submodule.

## 0.5.0 - 2025-10-20

### Changed

- Split protobuf definitions to [submodule](https://github.com/fluo10/mtid-proto).
- Fix field name of protobuf difinitions from `id` to `value`

## 0.4.0 - 2025-10-19

### Changed

- Refactor internal module structure.
- Rename `prost` module to `proto`

## 0.3.0 - 2025-10-18

### Added

- Public `triplet` module and `alphabet` module for references.
- Fuzzing tests
- `arbitrary` feature.

### Changed

- (`mtid-cli`) Length options become required.
- Rewrite internal character decoding function.

## 0.2.1 - 2025-10-16

### Added
- Document on docs.rs now contains all features with labels.
- (`mtid-cli`) Licenses.

### Changed
- (`mtid-cli`) Bump `mtid` to `v0.2.1`.

### Removed
- Unnecessary files like `.gitignore`, `.vscode` and `.github` are removed from published package.

## 0.2.0 - 2025-10-15

### Added

- `rand` feature (as default feature)
  - Dependencies on `rand` crate is now optional.
- Optional feature flags:
  - `std` (Default feature): Enable `std` features.
  - `rand` (Default feature): Enable random MTID generation. 
- `no_std` support by disable default `std` feature

### Changed

- Bump version of `rand` crate to `0.9.2`
- `MTID::random()` functionsnow uses thread_rng by default, so no arguments are required.
- Dependencies on `rand` crate is now optional.
- `Error` type has been almost completely rewritten to support `no_std`.
- The functions for conversion with strings has been almost completely rewitten to support `no_std`.
- (`mtid-cli`) Bump `mtid` to `v0.2.0`.

### Removed
- Dependency on `thiserror` crate

## 0.1.0 - 2025-10-13

### Added

- Initial release with multi-length triplet ID support
- `Stid`: Single triplet ID (3 characters)
- `Dtid`: Double Triplet ID (7 characters with delimiter)
- `Ttid`: Triple Triplet ID (11 characters with delimiter)
- `Qtid`: Quadruple triplet ID (15 characters with delimiter)
- Support for random ID generation
- String parsing with ambiguous character handling
- Integer conversion (to/from)
- Optional feature flags:
  - `serde`: Serialization/deserialization support
  - `rusqlite`: SQLite database integration
  - `sea-orm`: SeaORM ORM integration
  - `prost`: Protocol Buffers support
- (`mitd-cli`) Initial release example cli tool with 3 subcommands
  - `generate`: generate random id
  - `encode`: encode integer to string
  - `decode`: to decode string to integer
