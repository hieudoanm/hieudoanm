import { renderToStaticMarkup } from 'react-dom/server';
import { createElement, type ReactElement } from 'react';
import { describe, expect, it, vi } from 'vitest';

vi.mock('next/navigation', () => ({
  useRouter: () => ({ push: vi.fn(), replace: vi.fn(), prefetch: vi.fn() }),
  usePathname: () => '/',
  useSearchParams: () => new URLSearchParams(),
  useParams: () => ({}),
}));

describe('loading', () => {
  it('renders', async () => {
    const mod = await import('../loading');
    const html = renderToStaticMarkup(createElement(mod.default as never));
    expect(html).toBeTruthy();
  });
});
