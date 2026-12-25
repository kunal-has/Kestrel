import { useEffect, useRef, useState } from 'react';

const GLYPHS = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789/_-+';

interface ScrambleTextProps {
  text: string;
  className?: string;
}

/** Lightweight hover text-decode animation inspired by terminal portfolios. */
export function ScrambleText({ text, className = '' }: ScrambleTextProps) {
  const [display, setDisplay] = useState(text);
  const frameRef = useRef<number | null>(null);

  useEffect(() => {
    setDisplay(text);
    return () => {
      if (frameRef.current !== null) cancelAnimationFrame(frameRef.current);
    };
  }, [text]);

  function trigger() {
    if (window.matchMedia('(prefers-reduced-motion: reduce)').matches) return;
    if (frameRef.current !== null) cancelAnimationFrame(frameRef.current);

    let step = 0;
    const total = text.length * 2 + 4;

    function tick() {
      step += 1;
      const resolved = Math.floor(step / 2);
      const next = text
        .split('')
        .map((ch, idx) => {
          if (ch === ' ' || ch === '·' || ch === '/') return ch;
          if (idx < resolved) return ch;
          return GLYPHS[Math.floor(Math.random() * GLYPHS.length)];
        })
        .join('');
      setDisplay(next);
      if (step < total) {
        frameRef.current = requestAnimationFrame(tick);
      } else {
        setDisplay(text);
        frameRef.current = null;
      }
    }

    frameRef.current = requestAnimationFrame(tick);
  }

  return (
    <span onMouseEnter={trigger} className={className}>
      {display}
    </span>
  );
}
