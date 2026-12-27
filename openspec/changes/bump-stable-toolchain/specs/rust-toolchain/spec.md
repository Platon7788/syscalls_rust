## ADDED Requirements

### Requirement: Reproducible stable Rust toolchain
The workspace SHALL pin an exact stable Rust toolchain release and declare its minimum supported Rust version separately.

#### Scenario: Stable patch update
- **WHEN** a stable Rust patch is applied and the previous compiler still passes the baseline
- **THEN** the workspace pin SHALL select the new patch without raising the declared minimum

#### Scenario: Cargo dependencies are already current
- **WHEN** the direct and transitive crates in `Cargo.lock` are already at their latest non-yanked stable versions
- **THEN** the dependency declarations and locked versions SHALL remain unchanged
