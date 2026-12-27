# Bump the stable Rust toolchain

## Why

Use the latest stable Rust release and verify that the generator's direct and transitive Cargo dependencies are current.

## What Changes

- Pin the workspace toolchain to Rust 1.100.1, the stable patch release as of 2026-12-01.
- Keep the declared Rust 1.100.0 minimum and resolved Cargo dependency graph unchanged if the baseline still passes and the registry has no newer stable releases.

## Impact

- Affected specs: rust-toolchain
- Affected files: `rust-toolchain.toml` and current Rust-version documentation. Runtime, public ABI and generated sources are out of scope.
