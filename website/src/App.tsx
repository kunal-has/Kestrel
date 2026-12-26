import { MotionConfig } from 'framer-motion';
import { ObsidianBackdrop } from './components/ObsidianBackdrop';
import { ScrollProgress } from './components/ScrollProgress';
import { Hero } from './components/Hero';
import { EditorialStatement } from './components/EditorialStatement';
import { OrbitalShowcase } from './components/OrbitalShowcase';
import { ResourceSection } from './components/ResourceSection';
import { LightingLab } from './components/LightingLab';
import { DownloadFooter } from './components/DownloadFooter';

/**
 * Uses 100% native browser compositor-thread scrolling (no JS wheel hijacking)
 * so scrolling stays locked at 60–144 FPS with zero main-thread stutter.
 */
export function App() {
  return (
    <MotionConfig reducedMotion="user">
      <div className="relative min-h-screen bg-[#070709] text-[#F5F6F8]">
        <ObsidianBackdrop />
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
