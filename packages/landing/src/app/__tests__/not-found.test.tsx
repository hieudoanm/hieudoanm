import { renderToStaticMarkup } from 'react-dom/server';
import { createElement, type ReactElement } from 'react';
import { describe, expect, it, vi } from 'vitest';

vi.mock('next/navigation', () => ({
  useRouter: () => ({ push: vi.fn(), replace: vi.fn(), prefetch: vi.fn() }),
  usePathname: () => '/',
  useSearchParams: () => new URLSearchParams(),
  useParams: () => ({}),
}));

describe('not-found', () => {
  it('renders', async () => {
    const mod = await import('../not-found');
    const html = renderToStaticMarkup(createElement(mod.default as never));
    expect(html).toBeTruthy();
  });
});
