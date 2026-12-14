import { useEffect, useRef, useState } from 'react';
import { useNavigate } from 'react-router-dom';
import { getInsights } from '../api';
import Card from './Card';
import type { InsightDto } from '../types';

const DISMISSED_KEY = 'goblin_dismissed_insights';

const SEVERITY_STYLES: Record<string, { card: string; icon: string; glyph: string }> = {
  success: { card: 'bg-emerald/[0.06]', icon: 'border-emerald/30 bg-emerald/15 text-jade', glyph: '✓' },
  warning: { card: 'bg-cream/[0.04]', icon: 'border-line-strong bg-cream/[0.06] text-cream-muted', glyph: '!' },
  info: { card: 'bg-sapphire/[0.06]', icon: 'border-sapphire/30 bg-sapphire/15 text-sapphire-bright', glyph: 'i' },
};

function readDismissed(): string[] {
  try {
    const parsed = JSON.parse(localStorage.getItem(DISMISSED_KEY) || '[]');
    return Array.isArray(parsed) ? parsed.filter((key): key is string => typeof key === 'string') : [];
  } catch {
    return [];
  }
}

function persistDismissed(keys: string[]) {
  try {
    localStorage.setItem(DISMISSED_KEY, JSON.stringify(keys));
  } catch {
    // storage may be unavailable; the dismissal still holds for this session
  }
}

function CountBadge({ count }: { count: number }) {
  return (
    <span className="inline-flex h-5 min-w-[1.25rem] items-center justify-center rounded-md border border-line bg-cream/[0.04] px-1.5 text-[11px] font-medium tabular-nums text-silver-dim">
      {count}
    </span>
  );
}

function SkeletonRow() {
  return (
    <div className="panel p-3" aria-hidden="true">
      <div className="flex items-start gap-3">
        <div className="h-6 w-6 animate-pulse rounded-md bg-cream/[0.06]" />
        <div className="flex-1 space-y-2">
          <div className="h-3 w-1/2 animate-pulse rounded bg-cream/[0.06]" />
          <div className="h-3 w-3/4 animate-pulse rounded bg-cream/[0.04]" />
        </div>
      </div>
    </div>
  );
}

export default function InsightsPanel({ hostTokens }: { hostTokens: string[] }) {
  const navigate = useNavigate();
  const [insights, setInsights] = useState<InsightDto[]>([]);
  const [loading, setLoading] = useState(hostTokens.length > 0);
  const [error, setError] = useState<string | null>(null);
  const [reloadKey, setReloadKey] = useState(0);
  const [dismissed, setDismissed] = useState<string[]>(readDismissed);
  const [lastDismissed, setLastDismissed] = useState<{ key: string; title: string } | null>(null);
  const undoTimer = useRef<number | null>(null);

  const tokenKey = JSON.stringify(hostTokens);

  useEffect(() => {
    const tokens: string[] = JSON.parse(tokenKey);
    if (tokens.length === 0) {
      setInsights([]);
      setError(null);
      setLoading(false);
      return;
    }

    let cancelled = false;
    setLoading(true);
    setError(null);
    getInsights(tokens).then((res) => {
      if (cancelled) return;
      setLoading(false);
      if (res.ok) {
        setInsights(res.data || []);
      } else {
        setError(res.error?.message || 'Failed to load insights');
      }
    });

    return () => {
      cancelled = true;
    };
  }, [tokenKey, reloadKey]);

  useEffect(() => {
    return () => {
      if (undoTimer.current) window.clearTimeout(undoTimer.current);
    };
  }, []);

  const dismiss = (ins: InsightDto) => {
    const key = `${ins.type}-${ins.publicId}`;
    if (!dismissed.includes(key)) {
      const next = [...dismissed, key];
      setDismissed(next);
      persistDismissed(next);
    }
    setLastDismissed({ key, title: ins.title });
    if (undoTimer.current) window.clearTimeout(undoTimer.current);
    undoTimer.current = window.setTimeout(() => setLastDismissed(null), 6000);
  };

  const undoDismiss = () => {
    if (!lastDismissed) return;
    const next = dismissed.filter((key) => key !== lastDismissed.key);
    setDismissed(next);
    persistDismissed(next);
    setLastDismissed(null);
    if (undoTimer.current) window.clearTimeout(undoTimer.current);
  };

  const visible = insights.filter((ins) => !dismissed.includes(`${ins.type}-${ins.publicId}`));

  if (!loading && !error && visible.length === 0 && !lastDismissed) return null;

  return (
    <section className="mb-6 space-y-2" aria-label="Insights" aria-busy={loading}>
      <div className="mb-2 flex items-center justify-between gap-3">
        <h2 className="flex items-center gap-2 font-display text-lg text-cream">
          Insights
          {!loading && !error && <CountBadge count={visible.length} />}
        </h2>
      </div>

      {loading && (
        <div role="status" className="space-y-2">
          <span className="sr-only">Loading insights…</span>
          <SkeletonRow />
          <SkeletonRow />
        </div>
      )}

      {!loading && error && (
        <div role="alert" className="flex items-start gap-3 rounded-lg border border-ruby/30 bg-ruby/[0.06] px-3 py-2.5">
          <span className="mt-0.5 text-crimson" aria-hidden="true">!</span>
          <p className="flex-1 text-xs leading-relaxed text-cream-muted">{error}</p>
          <button
            type="button"
            onClick={() => setReloadKey((k) => k + 1)}
            className="shrink-0 text-xs font-medium text-cream transition-colors hover:text-cream-muted"
          >
            Retry
          </button>
        </div>
      )}

      {!loading &&
        !error &&
        visible.map((ins) => {
          const style = SEVERITY_STYLES[ins.severity] || SEVERITY_STYLES.warning;
          return (
            <Card
              key={`${ins.type}-${ins.publicId}`}
              padding="sm"
              border={ins.severity === 'success' ? 'emerald' : 'subtle'}
              className={style.card}
            >
              <div className="flex items-start justify-between gap-3">
                <div className="flex min-w-0 items-start gap-3">
                  <span
                    className={`mt-0.5 flex h-6 w-6 shrink-0 items-center justify-center rounded-md border text-[11px] font-semibold ${style.icon}`}
                    aria-hidden="true"
                  >
                    {style.glyph}
                  </span>
                  <div className="min-w-0">
                    <p className="text-sm font-medium text-cream">{ins.title}</p>
                    <p className="mt-0.5 text-xs leading-relaxed text-silver">{ins.message}</p>
                    {ins.actionUrl && (
                      <button
                        type="button"
                        onClick={() => navigate(ins.actionUrl)}
                        className="mt-2 inline-flex items-center gap-1 rounded-md text-xs font-medium text-cream transition-colors hover:text-cream-muted focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-cream/70"
                      >
                        {ins.actionLabel || 'View'}
                        <span aria-hidden="true">→</span>
                      </button>
                    )}
                  </div>
                </div>
                <button
                  type="button"
                  onClick={() => dismiss(ins)}
                  aria-label={`Dismiss ${ins.title}`}
                  className="shrink-0 rounded-md p-1 text-silver-dim transition-colors hover:bg-cream/[0.06] hover:text-cream"
                >
                  <svg className="h-3.5 w-3.5" fill="none" viewBox="0 0 24 24" stroke="currentColor" strokeWidth={2} aria-hidden="true">
                    <path strokeLinecap="round" strokeLinejoin="round" d="M6 18L18 6M6 6l12 12" />
                  </svg>
                </button>
              </div>
            </Card>
          );
        })}

      {lastDismissed && (
        <div
          role="status"
          aria-live="polite"
          className="flex items-center justify-between gap-3 rounded-lg border border-line bg-charcoal/40 px-3 py-2 text-xs text-silver-dim"
        >
          <span className="truncate">Dismissed “{lastDismissed.title}”</span>
          <button
            type="button"
            onClick={undoDismiss}
            className="shrink-0 font-medium text-cream transition-colors hover:text-cream-muted"
          >
            Undo
          </button>
        </div>
      )}
    </section>
  );
}
