import { MotionConfig } from 'framer-motion';
import { CursorGlow } from './components/CursorGlow';
import { Navbar } from './components/Navbar';
import { Hero } from './components/Hero';
import { IntroBanner } from './components/IntroBanner';
import { Architecture } from './components/Architecture';
import { AppShowcase } from './components/AppShowcase';
import { LightingPreview } from './components/LightingPreview';
import { Features } from './components/Features';
import { Support } from './components/Support';
import { Footer } from './components/Footer';

export function App() {
  return (
    <MotionConfig reducedMotion="user">
      <div className="relative min-h-screen bg-[#121211] text-[#EAE6DC]">
        <div
          aria-hidden="true"
          className="film-grain pointer-events-none fixed inset-0 z-30"
        />

        <CursorGlow />

        <Navbar />

        <main className="relative z-10">
          <Hero />
          <IntroBanner />
          <Architecture />
          <AppShowcase />
          <LightingPreview />
          <Features />
          <Support />
        </main>

        <div className="relative z-10">
          <Footer />
        </div>
      </div>
    </MotionConfig>
  );
}

export default App;
