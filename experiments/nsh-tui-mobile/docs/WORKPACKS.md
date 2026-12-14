# Fresnica NSH: TUI to Mobile feasibility — work packages

Status: **isolated experiment**. No wallet access, live network, signature, or broadcast.
Deployment: none. RN Mobile and Core are untouched.

## Frozen inputs

- Product architecture: `luneShaoGM/fresnica` `042bcc41f8f93ec54cf4b5d2d1e5a89f95b86d80` (current Mobile main at experiment start).
- Wallet semantics: `Fresnica/fresnica` `5c5d52e53212fa269cf9de55895b517fb7aa605e`.
- UI design: `Pixman022/fresnica-ui` `73473dfc2a53dff063b315fb66341c764d918b8f`, `design-system/platform-token-source.json` version 1.1.1.
- NSH: `longbridge/nsh` tag v0.9.0, commit `24aaed6cad66d4456cbaae5145694dd9c1aafae0`.
- The native Web 1.1.1 palette supersedes older Mobile UI default colors. Light primary is `#0F7954`; dark primary is `#00CA8A`. Light on-primary is white; dark on-primary is `#101312`. Financial feedback colors are **independent** of the brand palette.
- Relevant design contracts: `docs/design-system/README.md`, `brand-palette-2026-11-26.md`, `ios-component-specs.md`, `mobile-native-baseline.md`.
- Current product information architecture: Home / Activity / Actions / dApps / Settings.

## Work packages & acceptance

Results: WP01, WP02, WP03, WP05 passed. WP04 Android/iOS headless smoke test passed, native phone build remains untested. See [EVIDENCE.md](EVIDENCE.md).

| ID | Ownership / change | Acceptance |
| --- | --- | --- |
| WP01 | Design token capture: pinned Web token snapshot, generated Rust semantic palette, roundtrip guard | `python3 scripts/sync_tokens.py --check`, contrast and semantic role unit tests |
| WP02 | Additive NSH pure-Rust proof of concept with a read-only Home | Explicit demo fixtures only; balance privacy toggle, theme switching, disabled money actions, five navigation tabs |
| WP03 | TUI running and interaction tests | Rust unit tests + `nsh test --target tui` if available; capture exact result |
| WP04 | Mobile feasibility checks using the **same** Rust component | Headless Android/iOS platform tests at 320/375/414/768; distinguish platform emulation from physical-device verification |
| WP05 | Handoff & boundary evidence | Source pin, command/exit status, known limitations and path to live SDK integration |

### Hard boundaries

- The UI cannot silently make signing actions available. Send/Swap/Receive are disabled until real capabilities, review, authorisation and sign pipeline are verified.
- This fixture is not a live wallet. Values are synthetic and labelled. No secrets on the SAINT execution host.
- The `fresnica-client` Application Capability implementation is the intended boundary when adding real read-only balances. Use Core through SDK/client contracts, never direct Core ownership in UI.
- The React Native product remains the baseline for real interaction and visual review. NSH headless success is not Android APK, iOS simulator, physical-device or accessibility acceptance.
- The design docs describe screen-reader, 44×44 pt controls, dynamic type and safe area. TUI character cells do not prove those native behaviours.
- No unreviewed on-device signing or permission changes; do not publish a wallet build.

### Build & test

Use Rust 1.100.1 and NSH 0.9.0. In the isolated SAINT experiment, the pinned NSH source is checked out at `../nsh`, and the local Rust toolchain is at `../tools`.
```sh
python3 scripts/sync_tokens.py --check
cargo test --manifest-path Cargo.toml --lib
nsh test App.test.tsx --target tui
nsh test App.mobile.test.tsx
```

### Next decision after this experiment

If WP01–04 pass: create a separately reviewed, read-only capability adapter (wallet list and balance), then build a real Android APK and compare against the RN screen on a device. Keep the product and its security contracts unchanged during the evaluation.
