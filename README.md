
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
