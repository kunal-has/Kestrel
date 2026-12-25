import { useEffect } from 'react';
import { MotionConfig } from 'framer-motion';
import Lenis from 'lenis';
import { ScrollProgress } from './components/ScrollProgress';
import { Hero } from './components/Hero';
import { EditorialStatement } from './components/EditorialStatement';
import { OrbitalShowcase } from './components/OrbitalShowcase';
import { ResourceSection } from './components/ResourceSection';
import { EditorialGallery } from './components/EditorialGallery';
import { LightingLab } from './components/LightingLab';
import { FanCurveDemo } from './components/FanCurveDemo';
import { SetupAndCompatibility } from './components/SetupAndCompatibility';
import { DownloadFooter } from './components/DownloadFooter';
import { KeyboardBar } from './components/KeyboardBar';

export function App() {
  useEffect(() => {
    const reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    if (reduced) return;

    const lenis = new Lenis({
      duration: 1.15,
      smoothWheel: true,
      touchMultiplier: 1.15,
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
      <div className="relative min-h-screen bg-[#050507] pb-9 text-[#F5F6F8]">
        <ScrollProgress />
        <main>
          <Hero />
          <EditorialStatement />
          <OrbitalShowcase />
          <ResourceSection />
          <EditorialGallery />
          <LightingLab />
          <FanCurveDemo />
          <SetupAndCompatibility />
        </main>
        <DownloadFooter />
        <KeyboardBar />
      </div>
    </MotionConfig>
  );
}
export default App;
