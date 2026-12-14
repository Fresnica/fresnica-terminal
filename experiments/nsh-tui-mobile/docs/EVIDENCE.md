# NSH TUI/Mobile feasibility — acceptance evidence (2026-12-14)

## Pinned inputs

- Mobile: `luneShaoGM/fresnica@042bcc41f8f93ec54cf4b5d2d1e5a89f95b86d80`
- Core: `Fresnica/fresnica@5c5d52e53212fa269cf9de55895b517fb7aa605e`
- UI design: `Pixman022/fresnica-ui@73473dfc2a53dff063b315fb66341c764d918b8f`, token source 1.1.1.
- Pinned token snapshot SHA-256: `cf9264fde121b5dab58b8f2ab82b2e470563cedacb31adb9527a8b3c332b5ec2`.
- NSH: `longbridge/nsh@24aaed6cad66d4456cbaae5145694dd9c1aafae0` (v0.9.0).
- Rust 1.100.1, installed in a scoped directory on SAINT.

## Validation

| Gate | Result |
| --- | --- |
| Design snapshot check | PASS: `python3 scripts/sync_tokens.py --check` |
| Rust formatting and type check | PASS: `cargo fmt -- --check`, `cargo check --lib` |
| Palette/WCAG contrast tests | PASS: `cargo test --lib`, 2/2 |
| TUI interactions | PASS: `nsh test App.test.tsx --target tui`, 2/2 |
| Native TUI layout | PASS: `nsh test App.tui-layout.test.tsx --target tui`, 1/1 across 320, 375, 414, 768 pt |
| Android/iOS headless platform smoke | PASS: `nsh test App.mobile.test.tsx`, 1/1 across four widths |
| Real Android/iOS app build | NOT TESTED: Android SDK/NDK/device and macOS/Xcode unavailable on SAINT |

Real TUI Cell JSON screenshots initially revealed truncated navigation labels at 320/375 pt. See the [terminal preview](TUI-PREVIEW.md). The corrected Rust UI selects compact visible labels under 400 pt, retaining full accessibility labels. Verified final bottom rows:

```text
320: Home     Log      Act     dApps   Menu
375: Home      Log       Act       dApps     Menu
414: Home       Activity   Actions    dApps      Settings
768: Home                Activity            Actions             dApps              Settings
```

Cell JSON evidence is on SAINT under `/opt/fresnica/work/nsh-poc-20261214/tui-home-*.cells.json`.
The headless mobile test simulates Android/iOS platform semantics. It is **not** a native phone screenshot, installable APK, or visual-quality acceptance.

## Boundary

All wallet data are **synthetic fixtures**. Send, Receive and Swap are disabled. No live account, secret, network request, transaction, signer, or broadcast is used. RN Mobile, Core, SDK and SAINT production trees were not modified. Next test should connect read-only Fresnica Application Capabilities, compile Android, and compare real native visuals. Do not merge or publish a wallet based only on this proof of concept.

SAINT tests compiled with pinned NSH v0.9.0 **source-path dependencies**. The committed portable `Cargo.toml` pins crates.io `=0.9.0`; its independent clean-runner build is not yet verified.
