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

  const parts = elapsedParts(elapsed);
  const meta = STATUS[status];
  const dotColor =
    status === 'active'
      ? 'bg-success'
      : status === 'denied' || status === 'unsupported'
        ? 'bg-error'
        : 'bg-warning';

  return (
    <div className="mx-auto flex w-full max-w-md flex-col gap-4">
      <div className="rounded-box border-base-300 bg-base-200 border p-6 text-center">
        <p className="text-base-content/50 mb-2 text-xs tracking-widest uppercase">
          Awake for
        </p>
        <div className="mb-4 flex items-start justify-center gap-3">
          {parts.map((p) => (
            <div key={p.unit} className="flex flex-col items-center">
              <span className="font-mono text-3xl font-bold tabular-nums">
                {String(p.value).padStart(2, '0')}
              </span>
              <span className="text-base-content/50 text-[10px] tracking-wider uppercase">
                {p.value === 1 ? p.unit.replace(/s$/, '') : p.unit}
              </span>
            </div>
          ))}
        </div>

        <div className="divider my-2" />

        <div className="flex items-center justify-between">
          <span className="badge badge-lg gap-2">
            <span className={`inline-block h-2 w-2 rounded-full ${dotColor}`} />
            {meta.label}
          </span>
          <button
            type="button"
            className="btn btn-sm"
            disabled={status === 'unsupported' || status === 'checking'}
            onClick={toggle}>
            {status === 'active' ? 'Release' : 'Resume'}
          </button>
        </div>
        <p className="text-base-content/50 mt-3 text-xs">{meta.hint}</p>
        {error && (
          <p className="text-error mt-2 text-xs break-all" role="alert">
            {error}
          </p>
        )}
      </div>

      <p className="text-base-content/50 text-xs">
        Powered by the{' '}
        <a
          href="https://developer.mozilla.org/en-US/docs/Web/API/Screen_Wake_Lock_API"
          target="_blank"
          rel="noopener noreferrer"
          className="link">
          Screen Wake Lock API
        </a>
        . The lock is released automatically when the tab is hidden or closed.
      </p>
    </div>
  );
};
