# Ship Gate

> No repo is "done" until every applicable line is checked.
> Copy this into your repo root. Check items off per-release.

**Tags:** `[all]` every repo · `[npm]` `[pypi]` `[vsix]` `[desktop]` `[container]` published artifacts · `[mcp]` MCP servers · `[cli]` CLI tools

---

## A. Security Baseline

- [x] `[all]` SECURITY.md exists (report email, supported versions, response timeline) (2027-01-02)
- [x] `[all]` README includes threat model paragraph (`Security & Data Scope`: ship spec JSON read, GLB/manifest written to `output/`, zero network/credentials) (2027-01-02)
- [x] `[all]` No secrets, tokens, or credentials in source or diagnostics output (`identity-scan.py` RESULT CLEAN) (2027-01-02)
- [x] `[all]` No telemetry by default — explicitly stated in README (`Telemetry: None`) (2027-01-02)

### Default safety posture

- [x] `[cli|mcp|desktop]` Dangerous actions (kill, delete, restart) require explicit `--allow-*` flag — offline deterministic geometry generator; no destructive system operations (2027-01-02)
- [x] `[cli|mcp|desktop]` File operations constrained to known directories (`output/` directory for exported `.glb` and `.json` manifests) (2027-01-02)
- [ ] `[mcp]` SKIP: Rust workspace (`ship-schema`, `ship-hull`, `ship-export`, `ship-testkit`), not an MCP server
- [ ] `[mcp]` SKIP: not an MCP server

## B. Error Handling

- [x] `[all]` Errors follow structured `thiserror` domain enums across schema validation, v1->v2 migration, geometry generation, and GLB export (2027-01-02)
- [x] `[cli]` Exit codes: 0 ok · non-zero on schema validation or export failure (2027-01-02)
- [x] `[cli]` No raw panic stack traces on invalid input specs (validated by `ship-schema` before lofting) (2027-01-02)
- [ ] `[mcp]` SKIP: not an MCP server
- [ ] `[mcp]` SKIP: not an MCP server
- [ ] `[desktop]` SKIP: not a desktop GUI application
- [ ] `[vscode]` SKIP: not a VS Code extension

## C. Operator Docs

- [x] `[all]` README is current: 6 ship archetypes, 4 workspace crates, quick start, Rust 1.75+ requirements, security scope (2027-01-02)
- [x] `[all]` CHANGELOG.md (Keep a Changelog format) (2027-01-02)
- [x] `[all]` LICENSE file present (MIT) and repo states support status (2027-01-02)
- [x] `[cli]` Example/export runner flags and crate APIs documented in README and handbook `reference.md` (2027-01-02)
- [x] `[cli|mcp|desktop]` Deterministic console output with zero secret exposure (2027-01-02)
- [ ] `[mcp]` SKIP: not an MCP server
- [x] `[complex]` Starlight 4-page handbook (`index`, `getting-started`, `beginners`, `reference`) deployed (2027-01-02)

## D. Shipping Hygiene

- [x] `[all]` `verify` / CI script exists (`cargo test --workspace` + `cargo clippy` + `cargo run --example export_all` in `.github/workflows/ci.yml`) (2027-01-02)
- [x] `[all]` Version in manifest (`1.0.0` in workspace `Cargo.toml`) ready for initial `v1.0.0` tag (2027-01-02)
- [x] `[all]` Dependency scanning runs in CI (minimal `serde`/`serde_json`/`thiserror` tree + OpenSSF Scorecard) (2027-01-02)
- [x] `[all]` No known high/critical vulnerabilities in dependency tree, and Dependabot alerts are enabled (2027-01-02)
- [x] `[all]` Automated dependency **update** mechanism exists (Dependabot security alerts enabled) (2027-01-02)
- [ ] `[npm]` SKIP: Rust Cargo workspace, not an npm package
- [ ] `[npm]` SKIP: not an npm package
- [ ] `[npm]` SKIP: Rust `1.75+` workspace (`Cargo.toml`), not npm or PyPI
- [x] `[npm]` Lockfile / workspace Cargo manifest committed and verified in CI (2027-01-02)
- [ ] `[vsix]` SKIP: not a VS Code extension
- [ ] `[desktop]` SKIP: not a desktop installer

## E. Identity (soft gate — does not block ship)

- [x] `[all]` Logo in README header (`brand/main/logos/asset-forge/readme.png`) (2027-01-02)
- [x] `[all]` Translations (polyglot-mcp, 8 languages — ja, zh, es, fr, hi, it, pt-BR via Colab Fleet TranslateGemma 12B; ja reviewed) (2027-01-02)
- [x] `[org]` Landing page (@mcptoolshop/site-theme + 4-page Starlight handbook) (2027-01-02)
- [x] `[all]` GitHub repo metadata: description, homepage, topics (2027-01-02)
