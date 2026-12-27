# Design

Select the exact published stable patch rather than the floating `stable` channel so builds remain reproducible. Compare `Cargo.lock` with crates.io's latest non-yanked stable entries, not just Cargo's semver-compatible candidates. Leave resolved packages and manifest version requirements intact when they are already current.

Compile and test with the old pin, the updated pin on a copy, and the rollback pin. Keep the Cargo cache, build output and the official i686 standard libraries used by verification under `target/verification/stable-deps`. Test i686 as a cross-target from x64. Keep the minimum supported Rust distinct from the compiler pinned for development.
