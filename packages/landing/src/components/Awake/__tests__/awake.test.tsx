import { act, fireEvent, render } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';

const flush = async (ms = 40) => {
  for (let i = 0; i < 8; i++) await new Promise((r) => setTimeout(r, ms / 4));
};

interface FakeSentinel {
  release: () => Promise<void>;
  addEventListener: (ev: string, cb: () => void) => void;
  fireRelease: () => void;
}

const makeSentinel = (): FakeSentinel => {
  const listeners: Record<string, (() => void)[]> = {};
  return {
    release: vi.fn(async () => {}),
    addEventListener: (ev, cb) => {
      (listeners[ev] ??= []).push(cb);
    },
    fireRelease: () => listeners['release']?.forEach((cb) => cb()),
  };
};

let sentinel: FakeSentinel;
let requestImpl: () => Promise<unknown>;

const installWakeLock = () => {
  Object.defineProperty(navigator, 'wakeLock', {
    configurable: true,
    value: { request: vi.fn(() => requestImpl()) },
  });
};

import { elapsedParts, STATUS } from '../utils';

const loadAwake = async () => {
  vi.resetModules();
  return (await import('../index')).Awake;
};

afterEach(() => {
  delete (navigator as never as Record<string, unknown>).wakeLock;
});

describe('elapsedParts + STATUS', () => {
  it('breaks elapsed seconds into units', () => {
    expect(elapsedParts(0).length).toBeGreaterThan(0);
    expect(
      elapsedParts(61).some((p) => p.unit === 'minutes' && p.value === 1)
    ).toBe(true);
    expect(elapsedParts(3600).some((p) => p.unit === 'hours')).toBe(true);
    expect(elapsedParts(90000).some((p) => p.unit === 'days')).toBe(true);
  });
  it('STATUS covers every state', () => {
    for (const key of [
      'checking',
      'active',
      'released',
      'denied',
      'unsupported',
    ]) {
      expect((STATUS as never as Record<string, unknown>)[key]).toBeTruthy();
    }
  });
});

describe('Awake', () => {
  it('shows unsupported without the wakeLock API', async () => {
    const Awake = await loadAwake();
    const { container } = render(<Awake />);
    await act(async () => {
      await flush();
    });
    expect(container.textContent).toMatch(
      /unsupported|not supported|unavailable/i
    );
  });

  it('acquires, releases manually and resumes', async () => {
    sentinel = makeSentinel();
    requestImpl = () => Promise.resolve(sentinel);
    installWakeLock();
    const Awake = await loadAwake();
    const { container } = render(<Awake />);
    await act(async () => {
      await flush(80);
    });
    expect(container.textContent).toMatch(/active|Active/);

    // release manually
    const releaseBtn = Array.from(container.querySelectorAll('button')).find(
      (b) => b.textContent?.match(/Release/)
    );
    fireEvent.click(releaseBtn!);
    await act(async () => {
      await flush(40);
    });
    expect(container.textContent).toMatch(/Resume/);

    // resume
    const resumeBtn = Array.from(container.querySelectorAll('button')).find(
      (b) => b.textContent?.match(/Resume/)
    );
    fireEvent.click(resumeBtn!);
    await act(async () => {
      await flush(60);
    });
  }, 30000);

  it('handles denied wake locks', async () => {
    requestImpl = () =>
      Promise.reject(
        Object.assign(new Error('no permission'), { name: 'NotAllowedError' })
      );
    installWakeLock();
    const Awake = await loadAwake();
    const { container } = render(<Awake />);
    await act(async () => {
      await flush(80);
    });
    expect(container.textContent).toMatch(/NotAllowedError|denied/i);
  }, 30000);

  it('handles non-Error rejection reasons', async () => {
    requestImpl = () => Promise.reject('plain failure');
    installWakeLock();
    const Awake = await loadAwake();
    const { container } = render(<Awake />);
    await act(async () => {
      await flush(80);
    });
    expect(container.textContent).toMatch(/plain failure/i);
  }, 30000);

  it('handles system-initiated release events', async () => {
    sentinel = makeSentinel();
    requestImpl = () => Promise.resolve(sentinel);
    installWakeLock();
    const Awake = await loadAwake();
    const { container } = render(<Awake />);
    await act(async () => {
      await flush(80);
    });
    act(() => {
      sentinel.fireRelease();
    });
    await act(async () => {
      await flush(40);
    });
    expect(container.textContent).toMatch(/released|Released/i);
  }, 30000);
});
