# Fresnica NSH experimental shell

A **read-only UI experiment** for the Fresnica wallet, built once in Rust with
[Native Shell v0.9.0](https://github.com/longbridge/nsh/tree/v0.9.0).
It runs the same Rust component on NSH TUI and supports mobile-target host builds.

This project is deliberately **not** a second wallet: all displayed balances are
synthetic fixtures, and Send/Receive/Swap are disabled. There is no network access,
key storage, transaction preparation, signature or broadcast implementation.

## Brand design authority

- Pinned design: [Pixman022/fresnica-ui](https://github.com/Pixman022/fresnica-ui/tree/73473dfc2a53dff063b315fb66341c764d918b8f), platform token source **1.1.1**.
- `design/platform-token-source.json` is a byte-for-byte snapshot (SHA-256 `cf9264fde121b5dab58b8f2ab82b2e470563cedacb31adb9527a8b3c332b5ec2`).
- `scripts/sync_tokens.py` generates `src/palette.rs`. Run with `--check` to detect drift.
- `design/tokens.css` is a reference export of the same approved design system. The Rust UI does not load CSS.
- Token meanings are the same across TUI and mobile; exact appearance remains platform-renderer-specific.
- 44 pt target floor, accessible text roles, safe area, light/dark states and responsive layout are included in this proof of concept.

## Run

Install the NSH CLI version 0.9.0 and Rust 1.100.1 or newer.

```sh
python3 scripts/sync_tokens.py --check
cargo check --lib
cargo test --lib
nsh test App.test.tsx --target tui
nsh test App.tui-layout.test.tsx --target tui
nsh test App.mobile.test.tsx
nsh run --target tui
```

For Android, install Android SDK/NDK, emulator or connect a phone; then
`nsh run --target android`. For iOS use a macOS host with Xcode and
`nsh run --target ios`. The headless `platform: "android"` and
`platform: "ios"` tests do **not** replace emulator/physical-device proof.

## Architecture

```text
NSH Rust UI (src/lib.rs)
  └─ palette.rs (generated from pinned Fresnica design tokens)
  └─ demo fixtures (synthetic only)

Next read-only slice:
NSH UI → Fresnica Application Capability/client → SDK (no direct Core access)
```

Product workflows remain in `luneShaoGM/fresnica`. Cryptographic and
security semantics remain in `Fresnica/fresnica`. See `docs/WORKPACKS.md`.

## Source provenance

Brand tokens and CSS are from `Pixman022/fresnica-ui`, MIT license;
license preserved in `design/LICENSE`.
No source was copied from the Stellar/Xaman donor app.
