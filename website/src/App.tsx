import { useEffect } from 'react';
import { MotionConfig } from 'framer-motion';
import Lenis from 'lenis';
import { CustomCursor } from './components/CustomCursor';
import { ScrollProgress } from './components/ScrollProgress';
import { Hero } from './components/Hero';
import { SeriesMarquee } from './components/SeriesMarquee';
import { EditorialManifesto } from './components/EditorialManifesto';
import { AppShowcase } from './components/AppShowcase';
import { EditorialGallery } from './components/EditorialGallery';
import { ResourceSection } from './components/ResourceSection';
import { LightingLab } from './components/LightingLab';
import { FanCurveDemo } from './components/FanCurveDemo';
import { SetupGuide } from './components/SetupGuide';
import { CompatibilityMatrix } from './components/CompatibilityMatrix';
import { ArchitectureFlow } from './components/ArchitectureFlow';
import { DownloadFooter } from './components/DownloadFooter';
import { KeyboardBar } from './components/KeyboardBar';

export function App() {
  useEffect(() => {
    const reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    if (reduced) return;

    const lenis = new Lenis({
      duration: 1.05,
      smoothWheel: true,
      touchMultiplier: 1.2,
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
      <div className="relative min-h-screen bg-[#060709] text-[#F2F4F8]">
        <CustomCursor />
        <ScrollProgress />
        <main>
          <Hero />
          <SeriesMarquee />
          <EditorialManifesto />
          <AppShowcase />
          <EditorialGallery />
          <ResourceSection />
          <LightingLab />
          <FanCurveDemo />
          <SetupGuide />
          <CompatibilityMatrix />
          <ArchitectureFlow />
        </main>
        <DownloadFooter />
        <KeyboardBar />
      </div>
    </MotionConfig>
  );
}
export default App;
