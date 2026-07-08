<p align="center">
  <img src="docs/assets/aiyra-banner.png" alt="AIYRA Banner" width="100%" />
</p>

<h1 align="center">AIYRA</h1>
<h3 align="center">The Autonomous Work OS — Desktop-First AI Platform</h3>

<p align="center">
  <img src="https://img.shields.io/badge/status-kernel_development-blue" />
  <img src="https://img.shields.io/badge/rust-1.78+-orange" />
  <img src="https://img.shields.io/badge/tauri-v2-purple" />
  <img src="https://img.shields.io/badge/license-MIT-green" />
  <img src="https://img.shields.io/badge/layer_0_boot-FROZEN_v1.0-brightgreen" />
  <img src="https://img.shields.io/badge/layer_1_foundation-FROZEN_v1.0-brightgreen" />
</p>

---

## What is AIYRA?

**AIYRA is not a chatbot. It is not a prompt wrapper. It is not a coding assistant.**

AIYRA is a **Universal Autonomous Work Platform** — a desktop-first operating system for AI agents, capable of turning high-level goals into verified professional outcomes through a sovereign, reusable execution kernel.

Think of it as an **OS for AI** — where agents are processes, the kernel manages their lifecycle, security enforces their boundaries, and the boot system guarantees cryptographic trust before any agent runs.

---

## Architecture Overview

```
AIYRA Kernel (Rust + Tauri)
├── Layer 0: Boot System          ← Cryptographic trust chain, DAG orchestration  [FROZEN v1.0]
├── Layer 1: Runtime Foundation   ← Identity, Contracts, Lifecycle FSM, API       [FROZEN v1.0]
├── Layer 2: Discovery Pipeline   ← Directory→Registry→Compatibility→Resolver      [IN PROGRESS]
├── Layer 3: Intelligence System  ← 14 AI cognitive sub-agents                    [30% BUILT]
├── Layer 4: Execution Engine     ← Saga orchestrator, action layer, graph engine  [50% BUILT]
├── Layer 5: Security Platform    ← Vault, sandbox, zero-trust enforcement         [40% BUILT]
└── Layer 6: Observability        ← Health, metrics, distributed tracing           [25% BUILT]
```

---

## Core Principles

| Principle | Description |
|---|---|
| **Downward Dependency Only** | Upper layers can only call downward into lower layers. Never upward. |
| **Immutable Identity** | A runtime's UUID, owner, and creation timestamp never change. |
| **Zero Trust** | Every runtime must present a signed capability manifest before execution. |
| **Certified Layers** | No layer is built until the layer below is architecturally frozen. |
| **No Primitives for Structure** | Every concept is a typed struct/enum. No bare strings. |

---

## Tech Stack

| Layer | Technology |
|---|---|
| Desktop shell | [Tauri v2](https://tauri.app) |
| Kernel & all agents | [Rust](https://www.rust-lang.org/) |
| Async runtime | [Tokio](https://tokio.rs/) |
| Frontend | React + TypeScript + Vite |
| Storage | SQLite (via rusqlite) |
| Serialization | serde / serde_json |
| IPC | Tauri commands + event streams |
| Testing | Rust built-in + custom certification suites |

---

## Project Structure

```
aiyra/
├── aiyra-core/
│   ├── src/                    ← React/TypeScript frontend
│   └── src-tauri/
│       ├── src/
│       │   ├── kernel/         ← THE KERNEL (boot, runtime, registry, supervisor)
│       │   ├── intelligence/   ← 14 AI cognitive sub-agents
│       │   ├── execution/      ← Saga orchestrator + workflow engine
│       │   ├── runtime/        ← Action layer (browse, file, terminal, graph)
│       │   ├── security/       ← Vault, sandbox, tokens, trust
│       │   ├── agent_os/       ← OS-layer interface for agents
│       │   ├── workspace/      ← Workspace isolation
│       │   └── db/             ← SQLite abstraction
│       ├── tests/              ← Certification + integration test suites
│       └── tools/aiyra-audit/  ← Self-auditing compliance engine
```

**Codebase stats:**
- 343 Rust source files
- ~827 KB of kernel source code  
- 5 test suites (boot, certification, intelligence, quality, kernel)
- 1 self-auditing compliance tool (`aiyra-audit`)

---

## Governance Documents

| Document | Purpose |
|---|---|
| [`AIYRA_PLATFORM_CONSTITUTION.md`](./docs/AIYRA_PLATFORM_CONSTITUTION.md) | The 10-article supreme law governing all architectural decisions |
| [`ADR-001-kernel-identity.md`](./docs/ADR-001-kernel-identity.md) | Architectural decision: Identity vs Descriptor separation |
| [`ADR-002-runtime-discovery.md`](./docs/ADR-002-runtime-discovery.md) | Architectural decision: 7-component discovery pipeline |

---

## Development Status

| Layer | Status | Completion |
|---|---|---|
| Layer 0: Boot System | 🟢 FROZEN v1.0 | 95% |
| Layer 1: Runtime Foundation | 🟢 FROZEN v1.0 | 95% |
| Layer 2: Discovery Pipeline | 🟡 Planned (ADR-002) | 5% |
| Layer 3: Intelligence System | 🟡 In Progress | 30% |
| Layer 4: Execution Engine | 🟡 In Progress | 50% |
| Layer 5: Security Platform | 🟡 In Progress | 40% |
| Layer 6: Observability | 🔴 Scaffolded | 25% |
| Frontend (React) | 🔴 Early | 10% |

---

## Getting Started

### Prerequisites

- [Rust](https://rustup.rs/) 1.78+
- [Node.js](https://nodejs.org/) 20+
- [Tauri CLI](https://tauri.app/start/)

### Run in Development

```bash
# Install frontend dependencies
cd aiyra-core
npm install

# Run the desktop app in development mode
npm run tauri dev
```

### Run Kernel Tests

```bash
cd aiyra-core/src-tauri
cargo test --lib kernel::runtime::foundation
cargo test --lib
```

### Run Architecture Audit

```bash
cd aiyra-core/src-tauri/tools/aiyra-audit
cargo run -- --path ../../src
```

---

## Built By

**[LETSCOOKTECH Studio](https://github.com/letscooktech-studio)**  
Building the infrastructure for autonomous AI that actually works.

---

## License

MIT — See [LICENSE](./LICENSE)
