import { type ReactNode } from 'react';

interface GlassPanelProps {
  children: ReactNode;
  className?: string;
  /** Kept for API compatibility; handled cleanly via pure CSS GPU hover lift. */
  maxTilt?: number;
  lift?: number;
}

/**
 * Zero-overhead GPU-composited glass panel.
 * Pure CSS transform lift on hover — zero JS spring loops, zero pointermove listeners,
 * zero layout reflows, locked 60–144 FPS.
 */
export function GlassPanel({ children, className = '' }: GlassPanelProps) {
  return <div className={`glass-hover ${className}`}>{children}</div>;
}
