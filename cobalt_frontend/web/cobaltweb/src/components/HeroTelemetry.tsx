import React, { useState } from "react";
import { motion, AnimatePresence } from "framer-motion";
import { Cpu, Lock, Terminal, CheckCircle2 } from "lucide-react";

interface SpecTab {
  id: string;
  label: string;
  command: string;
  lines: { key: string; value: string; accent?: string }[];
  footer: string;
}

const SPEC_TABS: SpecTab[] = [
  {
    id: "cobalt",
    label: "cobalt-cloud",
    command: "cargo run -p cobalt_cloud --release",
    lines: [
      { key: "BACKEND", value: "Axum + SQLx + object_store (Rust)", accent: "text-blue-400" },
      { key: "ENCRYPTION", value: "E2E Client-Side + Key Rotation", accent: "text-emerald-400" },
      { key: "PRIMARY_AI", value: "Cobalt AI (First-Party Transformer)" },
      { key: "ADAPTERS", value: "Kimi (200K) · Qwen (128K) Router", accent: "text-cyan-400" },
      { key: "RETRIEVAL", value: "hnsw-vecdb + batched-infer-server" },
    ],
    footer: "Status: Listening on 0.0.0.0:8443 · TLS 1.3",
  },
  {
    id: "timetravel",
    label: "time-travel",
    command: "cargo test -p deterministic_sim -- --nocapture",
    lines: [
      { key: "ENGINE", value: "Deterministic State-Machine Sim", accent: "text-blue-400" },
      { key: "SNAPSHOTS", value: "Instant Rewind & Timeline Branch", accent: "text-emerald-400" },
      { key: "DEPS", value: "Zero external crate dependencies" },
      { key: "ISOLATION", value: "Replay without OS interference", accent: "text-cyan-400" },
      { key: "TARGET", value: "Complex distributed & async state" },
    ],
    footer: "Status: All 100% deterministic replay checks passed",
  },
  {
    id: "encryptnote",
    label: "encrypt-note",
    command: "flutter_rust_bridge_codegen --verify",
    lines: [
      { key: "BRIDGE", value: "Flutter UI ↔ Rust Core via FFI", accent: "text-blue-400" },
      { key: "CIPHER", value: "XChaCha20-Poly1305 AEAD", accent: "text-emerald-400" },
      { key: "KDF", value: "Argon2id memory-hard derivation" },
      { key: "STORAGE", value: "SurrealDB local-first vault", accent: "text-cyan-400" },
      { key: "POSTURE", value: "Offline · Zero-Knowledge · Tamper-Proof" },
    ],
    footer: "Status: Zero plaintext persisted on disk",
  },
];

export const HeroTelemetry: React.FC = () => {
  const [activeId, setActiveId] = useState<string>("cobalt");
  const active = SPEC_TABS.find((t) => t.id === activeId) ?? SPEC_TABS[0];

  return (
    <div className="relative rounded-2xl border border-white/[0.09] bg-[#090B11]/95 shadow-[0_24px_80px_rgba(0,0,0,0.65)] overflow-hidden">
      {/* Window Header */}
      <div className="flex flex-col gap-2.5 border-b border-white/[0.07] bg-[#0D1018] px-4 py-3 sm:flex-row sm:items-center sm:justify-between">
        <div className="flex items-center gap-2 min-w-0">
          <Terminal className="h-3.5 w-3.5 shrink-0 text-blue-400" />
          <span className="truncate font-mono text-[11px] font-medium text-slate-300">
            system-inspector.rs
          </span>
        </div>
        <div className="flex flex-wrap items-center gap-1.5">
          {SPEC_TABS.map((tab) => (
            <button
              key={tab.id}
              type="button"
              onClick={() => setActiveId(tab.id)}
              className={`relative rounded-md px-2.5 py-1 font-mono text-[11px] transition-colors cursor-pointer ${
                tab.id === activeId
                  ? "text-white"
                  : "text-slate-500 hover:text-slate-300"
              }`}
            >
              {tab.id === activeId && (
                <motion.span
                  layoutId="hero-tab-bg"
                  transition={{ type: "spring", stiffness: 420, damping: 32 }}
                  className="absolute inset-0 rounded-md bg-blue-500/20 border border-blue-500/40"
                />
              )}
              <span className="relative z-10">{tab.label}</span>
            </button>
          ))}
        </div>
      </div>

      {/* Body */}
      <div className="p-5 font-mono text-xs">
        <div className="mb-4 flex items-center gap-2 rounded-lg border border-white/[0.06] bg-black/40 px-3 py-2 text-slate-300">
          <span className="text-blue-400 select-none">$</span>
          <span className="truncate">{active.command}</span>
        </div>

        <AnimatePresence mode="wait">
          <motion.div
            key={active.id}
            initial={{ opacity: 0, y: 6 }}
            animate={{ opacity: 1, y: 0 }}
            exit={{ opacity: 0, y: -6 }}
            transition={{ duration: 0.2 }}
            className="space-y-2.5"
          >
            {active.lines.map((line) => (
              <div
                key={line.key}
                className="flex flex-col gap-0.5 border-b border-white/[0.04] pb-2 last:border-b-0 last:pb-0 sm:flex-row sm:items-baseline sm:justify-between sm:gap-4"
              >
                <span className="text-[11px] tracking-wider text-slate-500 shrink-0">
                  {line.key}
                </span>
                <span
                  className={`break-words text-[12px] sm:text-right ${
                    line.accent ?? "text-slate-200"
                  }`}
                >
                  {line.value}
                </span>
              </div>
            ))}
          </motion.div>
        </AnimatePresence>

        {/* Footer */}
        <div className="mt-5 flex flex-wrap items-center justify-between gap-2 border-t border-white/[0.07] pt-3 text-[11px] text-slate-400">
          <span className="flex min-w-0 items-center gap-1.5 text-emerald-400">
            <CheckCircle2 className="h-3.5 w-3.5 shrink-0" />
            <span className="truncate">{active.footer}</span>
          </span>
          <span className="hidden sm:inline-flex items-center gap-1 text-slate-500">
            <Lock className="h-3 w-3" />
            <Cpu className="h-3 w-3" />
          </span>
        </div>
      </div>
    </div>
  );
};
