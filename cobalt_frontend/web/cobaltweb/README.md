# CobaltWeb — Ibrahim Haji Portfolio & CobaltDev Platform

Interactive **TypeScript (`.tsx`)** web application showcasing the systems engineering portfolio of **Ibrahim Haji** (`@ibrahim-3595`) and the **CobaltDev** product platform (`Cobalt-Labs/cobaltdev`) — an encrypted self-hosted cloud paired with a dual-model AI agent (**Cobalt Model** + **Kimi / Qwen**).

---

## Core Foundations

- **Dual-Experience Architecture**: Seamlessly switch between the **Portfolio** (`Ibrahim Haji`) and the **CobaltDev Platform** product view from the top navigation bar without page reloads.
- **Built-From-Source Focus**: Flagship sections highlight original Rust, systems, cryptography, and AI engineering work (`cobaltdev`, `deterministic-simulator-and-time-travel-debugger`, `Encrypt-Notepad`, `hnsw-vecdb`, `batched-infer-server`, `mini-async-runtime`, `bump-arena-allocator`, `burn-core`, `vault-note`, `zk-auth-demo`).
- **Separated Fork References**: Upstream forks (`whispem-lang`, `cobalt_journal`, `stackmate-core`, `rusty_ffmpeg`, `UniSystem-AudioShare`, `boltz-rust`) are cleanly isolated at the bottom of the portfolio.

---

## Technical Architecture

| Layer | Stack & Primitives |
|---|---|
| **Language & UI** | TypeScript (`strict: true`), React 19 (`.tsx`), Tailwind CSS v4 |
| **Build Tooling** | Vite 6 + `@vitejs/plugin-react` + `@tailwindcss/vite` |
| **Motion System** | Framer Motion (`useMotionValue`, `useMotionTemplate`, `layoutId`, `AnimatePresence`) |
| **Typography** | Space Grotesk (Display), IBM Plex Sans (Body), JetBrains Mono (Telemetry & Code) |

### Component Structure

```text
src/
├── App.tsx                         # Root layout, mode switcher (Portfolio ↔ CobaltDev), vignette grid
├── main.tsx                        # React 19 entry point
├── index.css                       # Tailwind v4 theme tokens & architectural grid utilities
├── data/
│   └── portfolioData.ts            # Single source of truth for projects, architecture layers, AI models, roadmap & forks
└── components/
    ├── MotionPrimitives.tsx        # PrecisionCard (zero-rerender spotlight), RevealBlock, MagneticButton, TelemetryPulse
    ├── Navbar.tsx                  # Fixed header with layoutId mode switcher & responsive drawer
    ├── HeroTelemetry.tsx           # Interactive system-inspector.rs tabbed terminal
    ├── ArchitectureExplorer.tsx    # Interactive 3-layer Systems / Encrypted Backend / Dual-Model AI blueprint
    ├── PortfolioView.tsx           # Hero, CobaltDev spotlight, filterable projects, capabilities, journey, contact & forks
    └── CobaltPlatformView.tsx      # Product site with interactive Dual-Model Agent (Cobalt AI / Kimi / Qwen) & trace simulator
```

---

## Key Data & Interactive Features

- **Interactive System Inspector** (`HeroTelemetry.tsx`): Tabbed Rust/systems spec viewer (`cobalt-cloud`, `time-travel`, `encrypt-note`).
- **3-Layer Architecture Blueprint** (`ArchitectureExplorer.tsx`): Interactive inspector covering **L1 Systems & Memory**, **L2 Encrypted Backend**, and **L3 Dual-Model AI Mesh**, complete with execution flows, invariants, and crate links.
- **Dual-Model AI Router Simulator** (`CobaltPlatformView.tsx`): Interactive pipeline (`Client Vault` → `Axum Gateway` → `HNSW Context` → `Model`) allowing visitors to switch between **Cobalt AI (v1-rust)**, **Kimi Adapter**, and **Qwen Adapter** and run a step-by-step simulated trace.

---

## Development & Build

```bash
# Install dependencies
npm install

# Type-check strictly
npx tsc --noEmit

# Start local dev server
npm run dev

# Build production bundle (dist/)
npm run build
```

> **Deployment Note**: Output directory is `dist/` (Vite production build) · Live at [cobaltdev.vercel.app](https://cobaltdev.vercel.app).
