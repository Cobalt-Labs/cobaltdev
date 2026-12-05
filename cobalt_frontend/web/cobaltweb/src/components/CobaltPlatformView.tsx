import React, { useEffect, useState } from "react";
import { motion, AnimatePresence } from "framer-motion";
import {
  ArrowLeft,
  ArrowUpRight,
  CheckCircle2,
  Cpu,
  Database,
  HardDrive,
  KeyRound,
  Lock,
  Play,
  Server,
  ShieldCheck,
  Sparkles,
} from "lucide-react";
import {
  COBALT_AGENT_MODELS,
  COBALT_ROADMAP,
  DEVELOPER_PROFILE,
  type AgentModelOption,
} from "../data/portfolioData";
import {
  MagneticButton,
  PrecisionCard,
  RevealBlock,
  TelemetryPulse,
} from "./MotionPrimitives";

interface CobaltPlatformViewProps {
  onBackToPortfolio: () => void;
}

const PLATFORM_PILLARS = [
  {
    icon: Lock,
    code: "VAULT-E2EE",
    title: "Zero-Knowledge File Storage",
    description:
      "Files and conversation context are encrypted before persistent storage with Argon2id key derivation, XChaCha20-Poly1305 AEAD, and automated key rotation.",
    specs: ["XChaCha20-Poly1305", "Argon2id KDF", "TLS 1.3"],
  },
  {
    icon: Sparkles,
    code: "DUAL-AGENT",
    title: "Dual-Model AI Orchestration",
    description:
      "Cobalt AI serves as the first-party Rust transformer core, paired with normalized Kimi and Qwen adapters for seamless routing, fallback, and context persistence.",
    specs: ["Cobalt AI (v1)", "Kimi 200K", "Qwen 128K"],
  },
  {
    icon: Server,
    code: "AXUM-CORE",
    title: "Raw Rust Cloud Backend",
    description:
      "Engineered on Axum, SQLx, and object_store to run on self-hosted hardware today and scale cleanly to S3-compatible distributed storage.",
    specs: ["Rust + Axum", "PostgreSQL / SQLx", "object_store"],
  },
  {
    icon: HardDrive,
    code: "OMNI-CLIENT",
    title: "Unified Cross-Platform Access",
    description:
      "Consistent workspace across TypeScript web, Dioxus desktop, Flutter mobile via FFI, and terminal CLI clients.",
    specs: ["TypeScript", "Dioxus", "Flutter FFI"],
  },
];

export const CobaltPlatformView: React.FC<CobaltPlatformViewProps> = ({
  onBackToPortfolio,
}) => {
  const [selectedModelId, setSelectedModelId] =
    useState<AgentModelOption["id"]>("cobalt");
  const [visibleSteps, setVisibleSteps] = useState<number>(3);
  const [isSimulating, setIsSimulating] = useState(false);

  const activeModel =
    COBALT_AGENT_MODELS.find((m) => m.id === selectedModelId) ??
    COBALT_AGENT_MODELS[0];

  const runSimulation = () => {
    setIsSimulating(true);
    setVisibleSteps(0);
  };

  useEffect(() => {
    if (!isSimulating) return;
    if (visibleSteps >= activeModel.sampleResponse.length) {
      setIsSimulating(false);
      return;
    }
    const timer = setTimeout(() => {
      setVisibleSteps((s) => s + 1);
    }, 420);
    return () => clearTimeout(timer);
  }, [isSimulating, visibleSteps, activeModel.sampleResponse.length]);

  const handleSelectModel = (id: AgentModelOption["id"]) => {
    setSelectedModelId(id);
    setVisibleSteps(3);
    setIsSimulating(false);
  };

  return (
    <div className="relative">
      {/* ── PRODUCT HERO (Excelytech-inspired Precision Infrastructure) ── */}
      <section className="relative mx-auto max-w-7xl px-4 pt-28 pb-16 sm:px-6 lg:px-8 lg:pt-36 lg:pb-24">
        <RevealBlock>
          <button
            type="button"
            onClick={onBackToPortfolio}
            className="mb-8 inline-flex items-center gap-2 rounded-lg border border-white/10 bg-white/[0.03] px-3 py-1.5 font-mono text-xs text-slate-300 transition-colors hover:border-blue-500/40 hover:text-white cursor-pointer"
          >
            <ArrowLeft className="h-3.5 w-3.5" />
            <span>Back to Ibrahim Haji Portfolio</span>
          </button>
        </RevealBlock>

        <div className="grid items-center gap-10 lg:grid-cols-12 lg:gap-12">
          <div className="min-w-0 lg:col-span-7">
            <RevealBlock delay={0.04}>
              <div className="mb-5 inline-flex items-center gap-2.5 rounded-full border border-cyan-400/30 bg-cyan-500/[0.08] px-3.5 py-1.5 font-mono text-xs text-cyan-300">
                <TelemetryPulse color="#22D3EE" />
                <span>COBALT LABS · SOVEREIGN CLOUD &amp; AI</span>
              </div>
            </RevealBlock>

            <RevealBlock delay={0.08}>
              <h1 className="font-display text-4xl font-bold tracking-tight text-white sm:text-5xl lg:text-6xl lg:leading-[1.06]">
                Encrypted Cloud Storage.
                <span className="mt-1 block text-cyan-400">
                  Dual-Model AI Built In.
                </span>
              </h1>
            </RevealBlock>

            <RevealBlock delay={0.12}>
              <p className="mt-6 max-w-2xl text-base leading-relaxed text-slate-400 sm:text-lg">
                CobaltDev unifies self-hosted, end-to-end encrypted storage with a
                multi-model AI agent—combining my first-party{" "}
                <span className="text-white font-medium">Cobalt AI</span> Rust
                model with normalized{" "}
                <span className="text-white font-medium">Kimi</span> and{" "}
                <span className="text-white font-medium">Qwen</span> adapters on a
                single zero-trust control plane.
              </p>
            </RevealBlock>

            <RevealBlock delay={0.16}>
              <div className="mt-8 flex flex-wrap items-center gap-3.5">
                <MagneticButton
                  onClick={() => {
                    document
                      .getElementById("cobalt-agent")
                      ?.scrollIntoView({ behavior: "smooth" });
                  }}
                  className="inline-flex items-center gap-2 rounded-xl bg-cyan-500 px-5 py-3 text-sm font-semibold text-slate-950 shadow-[0_0_28px_rgba(34,211,238,0.3)] transition-colors hover:bg-cyan-400 cursor-pointer"
                >
                  <Play className="h-4 w-4 fill-current" />
                  <span>Test Dual-Model Router</span>
                </MagneticButton>

                <MagneticButton
                  href={DEVELOPER_PROFILE.cobaltRepo}
                  target="_blank"
                  rel="noreferrer"
                  className="inline-flex items-center gap-2 rounded-xl border border-white/12 bg-white/[0.04] px-5 py-3 text-sm font-medium text-slate-200 transition-colors hover:border-white/25 hover:bg-white/[0.08]"
                >
                  <span>Cobalt-Labs/cobaltdev</span>
                  <ArrowUpRight className="h-4 w-4" />
                </MagneticButton>
              </div>
            </RevealBlock>
          </div>

          {/* Right SLA / Architecture Spec Sheet */}
          <div className="min-w-0 lg:col-span-5">
            <RevealBlock delay={0.12}>
              <PrecisionCard
                spotlightColor="rgba(34, 211, 238, 0.14)"
                className="p-6"
              >
                <div className="flex items-center justify-between border-b border-white/[0.07] pb-4">
                  <div className="flex items-center gap-2.5">
                    <ShieldCheck className="h-5 w-5 text-cyan-400" />
                    <span className="font-display text-sm font-semibold text-white">
                      Cobalt Cloud Control Plane
                    </span>
                  </div>
                  <span className="rounded-md border border-emerald-500/30 bg-emerald-500/10 px-2 py-0.5 font-mono text-[10px] text-emerald-300">
                    RUST-NATIVE
                  </span>
                </div>

                <div className="mt-4 space-y-3 font-mono text-xs">
                  <div className="flex flex-col gap-1 rounded-lg border border-white/[0.05] bg-black/35 px-3.5 py-2.5 sm:flex-row sm:items-center sm:justify-between">
                    <span className="text-slate-400">Primary Model</span>
                    <span className="text-blue-400">Cobalt AI (Burn/Rust)</span>
                  </div>
                  <div className="flex flex-col gap-1 rounded-lg border border-white/[0.05] bg-black/35 px-3.5 py-2.5 sm:flex-row sm:items-center sm:justify-between">
                    <span className="text-slate-400">Secondary Adapters</span>
                    <span className="text-cyan-300">Kimi · Qwen</span>
                  </div>
                  <div className="flex flex-col gap-1 rounded-lg border border-white/[0.05] bg-black/35 px-3.5 py-2.5 sm:flex-row sm:items-center sm:justify-between">
                    <span className="text-slate-400">Storage Engine</span>
                    <span className="text-slate-200">Axum + SQLx + object_store</span>
                  </div>
                  <div className="flex flex-col gap-1 rounded-lg border border-white/[0.05] bg-black/35 px-3.5 py-2.5 sm:flex-row sm:items-center sm:justify-between">
                    <span className="text-slate-400">Crypto Suite</span>
                    <span className="text-emerald-300">Argon2id + XChaCha20</span>
                  </div>
                  <div className="flex flex-col gap-1 rounded-lg border border-white/[0.05] bg-black/35 px-3.5 py-2.5 sm:flex-row sm:items-center sm:justify-between">
                    <span className="text-slate-400">Vector Retrieval</span>
                    <span className="text-slate-200">hnsw-vecdb (Local)</span>
                  </div>
                </div>
              </PrecisionCard>
            </RevealBlock>
          </div>
        </div>
      </section>

      {/* ── INTERACTIVE DUAL-MODEL AGENT & PIPELINE ── */}
      <section
        id="cobalt-agent"
        className="mx-auto max-w-7xl border-t border-white/[0.07] px-4 py-20 sm:px-6 lg:px-8"
      >
        <RevealBlock>
          <div className="flex flex-col justify-between gap-4 md:flex-row md:items-end">
            <div>
              <div className="font-mono text-xs uppercase tracking-widest text-cyan-400">
                Interactive Orchestrator
              </div>
              <h2 className="mt-2 font-display text-3xl font-bold text-white sm:text-4xl">
                Dual-Model Agent &amp; Encrypted Pipeline
              </h2>
              <p className="mt-2 max-w-2xl text-sm text-slate-400">
                Switch between the first-party Cobalt AI model and Kimi / Qwen
                adapters to inspect how requests are encrypted, scrubbed, and
                routed.
              </p>
            </div>
            <button
              type="button"
              onClick={runSimulation}
              className="inline-flex shrink-0 items-center gap-2 rounded-xl border border-cyan-400/35 bg-cyan-500/10 px-4 py-2.5 font-mono text-xs font-semibold text-cyan-200 transition-colors hover:bg-cyan-500/20 cursor-pointer"
            >
              <Play className="h-3.5 w-3.5" />
              <span>{isSimulating ? "Tracing..." : "Run Simulated Trace"}</span>
            </button>
          </div>
        </RevealBlock>

        {/* Animated Bus Diagram */}
        <RevealBlock delay={0.08}>
          <div className="mt-8 rounded-2xl border border-white/[0.08] bg-[#090B11] p-5 sm:p-6">
            <div className="grid items-center gap-4 md:grid-cols-4">
              {[
                {
                  icon: KeyRound,
                  title: "1. Client Vault",
                  sub: "Argon2id + XChaCha20",
                  color: "text-emerald-400",
                },
                {
                  icon: Server,
                  title: "2. Axum Gateway",
                  sub: "Auth + PII Scrubbing",
                  color: "text-blue-400",
                },
                {
                  icon: Database,
                  title: "3. HNSW Context",
                  sub: "Encrypted Workspace RAG",
                  color: "text-cyan-400",
                },
                {
                  icon: Cpu,
                  title: `4. ${activeModel.name}`,
                  sub: activeModel.latency,
                  color: "text-white",
                },
              ].map((node, i) => {
                const Icon = node.icon;
                return (
                  <div
                    key={node.title}
                    className="relative flex items-center gap-3 rounded-xl border border-white/[0.07] bg-[#0D1018] p-4"
                  >
                    <div className="flex h-10 w-10 shrink-0 items-center justify-center rounded-lg border border-white/10 bg-white/[0.03]">
                      <Icon className={`h-4 w-4 ${node.color}`} />
                    </div>
                    <div className="min-w-0">
                      <div className="truncate font-display text-xs font-semibold text-white">
                        {node.title}
                      </div>
                      <div className="truncate font-mono text-[11px] text-slate-400">
                        {node.sub}
                      </div>
                    </div>
                    {i < 3 && (
                      <motion.div
                        aria-hidden
                        animate={{ opacity: [0.3, 1, 0.3] }}
                        transition={{
                          duration: 1.8,
                          repeat: Infinity,
                          delay: i * 0.35,
                        }}
                        className="hidden md:block absolute -right-3 top-1/2 h-1.5 w-2 -translate-y-1/2 rounded-full bg-cyan-400"
                      />
                    )}
                  </div>
                );
              })}
            </div>

            {/* Model Switcher + Trace Console */}
            <div className="mt-6 grid gap-6 lg:grid-cols-12">
              <div className="min-w-0 space-y-2.5 lg:col-span-5">
                {COBALT_AGENT_MODELS.map((model) => {
                  const isActive = model.id === activeModel.id;
                  return (
                    <button
                      key={model.id}
                      type="button"
                      onClick={() => handleSelectModel(model.id)}
                      className={`w-full rounded-xl border p-4 text-left transition-all cursor-pointer ${
                        isActive
                          ? "border-cyan-400/45 bg-cyan-500/[0.08]"
                          : "border-white/[0.07] bg-[#0D1018]/70 hover:border-white/20"
                      }`}
                    >
                      <div className="flex items-center justify-between">
                        <span className="font-display text-sm font-semibold text-white">
                          {model.name}
                        </span>
                        <span className="font-mono text-[11px] text-cyan-300">
                          {model.latency}
                        </span>
                      </div>
                      <div className="mt-1 font-mono text-[11px] text-slate-400">
                        {model.role} · {model.contextWindow}
                      </div>
                      <p className="mt-2 text-xs leading-relaxed text-slate-400">
                        {model.strength}
                      </p>
                    </button>
                  );
                })}
              </div>

              <div className="flex min-w-0 flex-col justify-between rounded-xl border border-white/[0.08] bg-black/50 p-4 font-mono text-xs sm:p-5 lg:col-span-7">
                <div className="min-w-0">
                  <div className="flex flex-wrap items-center justify-between gap-2 border-b border-white/[0.07] pb-3 text-[11px] text-slate-400">
                    <span className="truncate">ORCHESTRATOR TRACE · {activeModel.provider}</span>
                    <span className="shrink-0 text-emerald-400">TLS + E2EE</span>
                  </div>

                  <div className="mt-4 break-words rounded-lg border border-white/[0.06] bg-[#0D1018] p-3 text-slate-200">
                    <span className="text-cyan-400">prompt&gt; </span>
                    {activeModel.samplePrompt}
                  </div>

                  <div className="mt-4 space-y-2.5">
                    <AnimatePresence>
                      {activeModel.sampleResponse
                        .slice(0, visibleSteps)
                        .map((line, idx) => (
                          <motion.div
                            key={`${activeModel.id}-${idx}`}
                            initial={{ opacity: 0, x: -8 }}
                            animate={{ opacity: 1, x: 0 }}
                            transition={{ duration: 0.25 }}
                            className="flex items-start gap-2 text-slate-300"
                          >
                            <CheckCircle2 className="mt-0.5 h-3.5 w-3.5 shrink-0 text-emerald-400" />
                            <span className="min-w-0 break-words leading-relaxed">{line}</span>
                          </motion.div>
                        ))}
                    </AnimatePresence>
                  </div>
                </div>

                <div className="mt-6 flex items-center justify-between border-t border-white/[0.06] pt-3 text-[11px] text-slate-500">
                  <span>Zero-trust boundary preserved</span>
                  <span>Model: {activeModel.id.toUpperCase()}</span>
                </div>
              </div>
            </div>
          </div>
        </RevealBlock>
      </section>

      {/* ── ARCHITECTURE PILLARS ── */}
      <section
        id="cobalt-arch"
        className="mx-auto max-w-7xl border-t border-white/[0.07] px-4 py-20 sm:px-6 lg:px-8"
      >
        <RevealBlock>
          <div id="cobalt-security" className="font-mono text-xs uppercase tracking-widest text-cyan-400">
            Platform Architecture
          </div>
          <h2 className="mt-2 font-display text-3xl font-bold text-white sm:text-4xl">
            Built for Ownership, Speed &amp; Privacy
          </h2>
        </RevealBlock>

        <div className="mt-10 grid gap-5 sm:grid-cols-2">
          {PLATFORM_PILLARS.map((pillar, idx) => {
            const Icon = pillar.icon;
            return (
              <RevealBlock key={pillar.code} delay={idx * 0.05}>
                <PrecisionCard
                  spotlightColor="rgba(34, 211, 238, 0.12)"
                  className="h-full p-6"
                >
                  <div className="flex items-center justify-between">
                    <div className="flex h-10 w-10 items-center justify-center rounded-lg border border-cyan-400/25 bg-cyan-500/10">
                      <Icon className="h-5 w-5 text-cyan-400" />
                    </div>
                    <span className="font-mono text-[11px] text-slate-500">
                      {pillar.code}
                    </span>
                  </div>
                  <h3 className="mt-4 font-display text-xl font-bold text-white">
                    {pillar.title}
                  </h3>
                  <p className="mt-2 text-sm leading-relaxed text-slate-400">
                    {pillar.description}
                  </p>
                  <div className="mt-5 flex flex-wrap gap-1.5">
                    {pillar.specs.map((spec) => (
                      <span
                        key={spec}
                        className="rounded border border-white/[0.08] bg-white/[0.03] px-2.5 py-0.5 font-mono text-[11px] text-slate-300"
                      >
                        {spec}
                      </span>
                    ))}
                  </div>
                </PrecisionCard>
              </RevealBlock>
            );
          })}
        </div>
      </section>

      {/* ── ROADMAP ── */}
      <section
        id="cobalt-roadmap"
        className="mx-auto max-w-7xl border-t border-white/[0.07] px-4 py-20 sm:px-6 lg:px-8"
      >
        <RevealBlock>
          <div className="font-mono text-xs uppercase tracking-widest text-cyan-400">
            Ecosystem Milestones
          </div>
          <h2 className="mt-2 font-display text-3xl font-bold text-white sm:text-4xl">
            Cobalt Labs Roadmap
          </h2>
        </RevealBlock>

        <div className="mt-10 grid gap-5 sm:grid-cols-2 lg:grid-cols-4">
          {COBALT_ROADMAP.map((item, idx) => (
            <RevealBlock key={item.phase} delay={idx * 0.05}>
              <PrecisionCard className="h-full p-5">
                <div className="flex items-center justify-between">
                  <span className="font-mono text-xs font-semibold text-cyan-400">
                    {item.phase}
                  </span>
                  <span
                    className={`rounded px-2 py-0.5 font-mono text-[10px] uppercase ${
                      item.status === "Completed"
                        ? "bg-emerald-500/15 text-emerald-300"
                        : item.status === "Active"
                        ? "bg-blue-500/15 text-blue-300"
                        : "bg-white/[0.06] text-slate-400"
                    }`}
                  >
                    {item.status}
                  </span>
                </div>
                <h3 className="mt-3 font-display text-lg font-bold text-white">
                  {item.title}
                </h3>
                <ul className="mt-3 space-y-2 text-xs text-slate-400">
                  {item.items.map((bullet) => (
                    <li key={bullet} className="flex items-start gap-2">
                      <span className="mt-1.5 h-1 w-1 shrink-0 rounded-full bg-cyan-400" />
                      <span>{bullet}</span>
                    </li>
                  ))}
                </ul>
              </PrecisionCard>
            </RevealBlock>
          ))}
        </div>
      </section>
    </div>
  );
};
