import { useParams, useNavigate } from 'react-router-dom';
import { useEffect, useState, useCallback } from 'react';
import { getEvent, joinParticipant, getAvailability, saveAvailability } from '../api';
import type { EventDetailResponse } from '../types';
import EventCommentsPanel from '../components/EventCommentsPanel';
import { useAppState } from '../hooks/useAppState';
import { useLocalStorage } from '../hooks';
import Button from '../components/Button';
import Input from '../components/Input';
import Card from '../components/Card';
import ErrorMessage from '../components/ErrorMessage';
import LoadingState from '../components/LoadingState';
import EmptyState from '../components/EmptyState';
import AvailabilityGrid from '../components/AvailabilityGrid';

import { AVAILABILITY_STATES, nextWeight, STATE_META } from '../availability';

function formatSlotLocal(isoString: string, timezone: string) {
  const d = new Date(isoString);
  const dateStr = d.toLocaleDateString('en-US', {
    timeZone: timezone,
    weekday: 'short',
    month: 'short',
    day: 'numeric',
  });
  const timeStr = d.toLocaleTimeString('en-US', {
    timeZone: timezone,
    hour: '2-digit',
    minute: '2-digit',
  });
  return { dateStr, timeStr };
}

export default function PublicEventPage() {
  const { publicId } = useParams<{ publicId: string }>();
  const navigate = useNavigate();
  const { showError } = useAppState();

  const [event, setEvent] = useState<EventDetailResponse | null>(null);
  const [eventLoading, setEventLoading] = useState(true);
  const [eventError, setEventError] = useState<string | null>(null);

  const tokenKey = `goblin_participant_${publicId}`;
  const [storedToken, setStoredToken] = useLocalStorage<string | null>(tokenKey, null);

  const [step, setStep] = useState<'join' | 'availability'>(storedToken ? 'availability' : 'join');
  const [displayName, setDisplayName] = useState('');
  const [email, setEmail] = useState('');
  const [joining, setJoining] = useState(false);
  const [joinError, setJoinError] = useState<string | null>(null);
  const [nameError, setNameError] = useState('');

  // Sparse on purpose: a slot is only here once the guest (or their saved
  // answers) put an answer there. Untouched slots are never saved as "no".
  const [selections, setSelections] = useState<Record<string, number>>({});
  const [saving, setSaving] = useState(false);
  const [saveError, setSaveError] = useState<string | null>(null);
  const [saveSuccess, setSaveSuccess] = useState(false);
  const [availLoading, setAvailLoading] = useState(false);

  useEffect(() => {
    if (!publicId) return;
    const pid: string = publicId;
    let cancelled = false;
    async function load() {
      setEventLoading(true);
      setEventError(null);
      const res = await getEvent(pid);
      if (cancelled) return;
      if (!res.ok) {
        setEventError(res.error?.message || 'Failed to load event');
      } else {
        setEvent(res.data!);
      }
      setEventLoading(false);
    }
    load();
    return () => {
      cancelled = true;
    };
  }, [publicId]);

  useEffect(() => {
    if (!storedToken || !publicId || !event) return;
    const pid: string = publicId;
    const token: string = storedToken;
    let cancelled = false;
    async function loadAvail() {
      setAvailLoading(true);
      const res = await getAvailability(pid, token);
      if (cancelled) return;
      if (res.ok && res.data?.items) {
        const next: Record<string, number> = {};
        res.data.items.forEach((item) => {
          next[item.slotStartUtc] = item.weight;
        });
        setSelections(next);
      }
      setAvailLoading(false);
    }
    loadAvail();
    return () => {
      cancelled = true;
    };
  }, [storedToken, publicId, event]);

  const handleJoin = async () => {
    if (!publicId) return;
    if (!displayName.trim()) {
      setNameError('Please enter your name');
      return;
    }
    setNameError('');
    setJoining(true);
    setJoinError(null);

    const res = await joinParticipant(publicId, { displayName: displayName.trim(), email: email.trim() || undefined });
    if (!res.ok) {
      setJoinError(res.error?.message || 'Failed to join');
      showError(res.error?.message || 'Failed to join');
      setJoining(false);
      return;
    }

    setStoredToken(res.data!.participantToken);
    setSelections({});
    setJoining(false);
    setStep('availability');
  };

  const cycleSlot = useCallback((slotStartUtc: string) => {
    setSelections((prev) => {
      const next = nextWeight(prev[slotStartUtc]);
      return { ...prev, [slotStartUtc]: next };
    });
    setSaveSuccess(false);
  }, []);

  const handleSave = async () => {
    if (!publicId) return;
    const token = storedToken;
    if (!token) {
      setStep('join');
      return;
    }

    setSaving(true);
    setSaveError(null);
    setSaveSuccess(false);

    const items = Object.entries(selections).map(([slotStartUtc, weight]) => ({
      slotStartUtc,
      weight,
    }));

    const res = await saveAvailability(publicId, token, { items });
    setSaving(false);

    if (!res.ok) {
      setSaveError(res.error?.message || 'Failed to save');
      showError(res.error?.message || 'Failed to save');
      return;
    }

    setSaveSuccess(true);
    setTimeout(() => setSaveSuccess(false), 3000);
  };

  const handleSwitchUser = () => {
    setStoredToken(null);
    setSelections({});
    setSaveError(null);
    setSaveSuccess(false);
    setStep('join');
  };

  if (eventLoading) {
    return (
      <div className="max-w-3xl mx-auto px-4 py-12">
        <LoadingState message="The goblins are fetching your event..." />
      </div>
    );
  }

  if (eventError) {
    return (
      <div className="max-w-3xl mx-auto px-4 py-12">
        <ErrorMessage title="Event not found" message={eventError} onRetry={() => window.location.reload()} />
      </div>
    );
  }

  if (!event) {
    return (
      <div className="max-w-3xl mx-auto px-4 py-12">
        <EmptyState
          icon="🦎"
          title="Event vanished into the void"
          description="We couldn't find this event. It may have expired or the link is incorrect."
          action={
            <Button variant="primary" onClick={() => navigate('/create')}>
              Create a new event
            </Button>
          }
        />
      </div>
    );
  }

  const sortedSlots = [...(event.candidateSlotsUtc || [])].sort(
    (a, b) => new Date(a).getTime() - new Date(b).getTime()
  );
  const markedCount = sortedSlots.filter((slot) => selections[slot] !== undefined).length;

  return (
    <div className="max-w-3xl mx-auto px-4 py-8 sm:py-12">
      <header className="mb-8">
        <p className="eyebrow">You&apos;re invited</p>
        <h1 className="font-display text-3xl sm:text-4xl text-cream mt-2 tracking-tight leading-tight">{event.title}</h1>
        {event.description && <p className="text-sm text-silver leading-relaxed mt-2 max-w-xl">{event.description}</p>}

        <div className="flex flex-wrap items-center gap-2 mt-4">
          {event.location && (
            <span className="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-md bg-cream/[0.03] border border-line text-xs text-cream-muted">
              <svg className="w-3.5 h-3.5 text-silver-dim" fill="none" viewBox="0 0 24 24" stroke="currentColor" strokeWidth={2} aria-hidden="true">
                <path strokeLinecap="round" strokeLinejoin="round" d="M17.657 16.657L13.414 20.9a1.998 1.998 0 01-2.827 0l-4.244-4.243a8 8 0 1111.314 0z" />
                <path strokeLinecap="round" strokeLinejoin="round" d="M15 11a3 3 0 11-6 0 3 3 0 016 0z" />
              </svg>
              {event.location}
            </span>
          )}
          {event.meetingUrl && (
            <a
              href={event.meetingUrl}
              target="_blank"
              rel="noopener noreferrer"
              className="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-md bg-cream/[0.03] border border-line text-xs text-cream-muted hover:text-cream hover:border-line-strong transition-colors"
            >
              <svg className="w-3.5 h-3.5" fill="none" viewBox="0 0 24 24" stroke="currentColor" strokeWidth={2} aria-hidden="true">
                <path strokeLinecap="round" strokeLinejoin="round" d="M15 10l4.553-2.276A1 1 0 0121 8.618v6.764a1 1 0 01-1.447.894L15 14M5 18h8a2 2 0 002-2V8a2 2 0 00-2-2H5a2 2 0 00-2 2v8a2 2 0 002 2z" />
              </svg>
              Join meeting
            </a>
          )}
          <span className="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-md bg-cream/[0.03] border border-line text-xs text-silver-dim">
            {sortedSlots.length} candidate time{sortedSlots.length !== 1 ? 's' : ''}
            <span aria-hidden="true">·</span>
            {event.durationMinutes} min
            <span aria-hidden="true">·</span>
            {event.timezone}
          </span>
        </div>
      </header>

      <Card padding="lg" border="default" shadow="stage">
        {step === 'join' && (
          <div className="space-y-5">
            <div>
              <h2 className="font-display text-xl text-cream">Join this event</h2>
              <p className="text-sm text-silver mt-1">Enter your name so the host knows who you are.</p>
            </div>

            <Input
              label="Your name"
              value={displayName}
              onChange={(e) => {
                setDisplayName(e.target.value);
                if (nameError) setNameError('');
              }}
              error={nameError}
              placeholder="e.g., Gandalf the Grey"
              required
              autoComplete="name"
            />

            <Input
              label="Email (optional)"
              type="email"
              value={email}
              onChange={(e) => setEmail(e.target.value)}
              hint="Only used to send you a reminder if the host shares it."
              placeholder="you@example.com"
              autoComplete="email"
            />

            {joinError && <ErrorMessage variant="inline" message={joinError} />}

            <div className="flex flex-col-reverse sm:flex-row sm:items-center sm:justify-between gap-3 pt-4 border-t border-line">
              <Button variant="ghost" size="sm" onClick={() => navigate(`/e/${publicId}/results`)} className="w-full sm:w-auto">
                Skip to results
                <span aria-hidden="true">→</span>
              </Button>
              <Button variant="primary" onClick={handleJoin} loading={joining} className="w-full sm:w-auto">
                Join &amp; mark availability
              </Button>
            </div>
          </div>
        )}

        {step === 'availability' && (
          <div className="space-y-6">
            <div className="flex items-start justify-between gap-4">
              <div>
                <h2 className="font-display text-xl text-cream">Mark your availability</h2>
                <p className="text-sm text-silver mt-1">
                  {displayName ? `Marking as ${displayName}. ` : ''}
                  Tap a slot to cycle: Definitely, Probably, If I must, Nope. Untouched slots are not saved.
                </p>
              </div>
              <Button variant="ghost" size="sm" onClick={handleSwitchUser} className="shrink-0">
                Not you? Switch
              </Button>
            </div>

            <div className="flex flex-wrap items-center gap-2" aria-label="Availability states">
              {AVAILABILITY_STATES.map((meta) => (
                  <span
                    key={meta.weight}
                    className="inline-flex items-center gap-1.5 px-2 py-1 rounded-md border border-line bg-cream/[0.02] text-xs text-cream-muted"
                  >
                    <span className={`${meta.chip} leading-none`} aria-hidden="true">{meta.glyph}</span>
                    {meta.label}
                  </span>
                ))}
            </div>

            <div className="rounded-xl border border-line bg-void/40 p-3 sm:p-4">
              <AvailabilityGrid
                slots={sortedSlots}
                availabilityMap={selections}
                onCycleSlot={cycleSlot}
                timezone={event.timezone}
              />
            </div>

            <div className="flex flex-wrap items-center justify-between gap-2 text-xs text-silver-dim">
              <span>
                {markedCount} of {sortedSlots.length} slot{sortedSlots.length !== 1 ? 's' : ''} marked
              </span>
              {availLoading && <span>Loading your previous answers…</span>}
            </div>

            {saveError && <ErrorMessage variant="inline" message={saveError} />}
            {saveSuccess && (
              <div role="status" className="flex items-center gap-2 text-sm text-jade bg-emerald/10 border border-emerald/25 rounded-lg px-3 py-2">
                <svg className="h-4 w-4" fill="none" viewBox="0 0 24 24" stroke="currentColor" strokeWidth={2} aria-hidden="true">
                  <path strokeLinecap="round" strokeLinejoin="round" d="M5 13l4 4L19 7" />
                </svg>
                Availability saved
              </div>
            )}

            <div className="flex flex-col-reverse sm:flex-row sm:items-center sm:justify-between gap-3 pt-5 border-t border-line">
              <Button variant="ghost" size="sm" onClick={() => navigate(`/e/${publicId}/results`)} className="w-full sm:w-auto">
                See results
                <span aria-hidden="true">→</span>
              </Button>
              <Button variant="primary" onClick={handleSave} loading={saving} success={saveSuccess} className="w-full sm:w-auto">
                Save availability
              </Button>
            </div>
          </div>
        )}
      </Card>

      {storedToken && (
        <div className="mt-6">
          <EventCommentsPanel publicId={publicId!} participantToken={storedToken} title={event.title} />
        </div>
      )}
    </div>
  );
}
