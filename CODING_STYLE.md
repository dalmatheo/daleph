# Coding Style

Guidelines for Rust code under `crates/` and `bins/`.

## Structure and Limits

- Keep non-test functions strictly under 30 lines (including signature). Split multi-step logic, complex views, or large `match` arms into small helpers.
- Nest at most 2 loops (`for`, `while`, `loop`) per function.
- Keep `.rs` files at or below 250 lines by splitting cohesive submodules (`mod.rs`, `types.rs`, `parse.rs`, `view.rs`, `tests.rs`).
- Keep headless crates (`crates/*`) free of GUI dependencies (`iced`, Wayland crates). UI crates (`bins/*`) handle presentation and input only.

## Safety and Runtime

- Do not use `.unwrap()` or `.expect()` outside tests. Propagate errors with `?`, `let ... else`, or fallback helpers (release builds use `panic = "abort"`).
- Break cleanly out of `tokio::select!` loops when channels close, and avoid strong `Arc` cycles on long-lived D-Bus state (prefer `Weak`).
- Prefer event-driven streams and frame ticks only while animating; avoid formatting or allocating repeatedly inside hot `view()` paths.

## Formatting and Checks

- Format with `cargo fmt` (100-column limit, 4-space indent, 2021 edition per `.rustfmt.toml`).
- Verify before committing:

```sh
cargo fmt --all -- --check
cargo clippy --no-deps --workspace --all-targets -- -D warnings
cargo test --workspace --locked
```
