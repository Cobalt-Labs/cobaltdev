export type ProjectCategory = "All" | "Systems & Rust" | "AI & Cloud" | "Apps & FFI";

export interface ProjectItem {
  id: string;
  index: string;
  title: string;
  tagline: string;
  description: string;
  category: Exclude<ProjectCategory, "All">;
  stack: string[];
  metrics: { label: string; value: string }[];
  url: string;
  status: "Flagship" | "Production" | "Open Source" | "Research";
  stars?: number;
  highlight: string;
}

export const DEVELOPER_PROFILE = {
  name: "Ibrahim Haji",
  handle: "ibrahim-3595",
  role: "Systems Engineer & Founder @ Cobalt Labs",
  location: "Pune, Maharashtra",
  email: "ibrahim.haji.3595@gmail.com",
  github: "https://github.com/ibrahim-3595",
  cobaltOrg: "https://github.com/Cobalt-Labs",
  cobaltRepo: "https://github.com/Cobalt-Labs/cobaltdev",
  twitter: "https://x.com/ibrahim_3595",
  liveUrl: "https://cobaltdev.vercel.app",
  bio: "Building the machinery beneath the machines — from deterministic time-travel debuggers, async runtimes, and arena allocators in Rust to encrypted cloud infrastructure and dual-model AI orchestration.",
  yearsExperience: "7+",
  stats: [
    { value: "7+", label: "Years Engineering", detail: "Mobile → Systems & AI" },
    { value: "100%", label: "Built From Source", detail: "Original Rust & TS" },
    { value: "0-Dep", label: "Core Primitives", detail: "Runtimes & Allocators" },
    { value: "Dual", label: "Model Agent", detail: "Cobalt AI + Kimi / Qwen" },
  ],
};

export const PROJECTS: ProjectItem[] = [
  {
    id: "cobaltdev",
    index: "01",
    title: "CobaltDev & Cobalt Cloud",
    tagline: "Encrypted Private Cloud + Dual-Model AI Platform",
    description:
      "Self-hosted encrypted cloud storage paired with an integrated dual-model AI agent. Built from scratch on an Axum + SQLx + object_store Rust backend with a unified orchestrator routing between the first-party Cobalt AI transformer and Kimi / Qwen adapters.",
    category: "AI & Cloud",
    stack: ["Rust", "Axum", "SQLx", "Dioxus", "Cobalt AI", "Kimi / Qwen"],
    metrics: [
      { label: "Encryption", value: "E2E + Key Rotation" },
      { label: "Orchestrator", value: "Dual-Model" },
    ],
    url: "https://github.com/Cobalt-Labs/cobaltdev",
    status: "Flagship",
    stars: 9,
    highlight: "Flagship Ecosystem",
  },
  {
    id: "time-travel-debugger",
    index: "02",
    title: "Deterministic Simulator & Time-Travel Debugger",
    tagline: "Zero-Dependency State Snapshot & Timeline Rewinder",
    description:
      "A dependency-free Rust deterministic simulator and time-travel debugger that snapshots execution state to instantly rewind and branch into alternate timelines — built from scratch for replaying complex state machines without OS interference.",
    category: "Systems & Rust",
    stack: ["Rust", "Zero-Deps", "State Snapshots", "Determinism"],
    metrics: [
      { label: "Dependencies", value: "0 external" },
      { label: "Execution", value: "Rewind & Branch" },
    ],
    url: "https://github.com/Cobalt-Labs/deterministic-simulator-and-time-travel-debugger",
    status: "Open Source",
    highlight: "Systems Tooling",
  },
  {
    id: "encrypt-notepad",
    index: "03",
    title: "EncryptNote",
    tagline: "Zero-Knowledge Cross-Platform Notepad via Rust FFI",
    description:
      "Offline, tamper-proof, zero-knowledge notepad pairing a Flutter UI with a memory-safe Rust core over flutter_rust_bridge FFI. Uses Argon2 key derivation, XChaCha20-Poly1305 authenticated encryption, and SurrealDB storage.",
    category: "Apps & FFI",
    stack: ["Flutter", "Rust FFI", "XChaCha20-Poly1305", "Argon2", "SurrealDB"],
    metrics: [
      { label: "Cipher", value: "XChaCha20-Poly1305" },
      { label: "KDF", value: "Argon2id" },
    ],
    url: "https://github.com/ibrahim-3595/Encrypt-Notepad",
    status: "Production",
    stars: 4,
    highlight: "Zero-Knowledge App",
  },
  {
    id: "hnsw-batched-infer",
    index: "04",
    title: "HNSW VecDB & Batched Infer Server",
    tagline: "Vector Search & Batched LLM Inference in Pure Rust",
    description:
      "High-throughput HNSW approximate nearest-neighbor vector database paired with a continuous-batching inference server engineered from scratch in Rust to power low-latency retrieval and local model serving inside Cobalt AI.",
    category: "AI & Cloud",
    stack: ["Rust", "HNSW", "Batched Inference", "Embeddings"],
    metrics: [
      { label: "Index", value: "HNSW Graph" },
      { label: "Serving", value: "Batched Rust" },
    ],
    url: "https://github.com/Cobalt-Labs/hnsw-vecdb",
    status: "Research",
    highlight: "AI Infrastructure",
  },
  {
    id: "mini-async-arena",
    index: "05",
    title: "Mini Async Runtime & Bump Arena Allocator",
    tagline: "From-Scratch Task Scheduler & Memory Management",
    description:
      "Foundational systems primitives written from scratch in Rust: a lightweight asynchronous executor exploring task waking and polling internals alongside a fast bump/arena allocator for deterministic memory layouts.",
    category: "Systems & Rust",
    stack: ["Rust", "Async Internals", "Arena Allocator", "Unsafe Rust"],
    metrics: [
      { label: "Scope", value: "Runtime + Allocator" },
      { label: "Overhead", value: "Zero-GC" },
    ],
    url: "https://github.com/Cobalt-Labs/mini-async-runtime",
    status: "Open Source",
    highlight: "Runtime Primitives",
  },
  {
    id: "burn-core",
    index: "06",
    title: "Burn Core",
    tagline: "Low-Level Systems & Foundational Rust Components",
    description:
      "A Rust-based exploration of core systems and low-level programming concepts, focused on building foundational compute and runtime components from scratch without heavy abstractions.",
    category: "Systems & Rust",
    stack: ["Rust", "Systems", "Memory Layout", "Zero-Overhead"],
    metrics: [
      { label: "Language", value: "Pure Rust" },
      { label: "Focus", value: "Core Systems" },
    ],
    url: "https://github.com/Cobalt-Labs/burn-core",
    status: "Open Source",
    stars: 2,
    highlight: "Core Systems",
  },
  {
    id: "vault-note",
    index: "07",
    title: "VaultNote",
    tagline: "Local-First Full-Stack Encrypted Notes",
    description:
      "Local-first, full-stack note-taking app built from scratch with Rust, Leptos, and Axum. Features a Tailwind-styled web interface, instant hotkey saving (Ctrl+S), and an architecture designed for offline-first CRDT syncing.",
    category: "Apps & FFI",
    stack: ["Rust", "Leptos", "Axum", "Tailwind", "CRDT-Ready"],
    metrics: [
      { label: "Persistence", value: "Instant Ctrl+S" },
      { label: "Architecture", value: "Local-First" },
    ],
    url: "https://github.com/Cobalt-Labs/vault-note",
    status: "Production",
    highlight: "Full-Stack Rust",
  },
  {
    id: "zk-unsafe-tooling",
    index: "08",
    title: "ZK Auth Demo & Unsafe-Lint",
    tagline: "Zero-Knowledge Auth & Static Safety Tooling",
    description:
      "Original security and developer tooling in Rust: a zero-knowledge authentication proof-of-concept alongside a static linter for auditing unsafe Rust blocks and cargo-xtend workspace automation.",
    category: "Systems & Rust",
    stack: ["Rust", "Zero-Knowledge", "Static Analysis", "Cargo"],
    metrics: [
      { label: "Auth", value: "ZK Proof Demo" },
      { label: "Tooling", value: "Unsafe Audit" },
    ],
    url: "https://github.com/Cobalt-Labs/zk-auth-demo",
    status: "Open Source",
    highlight: "Security & Tooling",
  },
];

export const CAPABILITIES = [
  {
    code: "SYS-01",
    title: "Systems & Runtime Engineering",
    description:
      "Deterministic time-travel debuggers, async executors, bump/arena allocators, and static safety linters built from scratch in Rust.",
    tags: ["Rust", "Async Runtime", "Allocators", "Determinism"],
  },
  {
    code: "SEC-02",
    title: "Zero-Knowledge & Encrypted Cloud",
    description:
      "Client-side key derivation (Argon2id), XChaCha20-Poly1305 encryption, ZK auth, and self-hosted object_store infrastructure.",
    tags: ["Argon2id", "XChaCha20", "Axum", "SQLx"],
  },
  {
    code: "AI-03",
    title: "Dual-Model AI Orchestration",
    description:
      "First-party Cobalt AI transformer models paired with Kimi and Qwen provider adapters, HNSW vector search, and batched inference.",
    tags: ["Cobalt AI", "Kimi", "Qwen", "HNSW VecDB"],
  },
  {
    code: "APP-04",
    title: "Cross-Platform Clients & FFI",
    description:
      "Production TypeScript/React web interfaces, Leptos/Dioxus web apps, and Flutter mobile/desktop apps backed by Rust FFI cores.",
    tags: ["TypeScript", "Leptos", "Dioxus", "Rust FFI"],
  },
];

export interface AgentModelOption {
  id: "cobalt" | "kimi" | "qwen";
  name: string;
  role: string;
  provider: string;
  latency: string;
  contextWindow: string;
  strength: string;
  samplePrompt: string;
  sampleResponse: string[];
  accent: string;
}

export const COBALT_AGENT_MODELS: AgentModelOption[] = [
  {
    id: "cobalt",
    name: "Cobalt AI (v1-rust)",
    role: "Primary First-Party Model",
    provider: "Cobalt Labs · Self-Hosted Burn/Rust",
    latency: "18 ms TTFT",
    contextWindow: "Local Vault Context",
    strength:
      "Private-by-default inference over encrypted workspace files & HNSW embeddings without leaving your node.",
    samplePrompt:
      "Summarize Q4 architecture notes from /vault/kernel-sync.md without external egress.",
    sampleResponse: [
      "[vault] Decrypting /vault/kernel-sync.md locally via XChaCha20-Poly1305...",
      "[hnsw] Retrieved 4 semantic chunks (cosine > 0.89) in 3.2 ms",
      "[cobalt-ai] Summary: Snapshot ring-buffer reduced lock contention by 41%; next milestone is S3-compatible object_store replication.",
    ],
    accent: "#3B82F6",
  },
  {
    id: "kimi",
    name: "Kimi Adapter",
    role: "Secondary Long-Context Engine",
    provider: "Moonshot Kimi · Normalized Adapter",
    latency: "140 ms TTFT",
    contextWindow: "200K+ Context",
    strength:
      "Deep multi-file synthesis, long-horizon codebase reasoning, and structured architectural audits via Cobalt's scrubbed proxy.",
    samplePrompt:
      "Audit Axum auth middleware + SQLx migrations for zero-trust token rotation.",
    sampleResponse: [
      "[router] Scrubbing PII & secret tokens before outbound adapter dispatch...",
      "[kimi-adapter] Normalized streaming response active",
      "[audit] Verified: Refresh tokens use Argon2id hashes + short-lived JWTs; recommend adding strict audience claim check on /v1/files/*.",
    ],
    accent: "#22D3EE",
  },
  {
    id: "qwen",
    name: "Qwen Adapter",
    role: "Secondary Code & Reasoning Engine",
    provider: "Alibaba Qwen · Normalized Adapter",
    latency: "115 ms TTFT",
    contextWindow: "128K Context",
    strength:
      "High-precision Rust/TypeScript code generation, FFI binding verification, and algorithmic optimization.",
    samplePrompt:
      "Generate a zero-copy Axum streaming upload handler into object_store.",
    sampleResponse: [
      "[router] Routing code-gen task to Qwen adapter with Rust workspace schema...",
      "[qwen-adapter] Emitting verified Axum BodyDataStream -> PutPayload pipeline",
      "[verify] Zero-copy chunking enabled; peak memory bounded to 64 KB per concurrent upload.",
    ],
    accent: "#10B981",
  },
];

export interface ArchitectureLayer {
  id: "systems" | "backend" | "ai";
  index: string;
  label: string;
  title: string;
  summary: string;
  invariants: string[];
  components: { name: string; role: string; repoUrl: string }[];
  flow: string[];
}

export const ARCHITECTURE_LAYERS: ArchitectureLayer[] = [
  {
    id: "systems",
    index: "L1",
    label: "Systems & Memory",
    title: "Deterministic Runtimes, Allocators & Safety",
    summary:
      "Low-level Rust primitives engineered from scratch without heavy runtime dependencies: deterministic state-snapshot debugging, custom async task scheduling, bump/arena allocation, and unsafe-block static linting.",
    invariants: [
      "Zero external runtime dependencies in deterministic simulator",
      "O(1) arena allocation & deterministic memory layout",
      "Static audit pass on unsafe FFI boundaries",
    ],
    components: [
      {
        name: "deterministic-simulator-and-time-travel-debugger",
        role: "Snapshot rewind & timeline branching",
        repoUrl:
          "https://github.com/Cobalt-Labs/deterministic-simulator-and-time-travel-debugger",
      },
      {
        name: "mini-async-runtime",
        role: "From-scratch executor & waker scheduling",
        repoUrl: "https://github.com/Cobalt-Labs/mini-async-runtime",
      },
      {
        name: "bump-arena-allocator",
        role: "Fast bump/arena memory management",
        repoUrl: "https://github.com/Cobalt-Labs/bump-arena-allocator",
      },
      {
        name: "unsafe-lint & burn-core",
        role: "Unsafe static analysis & core primitives",
        repoUrl: "https://github.com/Cobalt-Labs/burn-core",
      },
    ],
    flow: ["State Snapshot", "Arena Alloc", "Task Poll", "Timeline Rewind"],
  },
  {
    id: "backend",
    index: "L2",
    label: "Encrypted Backend",
    title: "Zero-Knowledge Cloud, Auth & Storage Plane",
    summary:
      "Self-hosted Rust backend powered by Axum, SQLx, and object_store. Every file and workspace secret is encrypted client-side with Argon2id + XChaCha20-Poly1305 before hitting persistent storage.",
    invariants: [
      "Zero plaintext persisted on server-side object_store",
      "Argon2id memory-hard KDF + automated key rotation",
      "Strict separation of auth, encryption, and storage handlers",
    ],
    components: [
      {
        name: "cobalt_backend (CobaltDev)",
        role: "Axum HTTP/TLS gateway & storage lifecycle",
        repoUrl: "https://github.com/Cobalt-Labs/cobaltdev",
      },
      {
        name: "Encrypt-Notepad",
        role: "Flutter + Rust FFI zero-knowledge vault",
        repoUrl: "https://github.com/ibrahim-3595/Encrypt-Notepad",
      },
      {
        name: "zk-auth-demo",
        role: "Zero-knowledge authentication proof",
        repoUrl: "https://github.com/Cobalt-Labs/zk-auth-demo",
      },
      {
        name: "vault-note",
        role: "Local-first Leptos + Axum workspace",
        repoUrl: "https://github.com/Cobalt-Labs/vault-note",
      },
    ],
    flow: ["Argon2id KDF", "XChaCha20 AEAD", "Axum Gateway", "object_store"],
  },
  {
    id: "ai",
    index: "L3",
    label: "Dual-Model AI Mesh",
    title: "Cobalt AI + Kimi / Qwen Orchestration & RAG",
    summary:
      "Unified multi-model agent routing between the first-party Cobalt AI Rust transformer and normalized Kimi (200K) / Qwen (128K) adapters, backed by local HNSW vector search and batched inference.",
    invariants: [
      "Private-by-default local retrieval via HNSW VecDB",
      "Normalized request/response schema across all adapters",
      "PII & secret scrubbing before external adapter dispatch",
    ],
    components: [
      {
        name: "cobalt_ai + rig_agent",
        role: "First-party Rust transformer & orchestrator",
        repoUrl: "https://github.com/Cobalt-Labs/cobaltdev",
      },
      {
        name: "hnsw-vecdb",
        role: "Approximate nearest-neighbor vector index",
        repoUrl: "https://github.com/Cobalt-Labs/hnsw-vecdb",
      },
      {
        name: "batched-infer-server",
        role: "Continuous-batching Rust inference server",
        repoUrl: "https://github.com/Cobalt-Labs/batched-infer-server",
      },
      {
        name: "Kimi & Qwen Adapters",
        role: "Secondary long-context & code-gen routing",
        repoUrl: "https://github.com/Cobalt-Labs/cobaltdev",
      },
    ],
    flow: ["HNSW Retrieval", "PII Scrubber", "Dual-Model Router", "Stream Out"],
  },
];

export interface ForkedRepoItem {
  name: string;
  description: string;
  url: string;
  tag: string;
}

export const FORKED_REPOS: ForkedRepoItem[] = [
  {
    name: "ibrahim-3595/whispem-lang",
    description:
      "Self-hosted programming language and standalone C VM fork.",
    url: "https://github.com/ibrahim-3595/whispem-lang",
    tag: "Fork · Language / VM",
  },
  {
    name: "Cobalt-Labs/cobalt_journal",
    description:
      "Privacy-first diary app fork exploring Rust journaling workflows.",
    url: "https://github.com/Cobalt-Labs/cobalt_journal",
    tag: "Fork · Rust App",
  },
  {
    name: "ibrahim-3595/stackmate-core",
    description: "Core Rust-C FFI fork for Stackmate Wallet.",
    url: "https://github.com/ibrahim-3595/stackmate-core",
    tag: "Fork · Rust-C FFI",
  },
  {
    name: "ibrahim-3595/rusty_ffmpeg",
    description: "FFI bindings fork for FFmpeg inner libraries.",
    url: "https://github.com/ibrahim-3595/rusty_ffmpeg",
    tag: "Fork · FFI Bindings",
  },
  {
    name: "ibrahim-3595/UniSystem-AudioShare",
    description: "Low-latency cross-platform audio capture fork.",
    url: "https://github.com/ibrahim-3595/UniSystem-AudioShare",
    tag: "Fork · Audio",
  },
  {
    name: "ibrahim-3595/boltz-rust",
    description: "Boltz Rust crate fork.",
    url: "https://github.com/ibrahim-3595/boltz-rust",
    tag: "Fork · Crate",
  },
];

export const COBALT_ROADMAP = [
  {
    phase: "Phase 01",
    title: "Foundation",
    status: "Completed",
    items: [
      "Cobalt Labs Rust workspace & systems core",
      "Cross-platform TypeScript & Rust FFI clients",
      "Unified Axum + SQLx service contracts",
    ],
  },
  {
    phase: "Phase 02",
    title: "Cobalt Cloud",
    status: "Active",
    items: [
      "Zero-knowledge file encryption & key rotation",
      "Self-hosted object_store & private HDD/SSD nodes",
      "Unified encrypted cloud dashboard",
    ],
  },
  {
    phase: "Phase 03",
    title: "Dual-Model Cobalt AI",
    status: "Active",
    items: [
      "First-party Cobalt AI Rust transformer",
      "Kimi & Qwen normalized provider adapters",
      "HNSW vector retrieval & persistent context",
    ],
  },
  {
    phase: "Phase 04",
    title: "Cobalt OS & Distributed Mesh",
    status: "Roadmap",
    items: [
      "S3-compatible distributed storage replication",
      "Cobalt OS & kernel-level isolation primitives",
      "Decentralized compute scheduling",
    ],
  },
];
