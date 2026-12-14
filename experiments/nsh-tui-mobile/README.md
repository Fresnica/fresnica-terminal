# Fresnica NSH experimental shell

Pure Rust [Native Shell v0.9.0](https://github.com/longbridge/nsh/tree/v0.9.0) feasibility experiment for Fresnica's TUI and Mobile. The default Home shows clearly labeled synthetic data. The explicit **Watch testnet account** page reads public Testnet balances via the existing Fresnica Application Capability.

No production wallet store, signing, key import, transaction preparation or broadcast. Public lookup creates a temporary watch-only record under this app's own data directory and removes it on completion. No query is made by opening the app.

## Design authority

- Pinned Fresnica UI platform tokens 1.1.1: [73473dfc](https://github.com/Pixman022/fresnica-ui/tree/73473dfc2a53dff063b315fb66341c764d918b8f).
- `design/platform-token-source.json` is the frozen source; `scripts/sync_tokens.py --check` verifies the generated Rust palette.
- TUI and Mobile reuse the same Rust component and semantic color roles.

## Run

Install NSH CLI 0.9.0 and Rust 1.100.1 with rustfmt.

```sh
python3 scripts/sync_tokens.py --check
cargo test --manifest-path watch/Cargo.toml --lib
cargo check --lib
nsh test App.test.tsx --target tui
nsh test App.tui-layout.test.tsx --target tui
nsh test App.watch.test.tsx --target tui
nsh test App.mobile.test.tsx
nsh run --target tui
```

Android ARM64 build: `nsh package . --target android --abi arm64-v8a` with the Android SDK/NDK. The GitHub Actions experimental workflow builds and retains a debug-signed APK artifact, not a product release.

## Boundaries and evidence

- [First work packages](docs/WORKPACKS.md) and [TUI proof](docs/EVIDENCE.md) describe the initial fixture-only experiment.
- [WP06/07](docs/WP06-WP07.md) records real read-only integration, dependency compatibility and Android gate.
- Fresnica client is pinned to the isolated compatibility revision `06846412`; production `FRESNICA_REV` and RN Mobile remain unchanged.
- Headless tests and TUI screenshots cannot substitute for native Android/iOS visual acceptance.

Design tokens and CSS originate from Pixman022/fresnica-ui, MIT; see `design/LICENSE`.
