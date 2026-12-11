import type { VoiceState } from '../app/api';

const icons: Record<string, string> = {
  today: 'M3 5h18v16H3zM7 3v5m10-5v5M3 10h18m-13 5h3',
  upcoming: 'M3 5h18v16H3zM7 3v5m10-5v5M3 10h18m0 4h-4m-2-2 2 2-2 2',
  all: 'M8 6h13M8 12h13M8 18h13M3 6h1m-1 6h1m-1 6h1',
  completed: 'M22 11v1a10 10 0 1 1-5.9-9.1M22 4 12 14l-3-3',
  activity: 'M2 12h4l3-7 4 14 3-7h6',
  settings: 'M9 3h6l1 3 3 1v5l-3 1-1 3H9l-1-3-3-1V7l3-1z M12 7a3 3 0 1 0 0 6 3 3 0 0 0 0-6Z',
  search: 'M15 15l5 5M17 10a7 7 0 1 1-14 0 7 7 0 0 1 14 0Z',
  plus: 'M12 5v14M5 12h14',
  close: 'm6 6 12 12M18 6 6 18',
  check: 'm5 12 4 4L19 6',
  clock: 'M12 7v5l3 2M22 12a10 10 0 1 1-20 0 10 10 0 0 1 20 0Z',
  chevron: 'm9 6 6 6-6 6',
  collapse: 'M3 4h18v16H3zM9 4v16m7-12-3 4 3 4',
  sound: 'M3 9v6h4l5 4V5L7 9H3m12 0a4 4 0 0 1 0 6m2-8a7 7 0 0 1 0 10',
  mic: 'M9 5a3 3 0 0 1 6 0v6a3 3 0 0 1-6 0zM5 10v1a7 7 0 0 0 14 0v-1m-7 8v4m-4 0h8',
};
export function Icon({ name, size = 18 }: { name: string; size?: number }) {
  return <svg aria-hidden="true" width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.6" strokeLinecap="round" strokeLinejoin="round">
    {icons[name] ? <path d={icons[name]} /> : <path strokeWidth="2.8" d="M5 12h.1m6.9 0h.1m6.9 0h.1" />}
  </svg>;
}

export function VoiceIndicator({ state = 'idle', compact = false, size = 44 }: { state?: VoiceState; compact?: boolean; size?: number }) {
  const animated = ['listening', 'speaking', 'transcribing', 'validating', 'saving', 'processing'].includes(state);
  const glyphs: Partial<Record<VoiceState,string>> = {
    confirmed:'m17 24.5 4.5 4.5 9.5-10',
    error:'M24 17v8m0 5v1',
    timeout:'M24 16v8l6 3',
    clarification:'M19 19a5 5 0 0 1 10 0c0 3-5 4-5 7m0 4v1',
    muted:'m14 14 20 20',
    permission_denied:'m14 14 20 20',
    recognition_unavailable:'m14 14 20 20',
  };
  const glyph = glyphs[state];
  return <svg className={`voice-indicator ${state}`} width={size} height={compact ? size * .46 : size} viewBox={compact ? '0 0 48 22' : '0 0 48 48'} aria-hidden="true">
    {compact ? <rect x="1" y="1" width="46" height="20" rx="10" className="disc" /> : <circle cx="24" cy="24" r="22.5" className="disc" />}
    {!compact && animated && <circle className="arc" cx="24" cy="24" r="22.5" />}
    {glyph ? <path className="voice-glyph" transform={compact ? 'translate(10 0) scale(.58 .46)' : undefined} d={glyph} strokeLinecap="round" /> :
      [8,16,24,16,8].map((height, i) => {
        const h = compact ? height / 2 : height;
        return <rect className={animated ? 'voice-bar moving' : 'voice-bar'} key={i} x={13 + i*5} y={(compact ? 11 : 24)-h/2}
          width="3" height={h} rx="1.5" />;
      })}
  </svg>;
}
