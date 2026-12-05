import React, { useState } from "react";
import { motion, AnimatePresence } from "framer-motion";
import {
  ArrowRight,
  ArrowUpRight,
  CheckCircle2,
  Cpu,
  Database,
  Layers,
  ShieldCheck,
} from "lucide-react";
import {
  ARCHITECTURE_LAYERS,
  type ArchitectureLayer,
} from "../data/portfolioData";
import { PrecisionCard, RevealBlock } from "./MotionPrimitives";

const LAYER_ICONS: Record<ArchitectureLayer["id"], React.ElementType> = {
  systems: Cpu,
  backend: ShieldCheck,
  ai: Database,
};

export const ArchitectureExplorer: React.FC = () => {
  const [activeId, setActiveId] = useState<ArchitectureLayer["id"]>("systems");
  const activeLayer =
    ARCHITECTURE_LAYERS.find((l) => l.id === activeId) ??
    ARCHITECTURE_LAYERS[0];

  return (
    <section
      id="architecture"
      className="mx-auto max-w-7xl border-t border-white/[0.07] px-4 py-20 sm:px-6 lg:px-8"
    >
      <RevealBlock>
        <div className="flex flex-col justify-between gap-4 md:flex-row md:items-end">
          <div>
            <div className="font-mono text-xs uppercase tracking-widest text-blue-400">
              Interactive Blueprint
            </div>
            <h2 className="mt-2 font-display text-3xl font-bold tracking-tight text-white sm:text-4xl">
              Systems, Backend &amp; AI Architecture
            </h2>
            <p className="mt-2 max-w-2xl text-sm text-slate-400">
              Inspect how low-level Rust primitives, encrypted storage, and
              dual-model AI orchestration compose across the Cobalt ecosystem.
            </p>
          </div>
          <div className="inline-flex items-center gap-2 font-mono text-xs text-slate-500">
            <Layers className="h-3.5 w-3.5 text-blue-400" />
            <span>Select a layer to inspect invariants</span>
          </div>
        </div>
      </RevealBlock>

      <div className="mt-10 grid gap-6 lg:grid-cols-12">
        {/* Layer Selector */}
        <div className="grid min-w-0 grid-cols-1 gap-2.5 sm:grid-cols-3 lg:col-span-4 lg:grid-cols-1 lg:gap-3">
          {ARCHITECTURE_LAYERS.map((layer) => {
            const Icon = LAYER_ICONS[layer.id];
            const isSelected = layer.id === activeLayer.id;
            return (
              <button
                key={layer.id}
                type="button"
                onClick={() => setActiveId(layer.id)}
                className={`relative w-full rounded-xl border p-4 text-left transition-all cursor-pointer ${
                  isSelected
                    ? "border-blue-500/45 bg-blue-500/[0.09]"
                    : "border-white/[0.08] bg-[#0B0D14]/80 hover:border-white/20"
                }`}
              >
                <div className="flex items-center justify-between">
                  <span className="font-mono text-xs font-semibold text-blue-400">
                    {layer.index}
                  </span>
                  <Icon
                    className={`h-4 w-4 ${
                      isSelected ? "text-blue-400" : "text-slate-500"
                    }`}
                  />
                </div>
                <div className="mt-2 font-display text-base font-bold text-white">
                  {layer.label}
                </div>
                <div className="mt-1 text-xs text-slate-400 line-clamp-2">
                  {layer.title}
                </div>
              </button>
            );
          })}
        </div>

        {/* Layer Detail Inspector */}
        <div className="min-w-0 lg:col-span-8">
          <PrecisionCard className="h-full p-6 sm:p-8">
            <AnimatePresence mode="wait">
              <motion.div
                key={activeLayer.id}
                initial={{ opacity: 0, y: 8 }}
                animate={{ opacity: 1, y: 0 }}
                exit={{ opacity: 0, y: -8 }}
                transition={{ duration: 0.22 }}
                className="flex h-full flex-col justify-between space-y-6"
              >
                <div>
                  <div className="flex flex-wrap items-center justify-between gap-3 border-b border-white/[0.07] pb-4">
                    <div>
                      <span className="font-mono text-xs text-blue-400">
                        {activeLayer.index} · {activeLayer.label.toUpperCase()}
                      </span>
                      <h3 className="mt-1 font-display text-2xl font-bold text-white">
                        {activeLayer.title}
                      </h3>
                    </div>
                  </div>

                  <p className="mt-4 text-sm leading-relaxed text-slate-300">
                    {activeLayer.summary}
                  </p>

                  {/* Execution Flow */}
                  <div className="mt-5 flex flex-wrap items-center gap-2 rounded-xl border border-white/[0.06] bg-black/40 p-3.5 font-mono text-xs">
                    {activeLayer.flow.map((step, idx) => (
                      <React.Fragment key={step}>
                        <span className="rounded-md border border-blue-500/25 bg-blue-500/10 px-2.5 py-1 text-blue-200">
                          {step}
                        </span>
                        {idx < activeLayer.flow.length - 1 && (
                          <ArrowRight className="h-3.5 w-3.5 text-slate-600" />
                        )}
                      </React.Fragment>
                    ))}
                  </div>

                  {/* Invariants */}
                  <div className="mt-5 space-y-2">
                    <div className="font-mono text-[11px] uppercase tracking-wider text-slate-500">
                      Architectural Invariants
                    </div>
                    {activeLayer.invariants.map((inv) => (
                      <div
                        key={inv}
                        className="flex items-start gap-2 text-xs text-slate-300"
                      >
                        <CheckCircle2 className="mt-0.5 h-3.5 w-3.5 shrink-0 text-emerald-400" />
                        <span>{inv}</span>
                      </div>
                    ))}
                  </div>
                </div>

                {/* Linked Built-From-Source Crates */}
                <div className="border-t border-white/[0.07] pt-5">
                  <div className="mb-3 font-mono text-[11px] uppercase tracking-wider text-slate-500">
                    Built-From-Source Components
                  </div>
                  <div className="grid gap-2.5 sm:grid-cols-2">
                    {activeLayer.components.map((comp) => (
                      <a
                        key={comp.name}
                        href={comp.repoUrl}
                        target="_blank"
                        rel="noreferrer"
                        className="group/comp flex min-w-0 items-center justify-between rounded-lg border border-white/[0.07] bg-[#0D1018] px-3.5 py-2.5 transition-colors hover:border-blue-500/40"
                      >
                        <div className="min-w-0 flex-1 pr-2">
                          <div className="truncate font-mono text-xs font-semibold text-white group-hover/comp:text-blue-300">
                            {comp.name}
                          </div>
                          <div className="truncate text-[11px] text-slate-400">
                            {comp.role}
                          </div>
                        </div>
                        <ArrowUpRight className="h-3.5 w-3.5 shrink-0 text-slate-500 group-hover/comp:text-blue-400" />
                      </a>
                    ))}
                  </div>
                </div>
              </motion.div>
            </AnimatePresence>
          </PrecisionCard>
        </div>
      </div>
    </section>
  );
};
