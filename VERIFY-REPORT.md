# HOPSMITH — Build & Test Verification Report

Verified: 2026-12-16 (America/Denver), on the extracted tree at `~/workspace/hopsmith-inspect/`
Method: installed-toolchain `cargo build`, then `cargo test` (full run + per-target runs). No code was modified; only `target/` and `Cargo.lock` build artifacts were created.

## Toolchain

- cargo/rustc were already present via rustup in `~/.cargo/bin` — no install was needed.
- `cargo 1.100.0 (3acc79c0c 2026-11-05)`, `rustc 1.100.0 (0ef1bc386 2026-11-09)`.
- crates.io IS reachable through the egress proxy: all declared dependencies (tokio, tracing, tracing-subscriber, rusqlite, rand and their transitive deps) downloaded and compiled without network errors.

## Build verdict: FAIL

`cargo build` exits 101. The root package does not compile. 5 errors, all in `src/main.rs`:

| # | Code | Error | Location |
|---|------|-------|----------|
| 1 | E0432 | unresolved import `tracing_subscriber::EnvFilter` — "no `EnvFilter` in the root … found an item that was configured out" (the `env-filter` feature of tracing-subscriber is not enabled in Cargo.toml) | src/main.rs:4 |
| 2 | E0599 | no method named `with_env_filter` found for struct `SubscriberBuilder<…>` (cascade of #1) | src/main.rs:10 |
| 3 | E0616 | field `timestamp` of struct `monitoring::Event` is private | src/main.rs:25 |
| 4 | E0616 | field `level` of struct `monitoring::Event` is private | src/main.rs:25 |
| 5 | E0616 | field `message` of struct `monitoring::Event` is private | src/main.rs:25 |

Warnings (non-blocking): unused dependency `rand` (declared in Cargo.toml, used nowhere in the compiled code), unused import `warn` in src/monitoring.rs, one unused-mut in src/monitoring.rs.

Verbatim first error:

```
error[E0432]: unresolved import `tracing_subscriber::EnvFilter`
 --> src/main.rs:4:31
  |
4 | use tracing_subscriber::{fmt, EnvFilter};
  |                               ^^^^^^^^^ no `EnvFilter` in the root
```

## What the root package actually compiles vs. what is orphaned

The root package is a single binary crate: `src/main.rs` declares exactly one module, `mod monitoring;`.

**Compiled (2 files):**
- `src/main.rs`
- `src/monitoring.rs` (an SQLite-backed event logger — the only subsystem wired into the binary)

**Orphaned — never compiled, never referenced by the root package:**
- `src/integrations.rs` — sits in `src/` but is not declared in main.rs, so rustc never sees it.
- `security/` (mod.rs + encrypted_store.rs + hop_planner.rs)
- `psbt/` (mod.rs)
- `vault/` (mod.rs)
- `regtest/` (mod.rs)
- `threatmodel/` (mod.rs)
- `ai_integration/` (mod.rs + interfaces/ + models/ + providers/)
- `backend/` (mod.rs)
- `algorithms/` (src/lib.rs, src/adversary_simulator.rs, tests/) — has its own `src/lib.rs` but **no Cargo.toml**, and the root Cargo.toml has **no `[workspace]` section**, so it is not a workspace member and is never built.
- `data_processing/` (src/lib.rs, src/main.rs, src/data_import.rs) — same: no Cargo.toml, not a workspace member, never built.
- `frontend/` — JavaScript (package.json, React app); outside Cargo entirely.

There is no `src/lib.rs`: the package exposes no library target, which is also why the integration tests (below) cannot import the modules they name.

## Test verdict: ZERO tests ran

`cargo test` exits 101. **No test binary ever executed — 0 passed, 0 failed, 0 run.** Every test target fails at compile time. Cargo DID pick up all seven top-level `tests/*.rs` files as integration-test targets; each one was attempted and each one failed:

| Target | Compile errors | Missing pieces (verbatim first lines) |
|--------|---------------|----------------------------------------|
| bin unit tests (`src/main.rs` + `src/monitoring.rs` `#[cfg(test)]`) | 6 | the 5 build errors above, plus E0432 unresolved import `tempfile` at src/monitoring.rs:84 (`use tempfile::NamedTempFile;` — tempfile is not in Cargo.toml) |
| `tests/unit_tests.rs` | 2 | E0432 unresolved import `crate::heuristics`; E0432 unresolved import `bitcoin` |
| `tests/planner_tests.rs` | 2 | E0432 unresolved import `crate::planner`; E0432 unresolved import `bitcoin` |
| `tests/golden_plan_tests.rs` | 3 | E0432 `crate::planner`; E0432 `bitcoin`; E0433 cannot find module or crate `bincode` |
| `tests/regression_corpus.rs` | 3 | E0432 `crate::heuristics`; E0432 `bitcoin`; E0433 `bincode` |
| `tests/xpub_breaker_tests.rs` | 2 | E0432 unresolved import `bitcoin` (`bitcoin::util::bip32::{…}`); E0432 unresolved import `crate::xpub_breaker` |
| `tests/regtest_harness.rs` | 9 | E0432/E0433 `bitcoin`, `bitcoin_test_utils`, `bitcoincore_rpc`, `tempfile` |
| `tests/signet_harness.rs` | ≥4 | E0432/E0433 `bitcoin`, `bitcoin_test_utils`, `bitcoincore_rpc` |

**Crates the tests require that are NOT declared in Cargo.toml:** `bitcoin`, `bitcoin_test_utils`, `bitcoincore_rpc`, `bincode`, `tempfile`.

**Internal modules the tests import that do not exist in any compiled crate:** `crate::planner`, `crate::heuristics`, `crate::xpub_breaker`. (Files with those names exist only as uncompiled fragments — e.g. `tests/heuristics/*.rs` and `tests/xpub_breaker/mod.rs` are submodules inside the tests directory, not a library the tests can import; `security/hop_planner.rs` is a different, orphaned module and is not named `planner`.)

`tests/heuristics/*.rs` and `tests/xpub_breaker/mod.rs` are not standalone Cargo targets (only top-level `tests/*.rs` files are); they were never compiled independently either.

## Bottom line

- The shipped tree does not build: the one binary it defines fails with 5 errors in `src/main.rs`.
- Only 2 of the tree's Rust files (`src/main.rs`, `src/monitoring.rs` — a small event-logging demo) are wired into the package at all. Every subsystem the README describes — hop planner, heuristics, PSBT, vault, encrypted store, adversary simulator, regtest/signet harnesses — is present as files but orphaned: no manifests, no workspace, no module declarations connecting them.
- The test suite is real on paper (7 integration targets plus unit tests) but none of it compiles, because it imports a Bitcoin crate stack and internal modules that were never delivered as part of the package. Test count executed: **0**.
