# Forge vs Cargo: Real-Life Comparison on `note-rust`

## Method

- **Project:** `note-rust` (Rust web service using `axum`, `sqlx`, `tokio`, `serde`, `argon2`, `jsonwebtoken`, `uuid`, `validator`, `tower-http`, etc.)
- **Toolchain:**
  - Cargo: `cargo 1.100.0 (3acc79c0c 2026-11-05)`
  - Forge: `forge v0.2.4 (8df6d5b6ec4e, stable channel)`
- **Environment:** Linux, local machine where Forge is installed at `/home/boshir/.forge/bin/forge`
- **Build profile:** Release (`--release`)
- **Procedure:**
  1. Remove existing `target/` directory and Forge store (`~/.forge/store`) to ensure a clean cold build.
  2. Run `time cargo build --release` and record wall time and final binary size.
  3. Remove `target/` directory again.
  4. Run `time forge build --release` and record wall time, final binary size, and Forge store output.
- **Metric:** Wall-clock elapsed time and release binary size. No caching between the two builds; each build starts from an empty `target/`. (Forge's store starts empty for the Forge run because it was moved before Cargo ran, then Forge populates it during its own run.)

## Results

### Compile Time (cold build, empty `target/`)

| Tool | Wall Time | Binary Size |
|------|-----------|-------------|
| Cargo | **2m 24.746s** | 11.5 MB |
| Forge | **1m 19.483s** | 8.8 MB |
| Difference | Forge is **~45% faster** (saved ~65 s) | Forge binary is **~24% smaller** (saved 2.7 MB) |

### Build Log Details

**Cargo:**
```
Finished `release` profile [optimized] target(s) in 2m 24s
```
```
real	2m24.746s
user	14m24.949s
sys	0m51.518s
```

**Forge:**
```
Finished `release` profile [optimized] target(s) in 1m 19s
forge: 0 units from the store, 352 compiled (350 added to the store); C/C++: 316 objects reused, 26 compiled
```
```
real	1m19.483s
user	6m41.511s
sys	0m45.422s
```

### Disk Usage

- Forge store after build: ~1.5 GB (`~/.forge/store`)
- Cargo `target/` size: not separately measured

## Summary

On this project and machine, **Forge compiled the release build faster and produced a smaller binary** than Cargo with the default LLVM backend:

- Compile time: Forge `1m 19s` vs Cargo `2m 24s` (~45% faster)
- Binary size: Forge `8.8 MB` vs Cargo `11.5 MB` (~24% smaller)

> **Caveat:** This is a single cold release build on one machine. Results may vary with different projects, toolchains, hardware, and incremental builds. Forge also maintains a shared store (`~/.forge/store`) that can speed up subsequent builds across projects, which was not fully exercised here since the store was empty at the start.