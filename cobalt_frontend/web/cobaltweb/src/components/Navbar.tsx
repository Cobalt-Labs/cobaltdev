import React, { useEffect, useState } from "react";
import { motion, AnimatePresence } from "framer-motion";
import { ArrowUpRight, Menu, X, Terminal, Shield } from "lucide-react";
import { DEVELOPER_PROFILE } from "../data/portfolioData";

export type SiteMode = "portfolio" | "cobalt";

interface NavbarProps {
  mode: SiteMode;
  onModeChange: (mode: SiteMode) => void;
}

export const Navbar: React.FC<NavbarProps> = ({ mode, onModeChange }) => {
  const [scrolled, setScrolled] = useState(false);
  const [mobileOpen, setMobileOpen] = useState(false);

  useEffect(() => {
    const onScroll = () => setScrolled(window.scrollY > 20);
    window.addEventListener("scroll", onScroll, { passive: true });
    return () => window.removeEventListener("scroll", onScroll);
  }, []);

  const links =
    mode === "portfolio"
      ? [
          { label: "Work", href: "#work" },
          { label: "Architecture", href: "#architecture" },
          { label: "Capabilities", href: "#capabilities" },
          { label: "Contact", href: "#contact" },
        ]
      : [
          { label: "Architecture", href: "#cobalt-arch" },
          { label: "Dual-Model Agent", href: "#cobalt-agent" },
          { label: "Security", href: "#cobalt-security" },
          { label: "Roadmap", href: "#cobalt-roadmap" },
        ];

  const scrollTo = (href: string) => {
    setMobileOpen(false);
    const id = href.replace("#", "");
    const el = document.getElementById(id);
    if (el) {
      el.scrollIntoView({ behavior: "smooth", block: "start" });
    }
  };

  return (
    <header
      className={`fixed inset-x-0 top-0 z-50 transition-all duration-300 ${
        scrolled
          ? "border-b border-white/[0.08] bg-[#06070A]/85 backdrop-blur-xl shadow-[0_8px_32px_rgba(0,0,0,0.45)]"
          : "border-b border-white/[0.04] bg-[#06070A]/60 backdrop-blur-md"
      }`}
    >
      <div className="mx-auto flex max-w-7xl items-center justify-between px-4 py-3 sm:px-6 lg:px-8">
        {/* Brand */}
        <button
          type="button"
          onClick={() => {
            onModeChange("portfolio");
            window.scrollTo({ top: 0, behavior: "smooth" });
          }}
          className="flex min-w-0 items-center gap-2.5 text-left group cursor-pointer sm:gap-3"
        >
          <div className="relative flex h-9 w-9 shrink-0 items-center justify-center overflow-hidden rounded-lg border border-white/10 bg-[#0D101A] p-1 transition-colors group-hover:border-blue-500/40">
            <img
              src="/cobalt_logo.png"
              alt="Cobalt Labs"
              className="h-full w-full object-contain"
            />
          </div>
          <div className="min-w-0 leading-tight">
            <div className="truncate font-display text-sm font-semibold tracking-tight text-white">
              {mode === "portfolio" ? DEVELOPER_PROFILE.name : "CobaltDev"}
            </div>
            <div className="truncate font-mono text-[11px] text-slate-400">
              {mode === "portfolio" ? "@ibrahim-3595" : "Cobalt Labs · Cloud & AI"}
            </div>
          </div>
        </button>

        {/* Center Mode Switcher */}
        <div className="hidden md:flex items-center rounded-full border border-white/[0.08] bg-[#0B0D14] p-1">
          <button
            type="button"
            onClick={() => {
              onModeChange("portfolio");
              window.scrollTo({ top: 0, behavior: "smooth" });
            }}
            className={`relative flex items-center gap-1.5 rounded-full px-3.5 py-1.5 text-xs font-medium transition-colors cursor-pointer ${
              mode === "portfolio" ? "text-white" : "text-slate-400 hover:text-slate-200"
            }`}
          >
            {mode === "portfolio" && (
              <motion.span
                layoutId="nav-mode-pill"
                transition={{ type: "spring", stiffness: 380, damping: 30 }}
                className="absolute inset-0 rounded-full bg-blue-600/25 border border-blue-500/40"
              />
            )}
            <Terminal className="relative z-10 h-3.5 w-3.5 text-blue-400" />
            <span className="relative z-10">Portfolio</span>
          </button>

          <button
            type="button"
            onClick={() => {
              onModeChange("cobalt");
              window.scrollTo({ top: 0, behavior: "smooth" });
            }}
            className={`relative flex items-center gap-1.5 rounded-full px-3.5 py-1.5 text-xs font-medium transition-colors cursor-pointer ${
              mode === "cobalt" ? "text-white" : "text-slate-400 hover:text-slate-200"
            }`}
          >
            {mode === "cobalt" && (
              <motion.span
                layoutId="nav-mode-pill"
                transition={{ type: "spring", stiffness: 380, damping: 30 }}
                className="absolute inset-0 rounded-full bg-cyan-500/20 border border-cyan-400/40"
              />
            )}
            <Shield className="relative z-10 h-3.5 w-3.5 text-cyan-400" />
            <span className="relative z-10">CobaltDev Platform</span>
          </button>
        </div>

        {/* Desktop Links + CTA */}
        <div className="hidden lg:flex items-center gap-6">
          <nav className="flex items-center gap-5">
            {links.map((link) => (
              <button
                key={link.href}
                type="button"
                onClick={() => scrollTo(link.href)}
                className="text-xs font-medium text-slate-400 transition-colors hover:text-white cursor-pointer"
              >
                {link.label}
              </button>
            ))}
          </nav>

          <a
            href={mode === "portfolio" ? DEVELOPER_PROFILE.github : DEVELOPER_PROFILE.cobaltRepo}
            target="_blank"
            rel="noreferrer"
            className="inline-flex items-center gap-1.5 rounded-lg border border-white/10 bg-white/[0.04] px-3.5 py-1.5 text-xs font-medium text-slate-200 transition-all hover:border-blue-500/40 hover:bg-blue-500/10 hover:text-white"
          >
            <span>GitHub</span>
            <ArrowUpRight className="h-3.5 w-3.5 text-slate-400" />
          </a>
        </div>

        {/* Mobile menu button */}
        <button
          type="button"
          onClick={() => setMobileOpen((v) => !v)}
          aria-label="Toggle navigation"
          className="inline-flex h-9 w-9 items-center justify-center rounded-lg border border-white/10 bg-white/[0.03] text-slate-300 lg:hidden cursor-pointer"
        >
          {mobileOpen ? <X className="h-4 w-4" /> : <Menu className="h-4 w-4" />}
        </button>
      </div>

      {/* Mobile Drawer */}
      <AnimatePresence>
        {mobileOpen && (
          <motion.div
            initial={{ opacity: 0, height: 0 }}
            animate={{ opacity: 1, height: "auto" }}
            exit={{ opacity: 0, height: 0 }}
            transition={{ duration: 0.22 }}
            className="overflow-hidden border-t border-white/[0.06] bg-[#080A10] lg:hidden"
          >
            <div className="space-y-4 px-4 py-4">
              <div className="grid grid-cols-2 gap-2">
                <button
                  type="button"
                  onClick={() => {
                    onModeChange("portfolio");
                    setMobileOpen(false);
                  }}
                  className={`rounded-lg border px-3 py-2 text-xs font-medium transition-colors ${
                    mode === "portfolio"
                      ? "border-blue-500/40 bg-blue-500/15 text-white"
                      : "border-white/10 text-slate-400"
                  }`}
                >
                  Portfolio
                </button>
                <button
                  type="button"
                  onClick={() => {
                    onModeChange("cobalt");
                    setMobileOpen(false);
                  }}
                  className={`rounded-lg border px-3 py-2 text-xs font-medium transition-colors ${
                    mode === "cobalt"
                      ? "border-cyan-400/40 bg-cyan-500/15 text-white"
                      : "border-white/10 text-slate-400"
                  }`}
                >
                  CobaltDev
                </button>
              </div>

              <div className="flex flex-col gap-1">
                {links.map((link) => (
                  <button
                    key={link.href}
                    type="button"
                    onClick={() => scrollTo(link.href)}
                    className="rounded-lg px-3 py-2 text-left text-sm text-slate-300 hover:bg-white/[0.04]"
                  >
                    {link.label}
                  </button>
                ))}
                <a
                  href={mode === "portfolio" ? DEVELOPER_PROFILE.github : DEVELOPER_PROFILE.cobaltRepo}
                  target="_blank"
                  rel="noreferrer"
                  onClick={() => setMobileOpen(false)}
                  className="mt-1 flex items-center justify-between rounded-lg border border-white/10 bg-white/[0.03] px-3 py-2 text-sm font-medium text-slate-200 hover:border-blue-500/40"
                >
                  <span>GitHub</span>
                  <ArrowUpRight className="h-4 w-4 text-slate-400" />
                </a>
              </div>
            </div>
          </motion.div>
        )}
      </AnimatePresence>
    </header>
  );
};
