# Chriz Easy IWD 0.1.42

**Bundled collection:** `0.1.50` (supersedes `0.1.49`, hotpatch base `iwd-0.1.50`)  
**Recommended setup:** `160` default components across `39` install runs and `38` mods (`18` recruitable companions)  
**Installer build:** Windows x64 NSIS setup with in-app updater feed (`updates` channel)

## Highlights

- **BG Rebalance `v0.8.21` (Synchronized Pin):**
  - Keeps *Chriz Easy IWD* synchronized with the latest `chriz-bg-rebalance` release; component selections, order, and defaults (`303`, `304`, and `361`) stay unchanged.
- **Chriz BG Modpack `v0.2.0-alpha.38` (Synchronized Pin):**
  - Keeps *Chriz Easy IWD* synchronized with the latest `chriz-bg-modpack` release; component selections, order, and defaults stay unchanged (`696` and `710` remain optional and off in IWD).
- **Hotpatch base `iwd-0.1.50`:** Registered in `hotpatches/iwd/catalog.toml` so future hotpatches recognize `0.1.42` installations.
- **Carries everything from [`0.1.41`](release-notes-iwd-0.1.41.md)** (*Chriz IWD Party Dialog v0.2.0* and *Personal Round Clock `361`* single-column *Chriz QoL* tab).

## Verification

- Verified across upstream release checks (`BG Rebalance v0.8.21` `1,123` offline tests + 48 WeiDU 249 parse-checks + 36 Lua 6-runtime checks; `Chriz BG Modpack v0.2.0-alpha.38` CI `WeiDU 249` + deterministic archive build/install/uninstall tests) and `chriz-bg-collection` (`own_mod_pins.py check --release`, `cargo test --locked --workspace`, IWD flavor `chriz-bg-app` tests & Clippy, frontend IWD checks/build, Python suites, third-party notices), clean signed Windows packaging, updater signature/download verification, and Windows Defender custom scans.
- Existing installations and saves stay unchanged until you start a new installation.
