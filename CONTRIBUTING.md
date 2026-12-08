# Contributing to Asset Forge

Thank you for your interest in contributing to Asset Forge.

## Development Requirements

- Rust 1.75+ (`rustup`, `cargo`, `clippy`)
- Node.js 22+ (for Atlas boundary checks and the optional Astro docs site under `site/`)

## Local Verification

Before opening a pull request, run the full workspace check suite:

```bash
cargo check --workspace --all-targets
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
npx --yes @dogfood-lab/atlas@1.28.0 check
```

## Fuzzing

Fuzz targets live under `fuzz/` using `cargo-fuzz` (`libfuzzer-sys`), with deterministic corpus regression tests in `crates/ship-testkit/tests/fuzz_corpus.rs` executed by `cargo test --workspace`.

To run a libFuzzer target locally (requires nightly Rust and `cargo-fuzz`):

```bash
cargo +nightly fuzz run spec_pipeline
cargo +nightly fuzz run curve_eval
cargo +nightly fuzz run glb_export
```

## Pull Requests

1. Fork the repository and branch from `main`.
2. Keep changes focused and include tests for new behavior or bug fixes.
3. Ensure `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, and the Atlas check pass cleanly.
4. Open a pull request against `main` describing the change and verification performed.

## Security & Licensing

- Report vulnerabilities privately following [SECURITY.md](SECURITY.md).
- By contributing, you agree that your contributions will be licensed under the [MIT License](LICENSE).
