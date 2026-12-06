<!-- LTex: Enabled=false -->
# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/) and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.6.0] - 2026-12-06

Summary: Added[5], Changed[1], Documentation[2], Fixed[10], Testing[1]

### Added

 - feat(random): seed generators, expose random_data
 - feat(misc): add random_inclusive
 - feat(payment): support more card issuers
 - feat(payment): generate card numbers per issuer
 - feat!: return jiff::Timestamp from datetime dates

### Fixed

 - fix(vehicle): generate realistic model years
 - fix(misc): replace simplerand with fastrand
 - fix(password): return the requested length
 - fix(random): reach the top of inclusive ranges
 - fix(misc): generate every digit and letter
 - fix(payment): make credit card numbers pass Luhn
 - fix(datetime): sample date_range beyond 1677-2262
 - fix(unique): seed uuid_v1 with real Unix time
 - fix(deps): update rust crate uuid to 1.29.3
 - fix(deps): update rust crate rand to 0.10.4

### Changed

 - refactor: replace chrono with jiff internally

## [0.5.4] - 2026-11-01

Summary: Chore[1], Fixed[9]

### Fixed

 - fix(deps): update rust crate uuid to 1.28.0
 - fix(deps): update rust crate rand to 0.10.3
 - fix(deps): update rust crate uuid to 1.26.1
 - fix(deps): update rust crate uuid to 1.24.1
 - fix(deps): update rust crate rand to 0.10.2
 - fix(deps): update rust crate uuid to 1.23.3
 - fix(deps): update rust crate uuid to 1.23.1
 - fix(deps): update rust crate rand to 0.10.1
 - fix(deps): update rust crate rand to v0.10.1 [security]

## [0.5.3] - 2026-03-28

Summary: Chore[1], Fixed[2]

### Fixed

 - fix: use ContextV1 replacing deprecated uuid::v1::Context
 - fix(deps): update rust crate uuid to 1.23.0

## [0.5.2] - 2026-03-14

Summary: Chore[1], Fixed[1]

### Fixed

 - fix(deps): update rust crate uuid to 1.22.0

## [0.5.1] - 2026-02-21

Summary: Chore[1], Fixed[2]

### Fixed

 - fix(deps): update rust crate uuid to 1.21.0
 - fix(deps): update rust crate rand to 0.10.0

## [0.5.0] - 2026-01-21

Summary: Changed[1], Chore[1], Fixed[4], Security[14]

### Fixed

 - fix(deps): update rust crate uuid to 1.19.0
 - fix(deps): update rust crate uuid to 1.18.1
 - fix(deps): update rust crate uuid to 1.1
 - fix(deps): update rust crate rand to 0.8.5

### Changed

 - refactor: convert to workspace structure

### Security

 - chore(deps): update rust crate uuid to 1.17.0
 - chore(deps): update rust crate uuid to 1.15.1
 - chore(deps): update rust crate uuid to 1.13.2
 - chore(deps): update rust crate uuid to 1.13.1
 - chore(deps): update rust crate uuid to 1.12.1
 - chore(deps): update rust crate uuid to 1.11.0
 - chore(deps): update rust crate uuid to 1.10.0
 - chore(deps): update rust crate uuid to 1.8
 - chore(deps): update rust crate uuid to 1.7
 - chore(deps): update rust crate uuid to 1.6
 - chore(deps): update rust crate uuid to 1.4
 - chore(deps): update rust crate uuid to 1.4
 - chore(deps): update rust crate uuid to 1.3
 - chore(deps): update rust crate uuid to 1.2

[Unreleased]: https://github.com/jerus-org/mockd/compare/v0.5.4...HEAD
[0.5.4]: https://github.com/jerus-org/mockd/compare/v0.5.3...v0.5.4
[0.5.3]: https://github.com/jerus-org/mockd/compare/v0.5.2...v0.5.3
[0.5.2]: https://github.com/jerus-org/mockd/compare/v0.5.1...v0.5.2
[0.5.1]: https://github.com/jerus-org/mockd/compare/v0.5.0...v0.5.1
[0.5.0]: https://github.com/jerus-org/mockd/releases/tag/v0.5.0

