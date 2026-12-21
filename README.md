# ⚗️ Chemquest — Chemistry Classes by Supratim Sir (Pure Rust + WebAssembly)

All-screen responsive (`320px`–`2560px`) landing page for **Chemistry Classes by Supratim Sir for Boards JEE Main and Advanced NEET UG (Chemquest)** (`Education center`), built with pure Rust + WebAssembly (`wasm-bindgen`).

- **Live Site**: https://cyberia-org.github.io/chemquest-durgapur/
- **Verified Location**: `IQ City, Medical college and Hospital, MC2 2B, Durgapur, West Bengal 713205` (`H89P+2P`)
- **Phone**: `094340 08713`
- **Google Maps**: https://maps.app.goo.gl/8ZhAqS4ZXF65EsmUA
- **COCOMO II.2000 Report**: [docs/COCOMO-2000-REPORT.md](docs/COCOMO-2000-REPORT.md) | [Web Report](https://cyberia-org.github.io/chemquest-durgapur/cocomo.html)

## Workspace

- `crates/chemquest-core` — Pure Rust listing metadata, chemistry syllabus track filtering, study-plan checklist logic, and viewport tier detection (`xs`, `mobile`, `tablet`, `desktop`, `ultrawide`).
- `crates/chemquest-wasm` — `wasm-bindgen` exports consumed by `web/app.js`.
- `web/` — Responsive coaching-center UI with self-hosted multi-resolution `1:1` classroom JPEGs (`480w`, `960w`, `1200w`).
