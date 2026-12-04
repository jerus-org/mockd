# CLAUDE.md

Rules for Claude Code working in this repository. They supplement the
organisation's shared agent rules, which the session's environment attaches as
a private repository. If that repository is not attached, say so before the
first commit and stop until the user confirms.

## Non-negotiable rules

These hold whether or not the shared rules are loaded.

- Never commit to `main`. Branch from a freshly fetched `origin/main`.
- Never merge, approve or close a pull request: open it, return the URL, and
  recommend closure.
- Stop and report before any commit, amend or push, and wait for "go",
  "commit and push" or "commit and pr".
- Commits are signed as the agent's GitHub account, never as
  `noreply@anthropic.com`. Check `git var GIT_AUTHOR_IDENT` before the first
  commit.
- Report a security finding privately, never in a public issue, PR, comment, doc
  or commit message. Say nothing public about it, not even that one exists.
- Never print a token or key.

## Overview

`mockd` is a Rust library of mock-data generators (names, addresses, dates,
payments, uuids and more) for tests and fixtures. Each generator family is a
Cargo feature; `default` is empty and `all` enables everything. Published to
crates.io as `mockd`.

## Architecture

- `Cargo.toml`: workspace; shared dependencies, lints and `rust-version`.
- `crates/mockd/`: the library crate.
  - `src/lib.rs`: feature-gated `pub mod` per generator family.
  - `src/misc.rs`: shared helpers (random selection, current year); enabled by
    the `misc` feature, which most features pull in.
  - `src/testify/`: test helper `exec_mes`; outputs are random, so tests assert
    shape, not values.
- `pcu.toml`: the `verify-signatures` policy. It is read from `main`, never from the
  branch under review. Only GitHub App bot addresses go in its allow list; people
  are trusted by being collaborators with write access.
- `deny.toml`: licence, ban and advisory policy.
- Generated or derived, never edit by hand: `Cargo.lock`, `PRLOG.md` (pcu),
  `crates/mockd/CHANGELOG.md` (gen-changelog, run by `release-hook.sh`).

## Development commands

What CI runs (`.circleci/config.yml`, toolkit orb jobs):

```bash
cargo fmt --all -- --check
cargo clippy --all --tests --all-features -- -D warnings
cargo nextest run --workspace --all-features
cargo test --doc
cargo audit
cargo msrv verify
```

CI also builds each feature on its own (`test_features` matrix). After touching
a feature's dependencies, run `cargo check -p mockd --no-default-features
--features <feature>` for it. Re-run the format check after every edit.

## Repository-specific rules

- Red/green TDD: write the failing test, show it fail, then make it pass. Write
  characterisation tests before refactoring and mutation-check them. Put
  `#[cfg(test)]` modules at the end of the file.
- Time-dependent code takes the clock as a parameter in a small pure function so
  tests use fixed values, with an independent oracle for the live clock.
- `rust-version` (1.85) is the genuine minimum. It is set in `Cargo.toml` and
  repeated as `min_rust_version` in `.circleci/config.yml`; keep them equal.
- Public return types are part of the API. Changing one is a breaking change:
  open an issue first, bump the minor version (0.x) and say so in the PR.
- Run `/code-review` once per PR, on the final diff, before the commit. Report
  the findings and stop. Docs-only PRs skip it.
- File a follow-up as an issue as soon as it is found, labelled `investigate`,
  with the evidence, why it was deferred, the options and a recommendation.
- Conventional Commits, subject under 50 characters, `git commit -s`, GPG-signed.
  Commits made with Claude Code carry the `Generated-by` and `Claude-Session`
  trailers described in the shared rules. Never write the literal CI-skip token
  in a commit or PR message.

## CI/CD

- CircleCI only (`.circleci/config.yml`), toolkit orb `jerus-org/circleci-toolkit`
  (Renovate bumps it). `.github/` holds `CODEOWNERS` only.
- Pull-request jobs: signature verification (reads `pcu.toml` from `main`), required and optional builds,
  common tests, idiomatic Rust (fmt/clippy), doc build, per-feature builds,
  security audit. `main` adds SonarCloud and coverage.
- Release: `cargo release` from `main` (`release.toml`; signed commit and tag
  `v<version>`), with `release-hook.sh` regenerating the changelog.
