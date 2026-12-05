import { useState } from "react";
import { AnimatePresence, motion } from "framer-motion";
import { Navbar, type SiteMode } from "./components/Navbar";
import { PortfolioView } from "./components/PortfolioView";
import { CobaltPlatformView } from "./components/CobaltPlatformView";
import { DEVELOPER_PROFILE } from "./data/portfolioData";

export function App() {
  const [mode, setMode] = useState<SiteMode>("portfolio");

  return (
    <div className="relative min-h-screen overflow-x-hidden bg-[#06070A] text-[#F3F5F9]">
      {/* Subtle architectural grid & top radial vignette */}
      <div
        aria-hidden
        className="pointer-events-none fixed inset-0 bg-architectural-grid opacity-70"
      />
      <div
        aria-hidden
        className="pointer-events-none fixed inset-0"
        style={{
          background:
            mode === "portfolio"
              ? "radial-gradient(ellipse 70% 45% at 50% -10%, rgba(37,99,235,0.14), transparent 70%)"
              : "radial-gradient(ellipse 70% 45% at 50% -10%, rgba(34,211,238,0.14), transparent 70%)",
        }}
      />

      <Navbar mode={mode} onModeChange={setMode} />

      <main className="relative z-10">
        <AnimatePresence mode="wait">
          {mode === "portfolio" ? (
            <motion.div
              key="portfolio"
              initial={{ opacity: 0, y: 8 }}
              animate={{ opacity: 1, y: 0 }}
              exit={{ opacity: 0, y: -8 }}
              transition={{ duration: 0.25 }}
            >
              <PortfolioView
                onOpenCobaltPlatform={() => {
                  setMode("cobalt");
                  window.scrollTo({ top: 0, behavior: "smooth" });
                }}
              />
            </motion.div>
          ) : (
            <motion.div
              key="cobalt"
              initial={{ opacity: 0, y: 8 }}
              animate={{ opacity: 1, y: 0 }}
              exit={{ opacity: 0, y: -8 }}
              transition={{ duration: 0.25 }}
            >
              <CobaltPlatformView
                onBackToPortfolio={() => {
                  setMode("portfolio");
                  window.scrollTo({ top: 0, behavior: "smooth" });
                }}
              />
            </motion.div>
          )}
        </AnimatePresence>
      </main>

      <footer className="relative z-10 border-t border-white/[0.07] bg-[#06070A]/90 py-8">
        <div className="mx-auto flex max-w-7xl flex-col items-center justify-between gap-4 px-4 text-xs text-slate-500 sm:flex-row sm:px-6 lg:px-8">
          <div className="font-mono">
            © {new Date().getFullYear()} {DEVELOPER_PROFILE.name} · Cobalt Labs
          </div>
          <div className="font-mono text-slate-500">
            Migrated from Flutter → TypeScript (.tsx) + React + Framer Motion
          </div>
        </div>
      </footer>
    </div>
  );
}

export default App;
