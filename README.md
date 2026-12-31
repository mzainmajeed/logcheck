
# logcheck

![CI](https://github.com/mzainmajeed/logcheck/actions/workflows/ci.yml/badge.svg)

A small Rust command-line tool that analyzes a web server log file.
It counts 2xx, 4xx and 5xx responses, lists the paths with the most
errors, and exits with code 2 if the error rate is above 5%, so it
can be used as a pass/fail check in a pipeline.

## Usage

    cargo run -- sample.log

## Development

    cargo fmt --check
    cargo clippy -- -D warnings
    cargo test
    cargo build --release

## CI

GitHub Actions runs the formatting check, clippy, the tests and a
release build on every push to `main`. The built binary is uploaded
as an artifact named `logcheck-linux`.

## Releases

Every push or merge to `main` is tested and built on Linux and Windows.
If both pass, GitHub Actions creates a `release/vX.Y.Z` branch and a GitHub
Release with release notes and downloadable programs.

- Default: patch version goes up (0.2.2 to 0.2.3)
- `#minor` in the commit message: 0.2.2 to 0.3.0
- `#major` in the commit message: 0.2.2 to 1.0.0
Release practice.
