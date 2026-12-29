import { renderToStaticMarkup } from 'react-dom/server';
import type { ReactElement } from 'react';
import { describe, expect, it, vi } from 'vitest';

vi.mock('next/navigation', () => ({
  useRouter: () => ({ push: vi.fn(), replace: vi.fn(), prefetch: vi.fn() }),
  usePathname: () => '/',
  useSearchParams: () => new URLSearchParams(),
  useParams: () => ({}),
}));

describe('page.tsx page', () => {
  it('renders the linktree and awake section', async () => {
    const mod = await import('../page');
    const html = renderToStaticMarkup((await mod.default({})) as ReactElement);
    expect(html.length).toBeGreaterThan(0);
    expect(html).toContain('github.com/hieudoanm');
    expect(html).toContain('ko-fi.com/hieudoan');
    expect(html).toContain('Screen Wake Lock');
  });
  it('orders links GitHub, Ko-fi, LinkedIn, Website, X', async () => {
    const mod = await import('../page');
    const html = renderToStaticMarkup((await mod.default({})) as ReactElement);
    const positions = [
      'github.com/hieudoanm',
      'ko-fi.com/hieudoan',
      'linkedin.com/in/hieudoanm',
      'hieudoanm.github.io',
      'x.com/hieudoanm',
    ].map((needle) => html.indexOf(needle));
    expect(positions.every((p) => p >= 0)).toBe(true);
    expect([...positions]).toEqual([...positions].sort((a, b) => a - b));
  });
});
