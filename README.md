<div align="center">
  <img src="apps/desktop/assets/ravel-animated.gif" width="192" alt="Ravel Mascot" />

  <h1>Ravel</h1>

  <p><strong>Graph-powered code intelligence — native Rust desktop &amp; terminal AI coding agent.</strong></p>

  <p>
    <a href="https://ravel.vercel.app"><img alt="Website" src="https://img.shields.io/badge/website-ravel.vercel.app-3b5972?style=flat-square" /></a>
    <img alt="Version" src="https://img.shields.io/badge/version-1.0.0-4f46e5?style=flat-square" />
    <img alt="Rust Desktop" src="https://img.shields.io/badge/desktop-Pure%20Rust%20%7C%205.78%20MB-ea580c?style=flat-square&logo=rust&logoColor=white" />
    <img alt="CLI" src="https://img.shields.io/badge/CLI-Bun%20%2B%20TypeScript-0f172a?style=flat-square&logo=bun&logoColor=white" />
    <a href="LICENSE"><img alt="License" src="https://img.shields.io/badge/license-BUSL--1.1-64748b?style=flat-square" /></a>
  </p>

  <p>
    <a href="#features">Features</a> ·
    <a href="#architecture">Architecture</a> ·
    <a href="#quick-start">Quick Start</a> ·
    <a href="#keyboard-shortcuts">Shortcuts</a> ·
    <a href="#repository-structure">Structure</a> ·
    <a href="#documentation">Docs</a> ·
    <a href="https://buymeacoffee.com/codewithevilxd">Sponsor</a>
  </p>
</div>

---

## Why Ravel?

Most AI coding tools treat your codebase like flat text files. **Ravel** indexes your repository into a live dependency graph, symbol map, and trigram index — then puts that intelligence inside both a **5.78 MB pure-Rust desktop app** and a fast **terminal CLI/TUI**.

| Surface | Stack | Key Numbers |
| :--- | :--- | :--- |
| **Ravel Desktop** | Pure Rust (`eframe`/`egui` 0.31) | **5.78 MB** release exe · Zero WebView · **~102 MB** private RAM |
| **Ravel CLI &amp; TUI** | Bun + TypeScript + OpenTUI | **21** AI providers · Headless JSON event stream · AST/LSP tooling |
| **Ravel Hearth** | Built into CLI | Remote control bridge &amp; background service |
| **Docs Site** | Mintlify (`docs/site/`) | **49** MDX pages with guides, recipes &amp; references |

---

## Architecture

```mermaid
flowchart LR
    U["Developer"] --> D["Ravel Desktop\n(Pure Rust · eframe/egui)"]
    U --> T["Ravel TUI / CLI\n(Bun · OpenTUI)"]
    D -- "--headless --events" --> E["Ravel Engine\n(apps/cli)"]
    T --> E
    E --> M["Ravel Map\n(SQLite · Trigrams · Dep Graph · Symbols)"]
    E --> P["21+ AI Providers\n(OS Keychain / DPAPI)"]
    E --> H["Hearth Remote Bridge"]
```

---

## Features

### Ravel Desktop (Pure Rust)
- **Multi-Tab Streaming Chat** — Live streamed tokens, collapsible reasoning, tool call traces, edited-file chips, and one-click `Copy`.
- **Profiles &amp; Model Presets** — `Default` (balanced), `Fast` (Auto), and `Deep` (Architect) profiles persisted in `desktop.json`.
- **Interactive Dependency Graph** — Curved Bezier import visualization with force relaxation, pan/zoom, live `Filter nodes…` search, and language legend (`TS`, `RS`, `JS`, `PY`).
- **Inline Code Editor** — File explorer with filter, syntax-highlighted preview, `Edit` / `Preview` toggle, dirty `●` indicator, and real disk save (`Ctrl+S`).
- **Source Control &amp; Diff** — Git status, stage/unstage, commit, and side-by-side Split or Unified diff views.
- **Integrated Terminal &amp; Palette** — Run shell commands in a bottom drawer and jump anywhere via `Ctrl+K`.
- **Export, Addons &amp; Keys** — Export chats to `.md`, view installed addons, and save provider API keys securely via OS keychain / Windows DPAPI.
- **4 Built-in Themes** — `Mist` (default light editorial), `Obsidian`, `Espresso`, and `Glacier`.

### Ravel CLI, TUI &amp; Headless
- **Symbol-Aware Exploration** — `ravel_query` composable pipelines (`search → filter → deps → outline → read`).
- **21 Built-in Providers** — Anthropic, OpenAI, Google, DeepSeek, Groq, Mistral, xAI, Bedrock, Fireworks, OpenRouter, LLM Gateway, local models, and custom endpoints.
- **Zero-LLM Compaction, Cost Tracking &amp; Checkpoints** — Fast context management with per-turn token and cost visibility.
- **Addons &amp; Hearth** — Opt-in addons (`ravel addon list`) and remote control bridge (`ravel hearth --help`).

---

## Quick Start

### Prerequisites
- **[Bun](https://bun.sh)** `>= 1.3.13` (CLI, lint, typecheck &amp; build)
- **[Rust](https://rustup.rs)** (`cargo` + MSVC Build Tools on Windows) for **Ravel Desktop**

### Install &amp; Run

```powershell
# 1. Install dependencies
bun install

# 2. Launch Ravel Desktop (Pure Rust)
bun run desktop

# 3. Or launch the Terminal TUI
bun run dev
```

### Build &amp; Verify

```powershell
bun run build:desktop   # Release exe -> apps/desktop/target/release/ravel-desktop.exe
bun run build           # Production CLI + worker bundles (dist/)
bun run lint            # Biome check (apps/cli/src/)
bun run typecheck       # TypeScript strict check (tsc --noEmit)
bun test                # Run CLI test suite (apps/cli/tests/)
```

### Headless CLI Examples

```powershell
bun run apps/cli/src/boot.tsx --version
bun run apps/cli/src/boot.tsx --list-providers
bun run apps/cli/src/boot.tsx --headless --events --save-session "explain this repo"
bun run apps/cli/src/boot.tsx addon list
bun run apps/cli/src/boot.tsx hearth --help
```

### Preview Docs Website Locally

```powershell
cd docs/site
npx mintlify dev
# -> http://localhost:3000
```

> **Windows note:** A few legacy CLI tests expect POSIX tools (`touch`) or hit SQLite WAL `EBUSY` timing during temp-dir cleanup.

---

## Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `Ctrl+K` | Open / close Command Palette |
| `Ctrl+T` | New chat tab |
| `Ctrl+B` | Toggle left sidebar |
| `Ctrl+J` | Toggle terminal drawer |
| `Ctrl+S` | Save current file in Edit mode |
| `Ctrl+↑` / `Ctrl+↓` | Cycle prompt history (up to 50 prompts) |
| `Enter` / `Shift+Enter` | Send prompt / insert newline |
| `Esc` | Close Command Palette |

---

## Repository Structure

```text
.
├── apps/
│   ├── cli/                # Terminal TUI, Headless CLI & Hearth (src/, tests/)
│   ├── desktop/            # Ravel Desktop — Pure Rust eframe/egui (src/, assets/)
│   └── telemetry/          # Optional Cloudflare Worker analytics sink
├── docs/
│   ├── site/               # Mintlify docs site (49 pages, docs.json)
│   └── *.md                # Guides, legal notices, changelog & security policy
└── infra/
    ├── packaging/          # Windows NSIS (ravel.nsi) & Winget manifests
    └── *                   # build.ts, launcher.mjs, bundle/installer/release scripts,
                            # react-compiler.ts & cliff.toml
```

### Packaging Scripts

```powershell
bun run build:binary:windows   # Standalone Windows CLI binary
bun run bundle:windows         # Windows x64 zip bundle
bun run installer:windows      # NSIS installer (requires makensis)
bun run bundle                 # macOS arm64 bundle (bash)
bun run bundle:linux           # Linux x64 bundle (bash)
```

---

## Privacy &amp; Configuration

- **Telemetry disabled by default** (`DEFAULT_ENDPOINT = ""` in `apps/cli/src/core/telemetry.ts`).
- **Secure credentials** — Provider API keys are stored via OS keychain / Windows DPAPI, never plaintext.
- **Desktop preferences** — Saved locally to `%LOCALAPPDATA%\Ravel\desktop.json` (`~/.ravel/desktop.json` on POSIX).
- **Local index &amp; memory** — Stored per repo inside `.ravel/` (`repomap.db`, `memory.db`).

---

## Documentation

| Document | Description |
| :--- | :--- |
| [GETTING_STARTED.md](docs/GETTING_STARTED.md) | Onboarding &amp; first-run guide |
| [RAVEL.md](docs/RAVEL.md) | Architecture &amp; project conventions |
| [CONTRIBUTING.md](docs/CONTRIBUTING.md) | Contribution guidelines |
| [SECURITY.md](docs/SECURITY.md) | Security &amp; disclosure policy |
| [PRIVACY.md](docs/PRIVACY.md) | Local data &amp; privacy details |
| [CHANGELOG.md](docs/CHANGELOG.md) | Version history |
| [GOVERNANCE.md](docs/GOVERNANCE.md) | Project governance |
| [CODE_OF_CONDUCT.md](docs/CODE_OF_CONDUCT.md) | Community standards |
| [RAVEL_BSL_LICENSE.md](docs/RAVEL_BSL_LICENSE.md) | Business Source License terms |
| [COMMERCIAL_LICENSE.md](docs/COMMERCIAL_LICENSE.md) | Commercial licensing info |
| [THIRD_PARTY_LICENSES.md](docs/THIRD_PARTY_LICENSES.md) | Open-source attributions |

---

## License &amp; Maintainer

Licensed under [BUSL-1.1](LICENSE). Commercial terms are in [docs/COMMERCIAL_LICENSE.md](docs/COMMERCIAL_LICENSE.md).

<div align="center">
  <p>
    Built &amp; maintained by <strong>codewithevilxd</strong> ·
    <a href="mailto:codewithevilxd@gmail.com">codewithevilxd@gmail.com</a> ·
    <a href="https://ravel.vercel.app">ravel.vercel.app</a> ·
    <a href="https://x.com/codewithevilxd">@codewithevilxd</a>
  </p>
  <p>
    <a href="https://buymeacoffee.com/codewithevilxd"><img alt="Buy Me a Coffee" src="https://img.shields.io/badge/Buy%20Me%20a%20Coffee-codewithevilxd-ffdd00?style=flat-square&logo=buymeacoffee&logoColor=000" /></a>
  </p>
</div>
