import { useEffect, useRef } from 'react';
import { MotionConfig } from 'framer-motion';
import Lenis from 'lenis';
import { ScrollProgress } from './components/ScrollProgress';
import { ScrollMotionBlur } from './components/ScrollMotionBlur';
import { Hero } from './components/Hero';
import { EditorialStatement } from './components/EditorialStatement';
import { OrbitalShowcase } from './components/OrbitalShowcase';
import { ResourceSection } from './components/ResourceSection';
import { LightingLab } from './components/LightingLab';
import { DownloadFooter } from './components/DownloadFooter';

export function App() {
  const velocityRef = useRef(0);

  useEffect(() => {
    const reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    if (reduced) return;

    const lenis = new Lenis({
      lerp: 0.1,
      smoothWheel: true,
      touchMultiplier: 1.1,
    });

    lenis.on('scroll', (e: { velocity: number }) => {
      velocityRef.current = e.velocity;
    });

    let rafId = 0;
    function raf(time: number) {
      lenis.raf(time);
      rafId = requestAnimationFrame(raf);
    }
    rafId = requestAnimationFrame(raf);

    return () => {
      cancelAnimationFrame(rafId);
      lenis.destroy();
    };
  }, []);

  return (
    <MotionConfig reducedMotion="user">
      <div className="relative min-h-screen bg-[#050507] text-[#F5F6F8]">
        {/* Global fixed subtle HUD grid + frosted vertical light columns */}
        <div
          aria-hidden="true"
          className="hud-atmosphere pointer-events-none fixed inset-0 z-0 opacity-90"
        />
        <ScrollMotionBlur velocityRef={velocityRef} />
        <ScrollProgress />
        <main className="relative z-10">
          <Hero />
          <EditorialStatement />
          <OrbitalShowcase />
          <ResourceSection />
          <LightingLab />
        </main>
        <div className="relative z-10">
          <DownloadFooter />
        </div>
      </div>
    </MotionConfig>
  );
}
export default App;
