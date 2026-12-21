# COCOMO II.2000 & COCOMO 81 Engineering Report — Chemquest Chemistry (`cyberia-org/chemquest-durgapur`)

- **Repository**: `https://github.com/cyberia-org/chemquest-durgapur`
- **Live Site**: `https://cyberia-org.github.io/chemquest-durgapur/`
- **Stack**: Pure Rust + WebAssembly (`wasm-bindgen`), Responsive HTML5/CSS3, Self-Hosted Multi-Resolution `1:1` Classroom Photography
- **Cost Rate**: `$11,250 / Person-Month` (`85 INR = 1 USD`, `152 Hours / PM`)

## Executive Summary

| Executive Metric | Code & Configs Only (`848 SLOC`) | All Tracked Text (`880 SLOC`) |
| :--- | ---: | ---: |
| **Codebase Size** | **848 SLOC** (10 files) | **880 SLOC** (13 files) |
| **COCOMO II.2000 — Nominal** | `2.45 PM` · `4.88 mo` · **$27,590** (`23,45,177 INR`) | `2.55 PM` · `4.94 mo` · **$28,737** (`24,42,679 INR`) |
| **COCOMO II.2000 — Classical Calibrated** | `1.16 PM` · `3.85 mo` · **$13,031** (`11,07,627 INR`) | `1.21 PM` · `3.90 mo` · **$13,573** (`11,53,677 INR`) |
| **COCOMO II.2000 — AI-Tools Calibrated** | `0.52 PM` · `2.98 mo` · **$5,860** (`4,98,116 INR`) | `0.54 PM` · `3.02 mo` · **$6,104** (`5,18,825 INR`) |

## 1. Source Lines of Code (SLOC) Breakdown

| Component / Language | Files | SLOC |
| :--- | ---: | ---: |
| Web Frontend (`web/index.html`, `web/styles.css`, `web/app.js`) | 3 | **539** |
| Rust (`crates/chemquest-core`, `crates/chemquest-wasm`) | 2 | **231** |
| Manifests & CI/CD (`Cargo.toml`, `crates/*/Cargo.toml`, `.github/workflows/*`) | 5 | **78** |
| Markdown & Metadata (`README.md`, `.gitignore`, `LICENSE`) | 3 | **32** |
| **Code, Configs & Build Subtotal** | **10** | **848** |
| **All Tracked Text Total** | **13** | **880** |

## 2. COCOMO II.2000 & COCOMO 81 Estimates — Code & Configs (`K = 0.848 KSLOC`)

| Model | KSLOC | Effort (PM) | Hours (`@152h`) | Schedule (mo) | Team | Cost (USD) | Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 0.848 | 2.02 | 306.8 | 3.26 | 0.62 | **$22,708** | **19,30,182** |
| Basic COCOMO 81 — Semi-Detached | 0.848 | 2.49 | 379.1 | 3.44 | 0.72 | **$28,059** | **23,85,042** |
| COCOMO II.2000 — Nominal | 0.848 | 2.45 | 372.8 | 4.88 | 0.50 | **$27,590** | **23,45,177** |
| COCOMO II.2000 — Classical Calibrated | 0.848 | 1.16 | 176.1 | 3.85 | 0.30 | **$13,031** | **11,07,627** |
| **COCOMO II.2000 — AI-Tools Calibrated** | **0.848** | **0.52** | **79.2** | **2.98** | **0.17** | **$5,860** | **4,98,116** |

## 3. COCOMO II.2000 & COCOMO 81 Estimates — All Tracked Text (`K = 0.880 KSLOC`)

| Model | KSLOC | Effort (PM) | Hours (`@152h`) | Schedule (mo) | Team | Cost (USD) | Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 0.880 | 2.10 | 319.0 | 3.31 | 0.63 | **$23,609** | **20,06,733** |
| Basic COCOMO 81 — Semi-Detached | 0.880 | 2.60 | 395.2 | 3.49 | 0.74 | **$29,248** | **24,86,070** |
| COCOMO II.2000 — Nominal | 0.880 | 2.55 | 388.3 | 4.94 | 0.52 | **$28,737** | **24,42,679** |
| COCOMO II.2000 — Classical Calibrated | 0.880 | 1.21 | 183.4 | 3.90 | 0.31 | **$13,573** | **11,53,677** |
| **COCOMO II.2000 — AI-Tools Calibrated** | **0.880** | **0.54** | **82.5** | **3.02** | **0.18** | **$6,104** | **5,18,825** |
