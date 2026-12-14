import { useMemo, useState, type ReactNode } from 'react';
import { Link, useNavigate } from 'react-router-dom';
import { useQuery } from '@tanstack/react-query';
import { getMyEvents } from '../api';
import type { ApiError, EventSummaryResponse, InsightDto } from '../types';
import { useAuth } from '../hooks/useAuth';
import { useHostEvents, useInsights } from '../hooks/queries';
import Button from '../components/Button';
import EmptyState from '../components/EmptyState';
import ErrorMessage from '../components/ErrorMessage';

const HOST_TOKENS_KEY = 'goblin_host_tokens';
const DISMISSED_INSIGHTS_KEY = 'goblin_dismissed_insights';

interface StoredHostToken {
  hostToken: string;
  title: string;
  savedAt: string;
}

function readHostTokens(): StoredHostToken[] {
  try {
    const raw = localStorage.getItem(HOST_TOKENS_KEY);
    if (!raw) return [];
    const parsed = JSON.parse(raw);
    return Array.isArray(parsed) ? parsed : [];
  } catch {
    return [];
  }
}

export function saveHostToken(hostToken: string, title: string): void {
  const tokens = readHostTokens();
  const filtered = tokens.filter((token) => token.hostToken !== hostToken);
  filtered.unshift({ hostToken, title, savedAt: new Date().toISOString() });
  const trimmed = filtered.slice(0, 50);
  localStorage.setItem(HOST_TOKENS_KEY, JSON.stringify(trimmed));
}

function parseDay(date: string): Date {
  return new Date(`${date}T00:00:00`);
}

function formatDay(date: string): string {
  const parsed = parseDay(date);
  if (Number.isNaN(parsed.getTime())) return date;
  const includeYear = parsed.getFullYear() !== new Date().getFullYear();
  return parsed.toLocaleDateString('en-US', {
    month: 'short',
    day: 'numeric',
    ...(includeYear ? { year: 'numeric' } : {}),
  });
}

function formatDateRange(start: string | null, end: string | null): string | null {
  if (start && end && start !== end) return `${formatDay(start)} – ${formatDay(end)}`;
  const single = start ?? end;
  return single ? formatDay(single) : null;
}

const relativeFormatter = new Intl.RelativeTimeFormat('en', { numeric: 'auto' });

function relativeTime(timestamp: string | null): string | null {
  if (!timestamp) return null;
  const then = Date.parse(timestamp);
  if (Number.isNaN(then)) return null;
  const diffMs = then - Date.now();
  const abs = Math.abs(diffMs);
  const minute = 60_000;
  const hour = 60 * minute;
  const day = 24 * hour;
  if (abs < minute) return 'just now';
  if (abs < hour) return relativeFormatter.format(Math.round(diffMs / minute), 'minute');
  if (abs < day) return relativeFormatter.format(Math.round(diffMs / hour), 'hour');
  if (abs < 30 * day) return relativeFormatter.format(Math.round(diffMs / day), 'day');
  if (abs < 365 * day) return relativeFormatter.format(Math.round(diffMs / (30 * day)), 'month');
  return relativeFormatter.format(Math.round(diffMs / (365 * day)), 'year');
}

function eventMeta(event: EventSummaryResponse): string {
  const parts: string[] = [];
  const range = formatDateRange(event.startDate, event.endDate);
  if (range) parts.push(range);
  parts.push(event.respondentCount > 0 ? `${event.respondentCount} responded` : 'No responses yet');
  if (event.finalized) {
    const relative = relativeTime(event.finalizedAt ?? event.createdAt);
    if (relative) parts.push(`Finalized ${relative}`);
  } else if (event.deadline) {
    const relative = relativeTime(event.deadline);
    if (relative) parts.push(`${Date.now() > Date.parse(event.deadline) ? 'Closed' : 'Closes'} ${relative}`);
  } else {
    const relative = relativeTime(event.createdAt);
    if (relative) parts.push(`Created ${relative}`);
  }
  return parts.join(' · ');
}

function errorMessageOf(error: unknown): string | null {
  if (!error) return null;
  if (typeof error === 'string') return error;
  const maybe = error as { message?: string };
  return maybe.message ?? 'Something went wrong.';
}

function Pill({ children, tone = 'neutral' }: { children: ReactNode; tone?: 'jade' | 'neutral' }) {
  const tones = {
    jade: 'border-emerald/30 bg-emerald/10 text-jade',
    neutral: 'border-line bg-cream/[0.04] text-silver',
  };
  return (
    <span className={`shrink-0 rounded border px-1.5 py-0.5 text-[10px] font-semibold uppercase tracking-wider ${tones[tone]}`}>
      {children}
    </span>
  );
}

const SEVERITY_DOT: Record<string, string> = {
  success: 'bg-jade',
  warning: 'bg-cream-muted',
  info: 'bg-sapphire-bright',
};

type TabId = 'active' | 'finalized' | 'all';

function DashboardSkeleton() {
  return (
    <div role="status" aria-live="polite">
      <span className="sr-only">Loading your events</span>
      <div className="mb-5 flex gap-4 border-b border-line pb-3" aria-hidden="true">
        <div className="h-4 w-16 animate-pulse rounded bg-cream/[0.06]" />
        <div className="h-4 w-20 animate-pulse rounded bg-cream/[0.04]" />
        <div className="h-4 w-12 animate-pulse rounded bg-cream/[0.04]" />
      </div>
      <div className="space-y-3" aria-hidden="true">
        {[0, 1, 2, 3].map((row) => (
          <div key={row} className="panel flex items-center gap-4 p-5">
            <div className="flex-1 space-y-2.5">
              <div className="h-4 w-1/3 animate-pulse rounded bg-cream/[0.07]" />
              <div className="h-3 w-1/2 animate-pulse rounded bg-cream/[0.04]" />
            </div>
            <div className="h-4 w-4 animate-pulse rounded bg-cream/[0.04]" />
          </div>
        ))}
      </div>
    </div>
  );
}

export default function DashboardPage() {
  const navigate = useNavigate();
  const { isAuthenticated } = useAuth();
  const [tab, setTab] = useState<TabId>('active');

  const tokenList = useMemo(() => readHostTokens().map((token) => token.hostToken), []);

  // Account events stay the primary source for signed-in hosts. If that call
  // fails, fall back to the host tokens saved in this browser, like before.
  const myEvents = useQuery<EventSummaryResponse[], ApiError>({
    queryKey: ['myEvents'],
    queryFn: () => getMyEvents().then((result) => (result.ok ? result.data! : Promise.reject(result.error))),
    enabled: isAuthenticated,
  });

  const useTokenFallback = !isAuthenticated || myEvents.isError;
  const hostEvents = useHostEvents(useTokenFallback ? tokenList : undefined);

  const events = useTokenFallback ? hostEvents.data ?? [] : myEvents.data ?? [];
  const loading = useTokenFallback ? hostEvents.isLoading : myEvents.isLoading;
  const error = useTokenFallback
    ? errorMessageOf(hostEvents.error) ?? (tokenList.length === 0 ? errorMessageOf(myEvents.error) : null)
    : errorMessageOf(myEvents.error);

  const eventTokens = useMemo(() => events.map((event) => event.hostToken), [events]);
  const insightTokens = useMemo(
    () => Array.from(new Set([...tokenList, ...eventTokens])).slice(0, 20),
    [tokenList, eventTokens]
  );
  const insights = useInsights(insightTokens);

  const [dismissed, setDismissed] = useState<string[]>(() => {
    try {
      const parsed = JSON.parse(localStorage.getItem(DISMISSED_INSIGHTS_KEY) || '[]');
      return Array.isArray(parsed) ? parsed : [];
    } catch {
      return [];
    }
  });

  const dismissInsight = (insight: InsightDto) => {
    const key = `${insight.type}-${insight.publicId}`;
    setDismissed((previous) => {
      const next = [...previous, key];
      localStorage.setItem(DISMISSED_INSIGHTS_KEY, JSON.stringify(next));
      return next;
    });
  };

  const visibleInsights = (insights.data ?? []).filter(
    (insight) => !dismissed.includes(`${insight.type}-${insight.publicId}`)
  );

  const activeCount = events.filter((event) => !event.finalized).length;
  const finalizedCount = events.length - activeCount;
  const totalResponses = events.reduce((sum, event) => sum + (event.respondentCount || 0), 0);
  const withDeadline = events.filter((event) => event.deadline && !event.finalized).length;

  const tabs: { id: TabId; label: string; count: number }[] = [
    { id: 'active', label: 'Active', count: activeCount },
    { id: 'finalized', label: 'Finalized', count: finalizedCount },
    { id: 'all', label: 'All', count: events.length },
  ];

  const filtered = useMemo(() => {
    const sorted = [...events].sort((a, b) => {
      const recent = (value: string | null) => (value ? Date.parse(value) : 0);
      if (tab === 'active') {
        const aDeadline = a.deadline ? Date.parse(a.deadline) : Number.POSITIVE_INFINITY;
        const bDeadline = b.deadline ? Date.parse(b.deadline) : Number.POSITIVE_INFINITY;
        if (aDeadline !== bDeadline) return aDeadline - bDeadline;
        return recent(b.createdAt) - recent(a.createdAt);
      }
      if (tab === 'finalized') return recent(b.finalizedAt) - recent(a.finalizedAt);
      return recent(b.createdAt) - recent(a.createdAt);
    });
    if (tab === 'all') return sorted;
    return sorted.filter((event) => (tab === 'finalized' ? event.finalized : !event.finalized));
  }, [events, tab]);

  const retry = () => {
    if (useTokenFallback) {
      if (tokenList.length > 0) hostEvents.refetch();
      else myEvents.refetch();
    } else {
      myEvents.refetch();
    }
  };

  const showList = !loading && !error;

  return (
    <div className="mx-auto max-w-4xl px-4 py-8 sm:py-12">
      <header className="flex flex-wrap items-start justify-between gap-4">
        <div className="min-w-0">
          <p className="eyebrow">Goblin Scheduler</p>
          <h1 className="mt-2 font-display text-3xl tracking-tight text-cream sm:text-4xl">Your events</h1>
          <p className="mt-1 text-sm text-silver">Everything you host, one link each.</p>
          {showList && events.length > 0 && (
            <p className="mt-2 text-xs text-silver-dim">
              {events.length} {events.length === 1 ? 'event' : 'events'}
              <span aria-hidden="true"> · </span>
              {totalResponses} {totalResponses === 1 ? 'response' : 'responses'}
              {withDeadline > 0 && (
                <>
                  <span aria-hidden="true"> · </span>
                  {withDeadline} with a deadline
                </>
              )}
            </p>
          )}
        </div>
        <Button variant="primary" onClick={() => navigate('/create')} className="shrink-0">
          <svg className="h-4 w-4" fill="none" viewBox="0 0 24 24" stroke="currentColor" strokeWidth={2} aria-hidden="true">
            <path strokeLinecap="round" strokeLinejoin="round" d="M12 4.5v15m7.5-7.5h-15" />
          </svg>
          New event
        </Button>
      </header>

      {visibleInsights.length > 0 && (
        <div className="mt-5 flex items-center gap-2 overflow-x-auto pb-1" aria-label="Insights">
          {visibleInsights.map((insight) => {
            const key = `${insight.type}-${insight.publicId}`;
            return (
              <div
                key={key}
                className="flex shrink-0 items-center gap-2 rounded-full border border-line bg-cream/[0.03] py-1 pl-3 pr-1"
              >
                <span className={`h-1.5 w-1.5 rounded-full ${SEVERITY_DOT[insight.severity] ?? 'bg-silver-dim'}`} aria-hidden="true" />
                {insight.actionUrl ? (
                  <Link
                    to={insight.actionUrl}
                    className="text-xs font-medium text-cream-muted transition-colors hover:text-cream"
                  >
                    {insight.title}
                  </Link>
                ) : (
                  <span className="text-xs font-medium text-cream-muted">{insight.title}</span>
                )}
                <button
                  type="button"
                  onClick={() => dismissInsight(insight)}
                  aria-label={`Dismiss ${insight.title}`}
                  className="rounded-full p-1 text-silver-dim transition-colors hover:bg-cream/[0.06] hover:text-cream"
                >
                  <svg className="h-3 w-3" fill="none" viewBox="0 0 24 24" stroke="currentColor" strokeWidth={2} aria-hidden="true">
                    <path strokeLinecap="round" strokeLinejoin="round" d="M6 18L18 6M6 6l12 12" />
                  </svg>
                </button>
              </div>
            );
          })}
        </div>
      )}

      <div className="mt-6">
        {loading ? (
          <DashboardSkeleton />
        ) : error ? (
          <ErrorMessage title="Couldn't load your events" message={error} onRetry={retry} />
        ) : events.length === 0 ? (
          <div className="panel">
            <EmptyState
              icon="📭"
              title="No events yet"
              description="Events you create will appear here for easy access."
              action={
                <Button variant="primary" onClick={() => navigate('/create')}>
                  Create your first event
                </Button>
              }
            />
          </div>
        ) : (
          <>
            <div className="flex items-center gap-1 border-b border-line" role="group" aria-label="Filter events">
              {tabs.map((item) => {
                const selected = tab === item.id;
                return (
                  <button
                    key={item.id}
                    type="button"
                    onClick={() => setTab(item.id)}
                    aria-pressed={selected}
                    className={`-mb-px flex items-center gap-2 border-b-2 px-3 py-2.5 text-sm font-medium transition-colors ${
                      selected
                        ? 'border-cream text-cream'
                        : 'border-transparent text-silver hover:text-cream'
                    }`}
                  >
                    {item.label}
                    <span
                      className={`rounded-full px-1.5 py-0.5 text-[10px] tabular-nums ${
                        selected ? 'bg-cream/10 text-cream' : 'bg-cream/[0.05] text-silver-dim'
                      }`}
                    >
                      {item.count}
                    </span>
                  </button>
                );
              })}
            </div>

            <div className="mt-3 space-y-2.5">
              {filtered.length === 0 ? (
                <div className="panel px-6 py-10 text-center">
                  <p className="text-sm text-cream-muted">
                    {tab === 'active'
                      ? 'Nothing active. Every event is finalized.'
                      : tab === 'finalized'
                        ? 'No finalized events yet.'
                        : 'No events yet.'}
                  </p>
                  {tab !== 'all' && (
                    <button
                      type="button"
                      onClick={() => setTab('all')}
                      className="mt-3 text-xs font-medium text-cream underline decoration-line-strong underline-offset-4 transition-colors hover:decoration-cream"
                    >
                      Show all events
                    </button>
                  )}
                </div>
              ) : (
                filtered.map((event) => {
                  const closed = Boolean(event.deadline) && Date.now() > Date.parse(event.deadline!);
                  return (
                    <Link
                      key={event.hostToken}
                      to={`/host/${event.hostToken}`}
                      className="panel panel-hover group flex items-center gap-3 p-4 sm:p-5"
                    >
                      <div className="min-w-0 flex-1">
                        <div className="flex flex-wrap items-center gap-2">
                          <span className="truncate text-[15px] font-medium text-cream">{event.title}</span>
                          {event.finalized && <Pill tone="jade">Finalized</Pill>}
                          {!event.finalized && closed && <Pill>Closed</Pill>}
                        </div>
                        <p className="mt-1 truncate text-xs text-silver-dim">{eventMeta(event)}</p>
                      </div>
                      <svg
                        className="h-4 w-4 shrink-0 text-silver-dim transition-all group-hover:translate-x-0.5 group-hover:text-cream"
                        fill="none"
                        viewBox="0 0 24 24"
                        stroke="currentColor"
                        strokeWidth={1.5}
                        aria-hidden="true"
                      >
                        <path strokeLinecap="round" strokeLinejoin="round" d="M8.25 4.5l7.5 7.5-7.5 7.5" />
                      </svg>
                    </Link>
                  );
                })
              )}
            </div>
          </>
        )}
      </div>
    </div>
  );
}
