import { Awake } from '@/components/Awake';
import type { FC } from 'react';
import {
  PiCoffee,
  PiGithubLogo,
  PiGlobe,
  PiLinkedinLogo,
  PiXLogo,
} from 'react-icons/pi';

const BASE = process.env.NODE_ENV === 'production' ? '/hieudoanm' : '';
const AVATAR =
  process.env.NODE_ENV === 'production' ? '/hieudoanm/logo.svg' : '/logo.svg';

interface Link {
  label: string;
  handle: string;
  href: string;
  icon: FC<{ className?: string }>;
}

const LINKS: Link[] = [
  {
    label: 'GitHub',
    handle: '@hieudoanm',
    href: 'https://github.com/hieudoanm',
    icon: PiGithubLogo,
  },
  {
    label: 'Ko-fi',
    handle: 'hieudoan',
    href: 'https://ko-fi.com/hieudoan',
    icon: PiCoffee,
  },
  {
    label: 'LinkedIn',
    handle: 'in/hieudoanm',
    href: 'https://www.linkedin.com/in/hieudoanm/',
    icon: PiLinkedinLogo,
  },
  {
    label: 'Website',
    handle: 'hieudoanm.github.io',
    href: 'https://hieudoanm.github.io',
    icon: PiGlobe,
  },
  {
    label: 'X / Twitter',
    handle: '@hieudoanm',
    href: 'https://x.com/hieudoanm',
    icon: PiXLogo,
  },
];

const LinkCard: FC<{ link: Link }> = ({ link }) => {
  const Icon = link.icon;
  return (
    <a
      href={link.href}
      target="_blank"
      rel="noopener noreferrer"
      className="group border-base-300/60 bg-base-200/40 hover:border-primary/50 hover:bg-base-300/60 flex items-center gap-4 rounded-full border px-6 py-4 transition-colors">
      <Icon className="text-primary h-5 w-5 shrink-0" />
      <span className="min-w-0 flex-1">
        <span className="block text-sm font-semibold">{link.label}</span>
        <span className="text-base-content/50 block truncate text-xs">
          {link.handle}
        </span>
      </span>
      <span className="text-base-content/40 group-hover:text-primary transition-colors">
        ↗
      </span>
    </a>
  );
};

const HomePage: FC = () => (
  <main className="mx-auto flex min-h-screen w-full max-w-md flex-col items-center justify-center px-4 py-16">
    <div className="flex w-full flex-col items-center gap-3">
      {/* eslint-disable-next-line @next/next/no-img-element */}
      <img
        src={AVATAR}
        alt="Hieu Doan"
        width={96}
        height={96}
        className="border-base-300 h-24 w-24 rounded-full border-4 object-cover shadow-lg"
      />
      <h1 className="text-2xl font-bold">Hieu Doan</h1>
      <p className="text-base-content/60 -mt-2 text-sm">@hieudoanm</p>
      <p className="text-base-content/70 text-center text-sm">
        I build software to solve my problems, satisfy my curiosity, and, most
        importantly, for fun.
      </p>
    </div>

    <nav className="mt-8 flex w-full flex-col gap-3" aria-label="Links">
      {LINKS.map((link) => (
        <LinkCard key={link.href} link={link} />
      ))}
    </nav>

    <section className="mt-8 w-full" aria-label="Keep screen awake">
      <div className="flex justify-center"><Awake /></div>
    </section>

    <footer className="text-base-content/40 mt-10 text-xs">
      <a
        href={`${BASE}/`}
        className="hover:text-base-content/70 transition-colors">
        hieudoanm.github.io/hieudoanm
      </a>
    </footer>
  </main>
);

export default HomePage;
