import { renderToStaticMarkup } from 'react-dom/server';
import { createElement, type ReactElement } from 'react';
import { describe, expect, it, vi } from 'vitest';

vi.mock('next/navigation', () => ({
  useRouter: () => ({ push: vi.fn(), replace: vi.fn(), prefetch: vi.fn() }),
  usePathname: () => '/',
  useSearchParams: () => new URLSearchParams(),
  useParams: () => ({}),
}));

describe('global-error', () => {
  it('renders', async () => {
    const mod = await import('../global-error');
    const html = renderToStaticMarkup(
      createElement(mod.default as never, {
        error: new Error('x'),
        reset: () => undefined,
      })
    );
    expect(html).toBeTruthy();
  });
});
