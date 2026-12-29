'use client';

import { FC, useEffect, useRef, useState } from 'react';
import { AwakeStatus, STATUS, elapsedParts } from './utils';

const SUPPORTED = typeof navigator !== 'undefined' && 'wakeLock' in navigator;

export const Awake: FC = () => {
  const [status, setStatus] = useState<AwakeStatus>(
    SUPPORTED ? 'checking' : 'unsupported'
  );
  const [error, setError] = useState('');
  const [elapsed, setElapsed] = useState(0);
  const wakeLockRef = useRef<WakeLockSentinel | null>(null);
  const userReleasedRef = useRef(false);

  const setStatusWithError = (s: AwakeStatus, err?: string) => {
    setStatus(s);
    setError(err ?? '');
  };

  const acquire = (showChecking: boolean) => {
    if (!navigator.wakeLock) {
      setStatusWithError('unsupported');
      return;
    }
    if (showChecking) setStatus('checking');
    navigator.wakeLock
      .request('screen')
      .then((sentinel) => {
        wakeLockRef.current = sentinel;
        setStatusWithError('active');
        sentinel.addEventListener('release', () => {
          if (wakeLockRef.current === sentinel) {
            wakeLockRef.current = null;
            if (!userReleasedRef.current) setStatus('released');
          }
        });
      })
      .catch((err: unknown) => {
        const e = err as { name?: string; message?: string };
        setStatusWithError(
          'denied',
          e?.name ? e.name + ': ' + e.message : String(err)
        );
      });
  };

  const release = () => {
    userReleasedRef.current = true;
    if (wakeLockRef.current) {
      wakeLockRef.current.release();
      wakeLockRef.current = null;
    }
    setStatusWithError(
      'released',
      'Released manually — click Resume to re-enable.'
    );
  };

  const toggle = () => {
    if (wakeLockRef.current) {
      release();
    } else {
      userReleasedRef.current = false;
      acquire(true);
    }
  };

  useEffect(() => {
    const timer = setInterval(() => setElapsed((e) => e + 1), 1000);
    const onVisibility = () => {
      if (document.visibilityState === 'visible' && !userReleasedRef.current)
        acquire(false);
    };
    document.addEventListener('visibilitychange', onVisibility);
    if (SUPPORTED) void Promise.resolve().then(() => acquire(false));
    return () => {
      clearInterval(timer);
      document.removeEventListener('visibilitychange', onVisibility);
      wakeLockRef.current?.release();
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const meta = STATUS[status];
  const dotColor =
    status === 'active'
      ? 'bg-success'
      : status === 'denied' || status === 'unsupported'
        ? 'bg-error'
        : 'bg-warning';

  const duration = elapsedParts(elapsed)
    .slice(0, 2)
    .map((pt) => `${pt.value}${pt.unit[0]}`)
    .join(' ');
  const label = status === 'active' ? `${meta.label} ${duration}` : meta.label;

  return (
    <button
      type="button"
      className="badge badge-lg gap-2"
      disabled={status === 'unsupported' || status === 'checking'}
      onClick={toggle}
      title="Screen Wake Lock — click to release or resume">
      <span className={`inline-block h-2 w-2 rounded-full ${dotColor}`} />
      {label}
      {error && (
        <span className="text-error text-xs" role="alert">
          {error}
        </span>
      )}
    </button>
  );
};
