import React, { useState } from "react";
import { motion, AnimatePresence } from "framer-motion";
import {
  ArrowRight,
  ArrowUpRight,
  Check,
  Copy,
  GitFork,
  Github,
  Layers,
  Mail,
  Send,
  Shield,
  Star,
  Terminal,
} from "lucide-react";
import {
  CAPABILITIES,
  DEVELOPER_PROFILE,
  FORKED_REPOS,
  PROJECTS,
  type ProjectCategory,
} from "../data/portfolioData";
import {
  MagneticButton,
  PrecisionCard,
  RevealBlock,
  TelemetryPulse,
} from "./MotionPrimitives";
import { HeroTelemetry } from "./HeroTelemetry";
import { ArchitectureExplorer } from "./ArchitectureExplorer";

interface PortfolioViewProps {
  onOpenCobaltPlatform: () => void;
}

const CATEGORIES: ProjectCategory[] = [
  "All",
  "Systems & Rust",
  "AI & Cloud",
  "Apps & FFI",
];

export const PortfolioView: React.FC<PortfolioViewProps> = ({
  onOpenCobaltPlatform,
}) => {
  const [selectedCategory, setSelectedCategory] =
    useState<ProjectCategory>("All");
  const [copiedEmail, setCopiedEmail] = useState(false);

  const [name, setName] = useState("");
  const [email, setEmail] = useState("");
  const [message, setMessage] = useState("");
  const [submitting, setSubmitting] = useState(false);
  const [formStatus, setFormStatus] = useState<string | null>(null);

  const filteredProjects =
    selectedCategory === "All"
      ? PROJECTS
      : PROJECTS.filter((p) => p.category === selectedCategory);

  const handleCopyEmail = async () => {
    try {
      await navigator.clipboard.writeText(DEVELOPER_PROFILE.email);
      setCopiedEmail(true);
      setTimeout(() => setCopiedEmail(false), 2000);
    } catch {
      // Clipboard fallback ignored
    }
  };

  const handleContactSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    const trimmedName = name.trim();
    const trimmedEmail = email.trim();
    const trimmedMessage = message.trim();

    if (!trimmedName || !trimmedEmail || !trimmedMessage) {
      setFormStatus("Please fill in your name, email, and message.");
      return;
    }

    setSubmitting(true);
    setFormStatus(null);

    try {
      const res = await fetch("/api/contact", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          name: trimmedName,
          email: trimmedEmail,
          message: trimmedMessage,
        }),
      });

      if (res.status === 429) {
        const data = (await res.json()) as { error?: string };
        setFormStatus(
          data.error ?? "Rate limit reached. Please wait a minute and retry."
        );
        return;
      }

      if (res.ok) {
        const data = (await res.json()) as { deliveredViaWebhook?: boolean };
        if (data.deliveredViaWebhook) {
          setFormStatus("Message delivered! I'll get back to you shortly.");
          setName("");
          setEmail("");
          setMessage("");
          return;
        }
      }
    } catch {
      // Local vite dev fallback (no /api Edge runtime)
    } finally {
      setSubmitting(false);
    }

    const subject = encodeURIComponent(`Portfolio Inquiry from ${trimmedName}`);
    const body = encodeURIComponent(
      `${trimmedMessage}\n\n---\nSender: ${trimmedName}\nEmail: ${trimmedEmail}`
    );
    window.location.href = `mailto:${DEVELOPER_PROFILE.email}?subject=${subject}&body=${body}`;
    setFormStatus("Opening your mail client...");
  };

  return (
    <div className="relative">
      {/* ── HERO ── */}
      <section className="relative mx-auto max-w-7xl px-4 pt-28 pb-20 sm:px-6 lg:px-8 lg:pt-36 lg:pb-28">
        <div className="grid items-center gap-10 lg:grid-cols-12 lg:gap-12">
          <div className="min-w-0 lg:col-span-7">
            <RevealBlock>
              <div className="mb-6 inline-flex items-center gap-2.5 rounded-full border border-emerald-500/25 bg-emerald-500/[0.08] px-3.5 py-1.5 text-xs font-medium text-emerald-300">
                <TelemetryPulse color="#10B981" />
                <span>Founder @ Cobalt Labs · Open to Systems &amp; AI Roles</span>
              </div>
            </RevealBlock>

            <RevealBlock delay={0.05}>
              <h1 className="font-display text-4xl font-bold tracking-tight text-white sm:text-5xl lg:text-6xl lg:leading-[1.06]">
                Ibrahim Haji.
                <span className="mt-1 block text-slate-400">
                  Forging the machinery beneath the machines.
                </span>
              </h1>
            </RevealBlock>

            <RevealBlock delay={0.1}>
              <p className="mt-6 max-w-2xl text-base leading-relaxed text-slate-400 sm:text-lg">
                {DEVELOPER_PROFILE.bio}
              </p>
            </RevealBlock>

            <RevealBlock delay={0.15}>
              <div className="mt-8 flex flex-wrap items-center gap-3.5">
                <MagneticButton
                  onClick={onOpenCobaltPlatform}
                  className="inline-flex items-center gap-2 rounded-xl bg-blue-600 px-5 py-3 text-sm font-semibold text-white shadow-[0_0_28px_rgba(37,99,235,0.35)] transition-all hover:bg-blue-500 cursor-pointer"
                >
                  <Shield className="h-4 w-4" />
                  <span>Explore CobaltDev Platform</span>
                  <ArrowRight className="h-4 w-4" />
                </MagneticButton>

                <MagneticButton
                  href={DEVELOPER_PROFILE.github}
                  target="_blank"
                  rel="noreferrer"
                  className="inline-flex items-center gap-2 rounded-xl border border-white/12 bg-white/[0.04] px-5 py-3 text-sm font-medium text-slate-200 transition-colors hover:border-white/25 hover:bg-white/[0.08]"
                >
                  <Github className="h-4 w-4" />
                  <span>github.com/ibrahim-3595</span>
                </MagneticButton>
              </div>
            </RevealBlock>

            {/* Compact Telemetry Stats */}
            <RevealBlock delay={0.2}>
              <div className="mt-12 grid grid-cols-2 gap-3 sm:grid-cols-4">
                {DEVELOPER_PROFILE.stats.map((stat) => (
                  <div
                    key={stat.label}
                    className="rounded-xl border border-white/[0.07] bg-[#0B0D14]/80 px-4 py-3"
                  >
                    <div className="font-display text-xl font-bold text-white">
                      {stat.value}
                    </div>
                    <div className="text-xs font-medium text-slate-300">
                      {stat.label}
                    </div>
                    <div className="mt-0.5 font-mono text-[10px] text-slate-500">
                      {stat.detail}
                    </div>
                  </div>
                ))}
              </div>
            </RevealBlock>
          </div>

          <div className="min-w-0 lg:col-span-5">
            <RevealBlock delay={0.12}>
              <HeroTelemetry />
            </RevealBlock>
          </div>
        </div>
      </section>

      {/* ── COBALTDEV SPOTLIGHT BANNER ── */}
      <section className="mx-auto max-w-7xl px-4 pb-20 sm:px-6 lg:px-8">
        <RevealBlock>
          <PrecisionCard
            onClick={onOpenCobaltPlatform}
            spotlightColor="rgba(34, 211, 238, 0.14)"
            className="p-6 sm:p-8"
          >
            <div className="flex flex-col justify-between gap-6 lg:flex-row lg:items-center">
              <div className="max-w-2xl">
                <div className="mb-2 flex items-center gap-2 font-mono text-xs text-cyan-400">
                  <span className="inline-block h-1.5 w-1.5 rounded-full bg-cyan-400" />
                  FLAGSHIP ECOSYSTEM · COBALT-LABS/COBALTDEV
                </div>
                <h2 className="font-display text-2xl font-bold text-white sm:text-3xl">
                  CobaltDev: Encrypted Cloud + Dual-Model AI Agent
                </h2>
                <p className="mt-2 text-sm leading-relaxed text-slate-400 sm:text-base">
                  A self-hosted private cloud running on raw Rust (Axum, SQLx,
                  object_store) paired with an interactive multi-model orchestrator
                  routing between my first-party Cobalt AI model and Kimi / Qwen
                  adapters.
                </p>
              </div>
              <div className="shrink-0">
                <span className="inline-flex items-center gap-2 rounded-xl border border-cyan-400/35 bg-cyan-500/10 px-5 py-3 text-sm font-semibold text-cyan-200 transition-colors group-hover:bg-cyan-500/20">
                  <span>Open Product Site</span>
                  <ArrowRight className="h-4 w-4 transition-transform group-hover:translate-x-0.5" />
                </span>
              </div>
            </div>
          </PrecisionCard>
        </RevealBlock>
      </section>

      {/* ── SELECTED WORK ── */}
      <section
        id="work"
        className="mx-auto max-w-7xl border-t border-white/[0.07] px-4 py-20 sm:px-6 lg:px-8"
      >
        <RevealBlock>
          <div className="flex flex-col justify-between gap-6 md:flex-row md:items-end">
            <div>
              <div className="font-mono text-xs uppercase tracking-widest text-blue-400">
                Selected Engineering
              </div>
              <h2 className="mt-2 font-display text-3xl font-bold tracking-tight text-white sm:text-4xl">
                Systems, Runtimes &amp; Production Apps
              </h2>
            </div>

            {/* Category Filter Pills */}
            <div className="flex flex-wrap gap-1.5 rounded-xl border border-white/[0.08] bg-[#0B0D14] p-1">
              {CATEGORIES.map((category) => (
                <button
                  key={category}
                  type="button"
                  onClick={() => setSelectedCategory(category)}
                  className={`relative rounded-lg px-3 py-1.5 text-xs font-medium transition-colors cursor-pointer ${
                    selectedCategory === category
                      ? "text-white"
                      : "text-slate-400 hover:text-slate-200"
                  }`}
                >
                  {selectedCategory === category && (
                    <motion.span
                      layoutId="work-filter-pill"
                      transition={{ type: "spring", stiffness: 400, damping: 30 }}
                      className="absolute inset-0 rounded-lg bg-blue-600/25 border border-blue-500/40"
                    />
                  )}
                  <span className="relative z-10">{category}</span>
                </button>
              ))}
            </div>
          </div>
        </RevealBlock>

        <motion.div
          layout
          className="mt-10 grid gap-5 md:grid-cols-2"
        >
          <AnimatePresence mode="popLayout">
            {filteredProjects.map((project) => (
              <motion.div
                key={project.id}
                layout
                initial={{ opacity: 0, scale: 0.98 }}
                animate={{ opacity: 1, scale: 1 }}
                exit={{ opacity: 0, scale: 0.98 }}
                transition={{ duration: 0.25 }}
              >
                <PrecisionCard className="h-full p-6">
                  <div className="flex h-full flex-col justify-between">
                    <div>
                      <div className="flex flex-wrap items-center justify-between gap-2.5">
                        <div className="flex min-w-0 items-center gap-2">
                          <span className="font-mono text-xs font-semibold text-blue-400">
                            {project.index}
                          </span>
                          <span className="text-slate-700">/</span>
                          <span className="truncate font-mono text-[11px] uppercase tracking-wider text-slate-400">
                            {project.highlight}
                          </span>
                        </div>
                        <div className="flex items-center gap-2">
                          {project.stars !== undefined && (
                            <span className="inline-flex items-center gap-1 rounded-md border border-white/10 bg-white/[0.04] px-2 py-0.5 font-mono text-[11px] text-amber-300">
                              <Star className="h-3 w-3 fill-amber-300" />
                              {project.stars}
                            </span>
                          )}
                          <span className="rounded-md border border-blue-500/25 bg-blue-500/10 px-2 py-0.5 font-mono text-[10px] uppercase text-blue-300">
                            {project.status}
                          </span>
                        </div>
                      </div>

                      <h3 className="mt-4 font-display text-xl font-bold text-white">
                        {project.title}
                      </h3>
                      <p className="mt-1 text-xs font-medium text-blue-300/90">
                        {project.tagline}
                      </p>
                      <p className="mt-3 text-sm leading-relaxed text-slate-400">
                        {project.description}
                      </p>
                    </div>

                    <div className="mt-6 space-y-4">
                      {/* Architectural Metrics */}
                      <div className="grid grid-cols-2 gap-2 rounded-lg border border-white/[0.06] bg-black/30 p-3">
                        {project.metrics.map((m) => (
                          <div key={m.label} className="min-w-0">
                            <div className="font-mono text-[10px] uppercase text-slate-500">
                              {m.label}
                            </div>
                            <div className="break-words font-mono text-xs font-medium text-slate-200">
                              {m.value}
                            </div>
                          </div>
                        ))}
                      </div>

                      {/* Stack & Link */}
                      <div className="flex flex-wrap items-center justify-between gap-3 pt-1">
                        <div className="flex flex-wrap gap-1.5">
                          {project.stack.slice(0, 4).map((tech) => (
                            <span
                              key={tech}
                              className="rounded-md border border-white/[0.08] bg-white/[0.03] px-2 py-0.5 font-mono text-[11px] text-slate-300"
                            >
                              {tech}
                            </span>
                          ))}
                        </div>
                        <a
                          href={project.url}
                          target="_blank"
                          rel="noreferrer"
                          className="inline-flex shrink-0 items-center gap-1 text-xs font-semibold text-blue-400 transition-colors hover:text-blue-300"
                        >
                          <span>Source</span>
                          <ArrowUpRight className="h-3.5 w-3.5" />
                        </a>
                      </div>
                    </div>
                  </div>
                </PrecisionCard>
              </motion.div>
            ))}
          </AnimatePresence>
        </motion.div>
      </section>

      {/* ── INTERACTIVE ARCHITECTURE ── */}
      <ArchitectureExplorer />

      {/* ── CAPABILITIES ── */}
      <section
        id="capabilities"
        className="mx-auto max-w-7xl border-t border-white/[0.07] px-4 py-20 sm:px-6 lg:px-8"
      >
        <RevealBlock>
          <div className="font-mono text-xs uppercase tracking-widest text-blue-400">
            Core Architecture
          </div>
          <h2 className="mt-2 font-display text-3xl font-bold tracking-tight text-white sm:text-4xl">
            Full-Stack Depth: Kernel to Client
          </h2>
        </RevealBlock>

        <div className="mt-10 grid gap-5 sm:grid-cols-2 lg:grid-cols-4">
          {CAPABILITIES.map((cap, idx) => (
            <RevealBlock key={cap.code} delay={idx * 0.05}>
              <PrecisionCard className="h-full p-5">
                <div className="font-mono text-[11px] font-semibold text-blue-400">
                  {cap.code}
                </div>
                <h3 className="mt-3 font-display text-lg font-bold text-white">
                  {cap.title}
                </h3>
                <p className="mt-2 text-sm leading-relaxed text-slate-400">
                  {cap.description}
                </p>
                <div className="mt-4 flex flex-wrap gap-1.5">
                  {cap.tags.map((tag) => (
                    <span
                      key={tag}
                      className="rounded border border-white/[0.08] bg-white/[0.03] px-2 py-0.5 font-mono text-[10px] text-slate-300"
                    >
                      {tag}
                    </span>
                  ))}
                </div>
              </PrecisionCard>
            </RevealBlock>
          ))}
        </div>
      </section>

      {/* ── JOURNEY ── */}
      <section
        id="journey"
        className="mx-auto max-w-7xl border-t border-white/[0.07] px-4 py-20 sm:px-6 lg:px-8"
      >
        <RevealBlock>
          <PrecisionCard className="p-6 sm:p-10">
            <div className="grid gap-8 lg:grid-cols-12">
              <div className="lg:col-span-5">
                <div className="font-mono text-xs uppercase tracking-widest text-blue-400">
                  Engineering Journey
                </div>
                <h2 className="mt-2 font-display text-3xl font-bold text-white">
                  7+ Years From Mobile UI to Raw Rust Systems
                </h2>
                <p className="mt-3 text-sm text-slate-400">
                  Based in {DEVELOPER_PROFILE.location}. Founder of{" "}
                  <a
                    href={DEVELOPER_PROFILE.cobaltOrg}
                    target="_blank"
                    rel="noreferrer"
                    className="text-blue-400 hover:underline"
                  >
                    Cobalt Labs
                  </a>
                  .
                </p>
              </div>
              <div className="space-y-4 text-sm leading-relaxed text-slate-300 lg:col-span-7 sm:text-base">
                <p>
                  What began 7+ years ago building cross-platform mobile
                  applications evolved into a deep focus on systems engineering,
                  cryptography, and AI infrastructure. Today, I pair clean
                  TypeScript and Flutter interfaces with memory-safe Rust cores.
                </p>
                <p>
                  Across <span className="text-white font-medium">Cobalt Labs</span>{" "}
                  and my personal open-source work, I build foundational tools from
                  scratch—including a zero-dependency deterministic simulator &amp;
                  time-travel debugger, an HNSW vector database, a custom async
                  runtime &amp; bump arena allocator, and{" "}
                  <span className="text-white font-medium">Cobalt Cloud</span>, an
                  encrypted private cloud with a dual-model AI agent.
                </p>
              </div>
            </div>
          </PrecisionCard>
        </RevealBlock>
      </section>

      {/* ── CONTACT ── */}
      <section
        id="contact"
        className="mx-auto max-w-7xl border-t border-white/[0.07] px-4 py-20 sm:px-6 lg:px-8"
      >
        <div className="grid gap-10 lg:grid-cols-12">
          <div className="min-w-0 lg:col-span-5">
            <RevealBlock>
              <div className="font-mono text-xs uppercase tracking-widest text-blue-400">
                Get In Touch
              </div>
              <h2 className="mt-2 font-display text-3xl font-bold text-white sm:text-4xl">
                Let&apos;s build something durable.
              </h2>
              <p className="mt-4 text-sm leading-relaxed text-slate-400 sm:text-base">
                Open to systems engineering, Rust/AI infrastructure, and
                full-stack roles—as well as technical collaborations around
                Cobalt Labs.
              </p>

              <div className="mt-6 space-y-3">
                <button
                  type="button"
                  onClick={handleCopyEmail}
                  className="flex w-full items-center justify-between gap-2 rounded-xl border border-white/[0.08] bg-[#0B0D14] px-4 py-3 text-left text-sm transition-colors hover:border-blue-500/40 cursor-pointer"
                >
                  <span className="flex min-w-0 items-center gap-2.5 text-slate-200">
                    <Mail className="h-4 w-4 shrink-0 text-blue-400" />
                    <span className="truncate font-mono text-xs sm:text-sm">
                      {DEVELOPER_PROFILE.email}
                    </span>
                  </span>
                  <span className="inline-flex shrink-0 items-center gap-1 font-mono text-xs text-slate-400">
                    {copiedEmail ? (
                      <>
                        <Check className="h-3.5 w-3.5 text-emerald-400" />
                        <span className="text-emerald-400">Copied</span>
                      </>
                    ) : (
                      <>
                        <Copy className="h-3.5 w-3.5" />
                        <span>Copy</span>
                      </>
                    )}
                  </span>
                </button>

                <div className="flex flex-wrap gap-2.5 pt-2">
                  <a
                    href={DEVELOPER_PROFILE.github}
                    target="_blank"
                    rel="noreferrer"
                    className="inline-flex items-center gap-1.5 rounded-lg border border-white/10 bg-white/[0.03] px-3.5 py-2 text-xs font-medium text-slate-300 hover:border-blue-500/40 hover:text-white"
                  >
                    <Github className="h-3.5 w-3.5" />
                    GitHub
                  </a>
                  <a
                    href={DEVELOPER_PROFILE.cobaltOrg}
                    target="_blank"
                    rel="noreferrer"
                    className="inline-flex items-center gap-1.5 rounded-lg border border-white/10 bg-white/[0.03] px-3.5 py-2 text-xs font-medium text-slate-300 hover:border-blue-500/40 hover:text-white"
                  >
                    <Layers className="h-3.5 w-3.5" />
                    Cobalt Labs
                  </a>
                  <a
                    href={DEVELOPER_PROFILE.twitter}
                    target="_blank"
                    rel="noreferrer"
                    className="inline-flex items-center gap-1.5 rounded-lg border border-white/10 bg-white/[0.03] px-3.5 py-2 text-xs font-medium text-slate-300 hover:border-blue-500/40 hover:text-white"
                  >
                    <Terminal className="h-3.5 w-3.5" />
                    @ibrahim_3595
                  </a>
                </div>
              </div>
            </RevealBlock>
          </div>

          <div className="min-w-0 lg:col-span-7">
            <RevealBlock delay={0.08}>
              <PrecisionCard className="p-6 sm:p-8">
                <form onSubmit={handleContactSubmit} className="space-y-4">
                  <div className="grid gap-4 sm:grid-cols-2">
                    <div>
                      <label className="mb-1.5 block font-mono text-xs text-slate-400">
                        Name
                      </label>
                      <input
                        type="text"
                        value={name}
                        onChange={(e) => setName(e.target.value)}
                        placeholder="Jane Doe"
                        className="w-full rounded-lg border border-white/10 bg-black/40 px-3.5 py-2.5 text-sm text-white placeholder-slate-600 outline-none transition-colors focus:border-blue-500"
                      />
                    </div>
                    <div>
                      <label className="mb-1.5 block font-mono text-xs text-slate-400">
                        Email
                      </label>
                      <input
                        type="email"
                        value={email}
                        onChange={(e) => setEmail(e.target.value)}
                        placeholder="jane@company.com"
                        className="w-full rounded-lg border border-white/10 bg-black/40 px-3.5 py-2.5 text-sm text-white placeholder-slate-600 outline-none transition-colors focus:border-blue-500"
                      />
                    </div>
                  </div>
                  <div>
                    <label className="mb-1.5 block font-mono text-xs text-slate-400">
                      Message
                    </label>
                    <textarea
                      rows={4}
                      value={message}
                      onChange={(e) => setMessage(e.target.value)}
                      placeholder="Tell me about the role, system, or project..."
                      className="w-full rounded-lg border border-white/10 bg-black/40 px-3.5 py-2.5 text-sm text-white placeholder-slate-600 outline-none transition-colors focus:border-blue-500"
                    />
                  </div>
                  {formStatus && (
                    <p className="font-mono text-xs text-blue-300">{formStatus}</p>
                  )}
                  <button
                    type="submit"
                    disabled={submitting}
                    className="inline-flex items-center gap-2 rounded-xl bg-blue-600 px-5 py-2.5 text-sm font-semibold text-white transition-colors hover:bg-blue-500 disabled:opacity-60 cursor-pointer"
                  >
                    <Send className="h-4 w-4" />
                    <span>{submitting ? "Sending..." : "Send Message"}</span>
                  </button>
                </form>
              </PrecisionCard>
            </RevealBlock>
          </div>
        </div>
      </section>

      {/* ── FORKED REPOSITORIES (BOTTOM) ── */}
      <section
        id="forks"
        className="mx-auto max-w-7xl border-t border-white/[0.06] px-4 py-14 sm:px-6 lg:px-8"
      >
        <RevealBlock>
          <div className="flex flex-col justify-between gap-2 sm:flex-row sm:items-center">
            <div className="flex items-center gap-2 font-mono text-xs uppercase tracking-widest text-slate-500">
              <GitFork className="h-3.5 w-3.5" />
              <span>Forked Repositories &amp; Upstream References</span>
            </div>
            <span className="font-mono text-[11px] text-slate-600">
              Separated from built-from-source flagship work
            </span>
          </div>

          <div className="mt-5 grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
            {FORKED_REPOS.map((fork) => (
              <a
                key={fork.name}
                href={fork.url}
                target="_blank"
                rel="noreferrer"
                className="group flex items-start justify-between gap-3 rounded-xl border border-white/[0.06] bg-[#080A10]/80 p-4 transition-colors hover:border-white/20"
              >
                <div className="min-w-0">
                  <div className="flex items-center gap-2">
                    <span className="truncate font-mono text-xs font-medium text-slate-300 group-hover:text-white">
                      {fork.name}
                    </span>
                  </div>
                  <p className="mt-1 text-xs text-slate-500 line-clamp-2">
                    {fork.description}
                  </p>
                  <span className="mt-2 inline-block rounded border border-white/[0.07] bg-white/[0.02] px-2 py-0.5 font-mono text-[10px] text-slate-500">
                    {fork.tag}
                  </span>
                </div>
                <ArrowUpRight className="mt-0.5 h-3.5 w-3.5 shrink-0 text-slate-600 group-hover:text-slate-300" />
              </a>
            ))}
          </div>
        </RevealBlock>
      </section>
    </div>
  );
};
