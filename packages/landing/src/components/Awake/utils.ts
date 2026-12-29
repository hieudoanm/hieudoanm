export type AwakeStatus =
  'checking' | 'active' | 'released' | 'unsupported' | 'denied';

export interface StatusMeta {
  label: string;
  hint: string;
}

export const STATUS: Record<AwakeStatus, StatusMeta> = {
  checking: { label: 'Requesting', hint: 'Requesting the wake lock…' },
  active: { label: 'Active', hint: 'The screen is being kept awake.' },
  released: {
    label: 'Released',
    hint: 'The wake lock was released — likely because the tab was hidden.',
  },
  unsupported: {
    label: 'Unsupported',
    hint: 'The Wake Lock API is not available in this browser.',
  },
  denied: {
    label: 'Denied',
    hint: 'The wake lock request was denied — the screen may sleep.',
  },
};

export interface ElapsedPart {
  unit: string;
  value: number;
}

const UNITS: [string, number][] = [
  ['years', 365 * 24 * 3600],
  ['months', 30 * 24 * 3600],
  ['days', 24 * 3600],
  ['hours', 3600],
  ['minutes', 60],
  ['seconds', 1],
];

export const elapsedParts = (totalSeconds: number): ElapsedPart[] => {
  let total = totalSeconds;
  const parts: ElapsedPart[] = [];
  UNITS.forEach(([unit, size]) => {
    const value = Math.floor(total / size);
    total -= value * size;
    if (value > 0 || parts.length > 0 || unit === 'seconds') {
      if (value > 0 || parts.length > 0) parts.push({ unit, value });
    }
  });
  if (parts.length === 0) parts.push({ unit: 'seconds', value: 0 });
  return parts.slice(-4);
};
