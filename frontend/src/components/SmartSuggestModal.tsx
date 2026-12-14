import { useEffect, useRef, useState } from 'react';
import { getSuggestions, getAISuggestions } from '../api';
import Button from './Button';
import ErrorMessage from './ErrorMessage';
import type { SlotSuggestionDto } from '../types';

interface SmartSuggestModalProps {
  hostToken: string;
  timezone: string;
  onClose: () => void;
  onPick: (slotUtc: string) => void;
}

function formatSlotLocal(isoString: string, timezone: string) {
  const d = new Date(isoString);
  const dateStr = d.toLocaleDateString('en-US', { timeZone: timezone, weekday: 'short', month: 'short', day: 'numeric' });
  const timeStr = d.toLocaleTimeString('en-US', { timeZone: timezone, hour: '2-digit', minute: '2-digit' });
  return { dateStr, timeStr };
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
    <div className="rounded-xl border border-line bg-charcoal/40 p-4" aria-hidden="true">
      <div className="flex items-center justify-between gap-3">
        <div className="flex items-center gap-2">
          <div className="h-6 w-6 animate-pulse rounded-md bg-cream/[0.06]" />
          <div className="h-5 w-16 animate-pulse rounded bg-cream/[0.06]" />
          <div className="h-3.5 w-24 animate-pulse rounded bg-cream/[0.04]" />
        </div>
        <div className="h-4 w-14 animate-pulse rounded bg-cream/[0.06]" />
      </div>
      <div className="mt-3 h-3 w-4/5 animate-pulse rounded bg-cream/[0.04]" />
      <div className="mt-2 h-3 w-1/2 animate-pulse rounded bg-cream/[0.04]" />
      <div className="mt-3 flex gap-2">
        <div className="h-5 w-16 animate-pulse rounded bg-cream/[0.04]" />
        <div className="h-5 w-20 animate-pulse rounded bg-cream/[0.04]" />
        <div className="h-5 w-14 animate-pulse rounded bg-cream/[0.04]" />
      </div>
      <div className="mt-3 h-1 w-full animate-pulse rounded-full bg-cream/[0.04]" />
    </div>
  );
}

export default function SmartSuggestModal({ hostToken, timezone, onClose, onPick }: SmartSuggestModalProps) {
  const [suggestions, setSuggestions] = useState<SlotSuggestionDto[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [aiEnhanced, setAiEnhanced] = useState(false);
  const [aiToggle, setAiToggle] = useState(false);
  const [reloadKey, setReloadKey] = useState(0);
  const dialogRef = useRef<HTMLDivElement>(null);
  const onCloseRef = useRef(onClose);

  useEffect(() => {
    onCloseRef.current = onClose;
  });

  useEffect(() => {
    let cancelled = false;

    async function load() {
      setLoading(true);
      setError(null);
      try {
        const res = aiToggle ? await getAISuggestions(hostToken) : await getSuggestions(hostToken);
        if (cancelled) return;
        if (res.ok) {
          const data = res.data;
          const list = Array.isArray(data) ? data : data?.suggestions ?? [];
          setSuggestions(list);
          setAiEnhanced(!Array.isArray(data) && data?.aiEnhanced ? true : false);
        } else {
          setError(res.error?.message || (aiToggle ? 'Failed to load AI suggestions' : 'Failed to load suggestions'));
        }
      } catch {
        if (!cancelled) setError('Failed to load suggestions');
      } finally {
        if (!cancelled) setLoading(false);
      }
    }

    load();
    return () => {
      cancelled = true;
    };
  }, [hostToken, aiToggle, reloadKey]);

  useEffect(() => {
    const node = dialogRef.current;
    const previous = document.activeElement instanceof HTMLElement ? document.activeElement : null;

    const getFocusable = () =>
      Array.from(
        node?.querySelectorAll<HTMLElement>(
          'a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])'
        ) ?? []
      );

    getFocusable()[0]?.focus();

    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') {
        e.preventDefault();
        onCloseRef.current();
        return;
      }
      if (e.key !== 'Tab') return;
      const items = getFocusable();
      if (items.length === 0) return;
      const first = items[0];
      const last = items[items.length - 1];
      const active = document.activeElement;
      if (!node?.contains(active)) {
        e.preventDefault();
        first.focus();
      } else if (e.shiftKey && active === first) {
        e.preventDefault();
        last.focus();
      } else if (!e.shiftKey && active === last) {
        e.preventDefault();
        first.focus();
      }
    };

    document.addEventListener('keydown', onKey);
    const previousOverflow = document.body.style.overflow;
    document.body.style.overflow = 'hidden';

    return () => {
      document.removeEventListener('keydown', onKey);
      document.body.style.overflow = previousOverflow;
      previous?.focus();
    };
  }, []);

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4"
      onMouseDown={(e) => {
        if (e.target === e.currentTarget) onClose();
      }}
    >
      <div
        ref={dialogRef}
        role="dialog"
        aria-modal="true"
        aria-labelledby="smart-suggest-title"
        aria-busy={loading}
        className="panel shadow-raised max-h-[85vh] w-full max-w-xl overflow-y-auto"
      >
        <header className="sticky top-0 z-10 flex items-start justify-between gap-3 rounded-t-xl border-b border-line bg-ink px-5 py-4">
          <div>
            <h3 id="smart-suggest-title" className="font-display text-xl text-cream">Smart suggest</h3>
            <p className="mt-0.5 text-xs text-silver-dim">Ranked by who can actually make it.</p>
          </div>
          <div className="flex items-center gap-2">
            {aiEnhanced && (
              <span className="rounded-md border border-line bg-cream/[0.06] px-1.5 py-0.5 text-[10px] font-semibold uppercase tracking-widest text-cream-muted">
                AI
              </span>
            )}
            <button
              type="button"
              onClick={onClose}
              aria-label="Close suggestions"
              className="flex h-8 w-8 items-center justify-center rounded-md text-silver transition-colors hover:bg-cream/[0.06] hover:text-cream"
            >
              <svg className="h-4 w-4" fill="none" viewBox="0 0 24 24" stroke="currentColor" strokeWidth={2} aria-hidden="true">
                <path strokeLinecap="round" strokeLinejoin="round" d="M6 18L18 6M6 6l12 12" />
              </svg>
            </button>
          </div>
        </header>

        <div className="px-5 py-4">
          <label className="mb-4 flex cursor-pointer items-center justify-between gap-3 rounded-lg border border-line bg-cream/[0.02] px-3 py-2.5">
            <span className="flex flex-col">
              <span className="text-sm text-cream-muted">Enhance with AI</span>
              <span className="text-[11px] text-silver-dim">Re-ranks times with the goblin co-pilot.</span>
            </span>
            <input
              type="checkbox"
              checked={aiToggle}
              onChange={(e) => setAiToggle(e.target.checked)}
              className="h-4 w-4 accent-cream"
            />
          </label>

          {loading ? (
            <div role="status" className="space-y-2.5">
              <span className="sr-only">Loading suggestions…</span>
              <SkeletonRow />
              <SkeletonRow />
              <SkeletonRow />
            </div>
          ) : error ? (
            <ErrorMessage variant="inline" message={error} onRetry={() => setReloadKey((k) => k + 1)} />
          ) : suggestions.length === 0 ? (
            <div className="py-8 text-center text-sm text-silver">
              Not enough responses yet. Check back later.
            </div>
          ) : (
            <div className="space-y-2.5">
              <div className="mb-1 flex items-center gap-2">
                <h4 className="font-display text-lg text-cream">Recommended times</h4>
                <CountBadge count={suggestions.length} />
              </div>
              {suggestions.map((s, i) => {
                const { dateStr, timeStr } = formatSlotLocal(s.slotStartUtc, timezone);
                const isTop = i === 0;
                const confidence = Math.max(0, Math.min(100, s.confidenceScore || 0));
                const confidenceText =
                  confidence >= 85 ? 'text-jade' : confidence >= 60 ? 'text-cream-muted' : 'text-crimson';
                const confidenceBar =
                  confidence >= 85 ? 'bg-jade' : confidence >= 60 ? 'bg-cream/60' : 'bg-crimson/80';
                return (
                  <div
                    key={s.slotStartUtc}
                    className={`rounded-xl border p-4 ${
                      isTop ? 'border-line-strong bg-cream/[0.04]' : 'border-line bg-charcoal/40'
                    }`}
                  >
                    <div className="flex items-start justify-between gap-3">
                      <div className="flex min-w-0 flex-wrap items-baseline gap-x-2 gap-y-1">
                        <span
                          className="flex h-6 w-6 shrink-0 items-center justify-center rounded-md border border-line bg-cream/[0.04] text-[11px] font-medium tabular-nums text-silver-dim"
                          aria-hidden="true"
                        >
                          {i + 1}
                        </span>
                        <span className="font-display text-lg tabular-nums text-cream">{timeStr}</span>
                        <span className="text-xs text-silver">{dateStr}</span>
                        {isTop && (
                          <span className="rounded-md border border-line-strong bg-cream/[0.06] px-1.5 py-0.5 text-[10px] font-semibold uppercase tracking-widest text-cream-muted">
                            Top
                          </span>
                        )}
                      </div>
                      <div className="shrink-0 text-right">
                        <div className={`text-sm font-medium tabular-nums ${confidenceText}`}>{confidence}%</div>
                        <div className="text-[10px] uppercase tracking-wider text-silver-dim">match</div>
                      </div>
                    </div>

                    <p className="mt-2 text-sm leading-relaxed text-silver">{s.reasoning}</p>

                    <div className="mt-2.5 flex flex-wrap items-center gap-x-3 gap-y-1 text-[11px]">
                      <span className="text-jade">
                        ✓ {s.yesCount} <span className="text-silver-dim">definitely</span>
                      </span>
                      <span className="text-sapphire-bright">
                        ~ {s.maybeCount} <span className="text-silver-dim">probably</span>
                      </span>
                      <span className="text-cream-muted">
                        … {s.bribeCount} <span className="text-silver-dim">if needed</span>
                      </span>
                      {s.noCount > 0 && (
                        <span className="text-crimson">
                          × {s.noCount} <span className="text-silver-dim">no</span>
                        </span>
                      )}
                    </div>

                    <div className="mt-3 h-1 overflow-hidden rounded-full bg-charcoal-light" aria-hidden="true">
                      <div className={`h-full rounded-full ${confidenceBar}`} style={{ width: `${confidence}%` }} />
                    </div>

                    <div className="mt-3 flex justify-end">
                      <Button variant={isTop ? 'primary' : 'ghost'} size="sm" onClick={() => onPick(s.slotStartUtc)}>
                        Pick this time
                      </Button>
                    </div>
                  </div>
                );
              })}
              <p className="pt-1 text-center text-[11px] text-silver-dim">
                Picking a time asks you to confirm before finalizing.
              </p>
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
