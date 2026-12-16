import type { Metadata } from 'next';
import { Inter } from 'next/font/google';
import type { FC, ReactNode } from 'react';
import ThemeToggle from '@/components/molecules/ThemeToggle';
import './globals.css';

const THEME_INIT_SCRIPT = `(function(){try{var t=localStorage.getItem('hieudoanm-theme');if(!t){t='hieudoanm-light';}document.documentElement.setAttribute('data-theme',t);}catch(e){}})();`;

const inter = Inter({ subsets: ['latin'] });

const GITHUB = 'https://github.com/hieudoanm';
const PROFILE = 'https://hieudoanm.github.io';
const BASE = process.env.NODE_ENV === 'production' ? '/hieudoanm' : '';

const DESCRIPTION =
  'Hieu Doan — engineer. Links to LinkedIn, X, Ko-fi, GitHub, and projects.';

export const metadata: Metadata = {
  metadataBase: new URL('https://hieudoanm.github.io/hieudoanm/'),
  title: {
    default: 'Hieu Doan — links',
    template: '%s — Hieu Doan'
  },
  description: DESCRIPTION,
  keywords: ['hieu doan', 'hieudoanm', 'links', 'linkedin', 'kofi'],
  authors: [{ name: 'Hieu Doan', url: PROFILE }],
  category: 'personal',
  openGraph: {
    siteName: 'Hieu Doan',
    type: 'profile',
    title: 'Hieu Doan — links',
    description: DESCRIPTION,
    url: 'https://hieudoanm.github.io/hieudoanm/',
    images: ['/og.png']
  },
  twitter: { card: 'summary', images: ['/og.png'] },
  icons: {
    icon: [
      { url: `${BASE}/favicon.ico`, sizes: 'any' },
      { url: `${BASE}/favicon.svg`, type: 'image/svg+xml' }
    ]
  }
};

const JSON_LD = {
  '@context': 'https://schema.org',
  '@type': 'Person',
  name: 'Hieu Doan',
  alternateName: 'hieudoanm',
  url: PROFILE,
  sameAs: [
    GITHUB,
    'https://www.linkedin.com/in/hieudoanm/',
    'https://x.com/hieudoanm',
    'https://ko-fi.com/hieudoan'
  ]
};

interface RootLayoutProps {
  children: ReactNode;
}

const RootLayout: FC<RootLayoutProps> = ({ children }) => (
  <html
    lang="en"
    data-theme="hieudoanm-light"
    suppressHydrationWarning
    className={`scroll-smooth antialiased motion-reduce:scroll-auto ${inter.className}`}
  >
    <body
      suppressHydrationWarning
      className="bg-base-100 text-base-content m-0 min-h-screen leading-relaxed"
    >
      <script dangerouslySetInnerHTML={{ __html: THEME_INIT_SCRIPT }} />
      <script
        type="application/ld+json"
        dangerouslySetInnerHTML={{ __html: JSON.stringify(JSON_LD) }}
      />
      <div className="fixed top-4 right-4 z-50">
        <ThemeToggle />
      </div>
      {children}
    </body>
  </html>
);

export default RootLayout;
