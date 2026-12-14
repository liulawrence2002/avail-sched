import { useParams, useNavigate } from 'react-router-dom';
import { useEffect, useState, useCallback, useRef, ReactNode } from 'react';
import {
  getHostResults,
  getEvent,
  finalizeEvent,
  getIcsUrl,
  updateEvent,
  getEventNotes,
  saveEventNotes,
  getGoogleAuthUrl,
  addEventToCalendar,
  nudgeNonRespondents,
  generatePrepNotes,
  getAgentActions,
  getAIStatus,
} from '../api';
import type { ResultsResponse, EventDetailResponse, NoteResponse, AgentAction, SlotResultDto } from '../types';
import { useLocalStorage } from '../hooks';
import { useAppState } from '../hooks/useAppState';
import Card from '../components/Card';
import Button from '../components/Button';
import Input from '../components/Input';
import ErrorMessage from '../components/ErrorMessage';
import LoadingState from '../components/LoadingState';
import EmptyState from '../components/EmptyState';
import EventCommentsPanel from '../components/EventCommentsPanel';
import SmartSuggestModal from '../components/SmartSuggestModal';
import AIChatPanel from '../components/AIChatPanel';
import FollowupDraftModal from '../components/FollowupDraftModal';

interface EditData {
  title: string;
  description?: string;
  location?: string;
  meetingUrl?: string;
}

const SECONDARY_LINK =
  'inline-flex h-9 items-center justify-center gap-2 rounded-lg border border-line bg-charcoal-light px-3 text-sm font-medium text-cream transition-colors hover:border-line-strong hover:bg-[#2B2721] focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-cream/70 focus-visible:ring-offset-2 focus-visible:ring-offset-void';

function formatSlotLocal(isoString: string, timezone: string) {
  const d = new Date(isoString);
  const dateStr = d.toLocaleDateString('en-US', {
    timeZone: timezone,
    weekday: 'long',
    month: 'long',
    day: 'numeric',
  });
  const timeStr = d.toLocaleTimeString('en-US', {
    timeZone: timezone,
    hour: '2-digit',
    minute: '2-digit',
  });
  return { dateStr, timeStr };
}

function CountBadge({ count }: { count: number }) {
  return (
    <span className="inline-flex h-5 min-w-[1.25rem] items-center justify-center rounded-md border border-line bg-cream/[0.04] px-1.5 text-[11px] font-medium tabular-nums text-silver-dim">
      {count}
    </span>
  );
}

function SectionTitle({ id, title, count, action }: { id?: string; title: string; count?: number; action?: ReactNode }) {
  return (
    <div className="mb-3 flex items-center justify-between gap-3">
      <h2 id={id} className="flex items-center gap-2 font-display text-lg text-cream">
        {title}
        {typeof count === 'number' && <CountBadge count={count} />}
      </h2>
      {action}
    </div>
  );
}

function CountChip({ glyph, glyphClass, value, label }: { glyph: string; glyphClass: string; value: number; label: string }) {
  return (
    <span className="inline-flex items-center gap-1 rounded-md border border-line bg-cream/[0.03] px-1.5 py-0.5 text-[11px] tabular-nums text-silver-dim">
      <span className={glyphClass} aria-hidden="true">{glyph}</span>
      <span className="font-medium text-cream-muted">{value}</span>
      {label}
    </span>
  );
}

function AttendeeChips({ names, tone }: { names: string[]; tone: 'yes' | 'no' }) {
  if (names.length === 0) return null;
  const shown = names.slice(0, 3);
  const rest = names.slice(3);
  const toneClass =
    tone === 'yes'
      ? 'border-emerald/25 bg-emerald/10 text-jade'
      : 'border-ruby/25 bg-ruby/10 text-crimson';
  const glyph = tone === 'yes' ? '✓' : '✕';

  return (
    <div className="flex flex-wrap items-center gap-1">
      {shown.map((name) => (
        <span key={name} className={`inline-flex items-center gap-1 rounded-md border px-1.5 py-0.5 text-[11px] ${toneClass}`}>
          <span aria-hidden="true">{glyph}</span>
          <span className="max-w-[9rem] truncate">{name}</span>
        </span>
      ))}
      {rest.length > 0 && (
        <span
          className="inline-flex items-center rounded-md border border-line bg-cream/[0.03] px-1.5 py-0.5 text-[11px] text-silver-dim"
          title={rest.join(', ')}
          aria-label={`${rest.length} more: ${rest.join(', ')}`}
        >
          +{rest.length}
        </span>
      )}
    </div>
  );
}

interface SlotCardProps {
  slot: SlotResultDto;
  timezone: string;
  isBest: boolean;
  isFinalized: boolean;
  locked: boolean;
  picking: boolean;
  primaryEnabled: boolean;
  onPick: () => void;
}

function SlotCard({ slot, timezone, isBest, isFinalized, locked, picking, primaryEnabled, onPick }: SlotCardProps) {
  const { dateStr, timeStr } = formatSlotLocal(slot.slotStartUtc, timezone);
  const percent = Math.max(0, Math.min(100, slot.percentOfMax || 0));

  return (
    <Card
      padding="md"
      border="subtle"
      shadow="stage"
      className={isFinalized ? 'bg-gold/[0.04] ring-1 ring-gold/40' : ''}
    >
      <div className="flex flex-col justify-between gap-4 sm:flex-row sm:items-start">
        <div className="min-w-0 flex-1">
          <div className="flex flex-wrap items-baseline gap-x-2 gap-y-1">
            <span className="font-display text-xl tabular-nums text-cream">{timeStr}</span>
            <span className="text-sm text-silver">{dateStr}</span>
            {isFinalized ? (
              <span className="rounded-md border border-gold/30 bg-gold/10 px-1.5 py-0.5 text-[10px] font-semibold uppercase tracking-widest text-gold">
                Selected
              </span>
            ) : isBest ? (
              <span className="rounded-md border border-line-strong bg-cream/[0.06] px-1.5 py-0.5 text-[10px] font-semibold uppercase tracking-widest text-cream-muted">
                Top pick
              </span>
            ) : null}
          </div>

          <div className="mt-2.5 flex flex-wrap items-center gap-1.5">
            <CountChip glyph="✓" glyphClass="text-jade" value={slot.yesCount || 0} label="yes" />
            <CountChip glyph="~" glyphClass="text-sapphire-bright" value={slot.maybeCount || 0} label="maybe" />
            <CountChip glyph="…" glyphClass="text-cream-muted" value={slot.bribeCount || 0} label="if needed" />
            <CountChip glyph="×" glyphClass="text-crimson" value={slot.noCount || 0} label="no" />
          </div>

          <div className="mt-3 flex items-center gap-2">
            <div className="h-1 flex-1 overflow-hidden rounded-full bg-charcoal-light" aria-hidden="true">
              <div
                className={`h-full rounded-full ${isBest ? 'bg-cream/70' : 'bg-emerald-muted'}`}
                style={{ width: `${percent}%` }}
              />
            </div>
            <span className="w-9 text-right text-[11px] tabular-nums text-silver-dim">{percent}%</span>
          </div>

          {(slot.canAttend?.length > 0 || slot.cannotAttend?.length > 0) && (
            <div className="mt-3 space-y-1.5">
              {slot.canAttend?.length > 0 && <AttendeeChips names={slot.canAttend} tone="yes" />}
              {slot.cannotAttend?.length > 0 && <AttendeeChips names={slot.cannotAttend} tone="no" />}
            </div>
          )}
        </div>

        {!locked && (
          <div className="shrink-0 sm:pt-1">
            <Button
              variant={isBest && primaryEnabled ? 'primary' : 'ghost'}
              size="sm"
              onClick={onPick}
              loading={picking}
              className="w-full sm:w-auto"
            >
              {isBest ? 'Pick this time' : 'Pick'}
            </Button>
          </div>
        )}
      </div>
    </Card>
  );
}

export default function HostWorkspacePage() {
  const { hostToken } = useParams<{ hostToken: string }>();
  const navigate = useNavigate();
  const { showError } = useAppState();

  const [event, setEvent] = useState<EventDetailResponse | null>(null);
  const [results, setResults] = useState<ResultsResponse | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [finalizingSlot, setFinalizingSlot] = useState<string | null>(null);
  const failedSlotRef = useRef<string | null>(null);
  const [googleUserId] = useLocalStorage<string | null>('goblin_google_user_id', null);
  const [addingToCalendar, setAddingToCalendar] = useState(false);
  const [calendarLink, setCalendarLink] = useState<string | null>(null);
  const [showSuggestions, setShowSuggestions] = useState(false);
  const [nudging, setNudging] = useState(false);
  const [nudgeSent, setNudgeSent] = useState(0);
  const [finalizeError, setFinalizeError] = useState<string | null>(null);
  const [copied, setCopied] = useState<'event' | 'results' | null>(null);
  const [editing, setEditing] = useState(false);
  const [editData, setEditData] = useState<EditData | null>(null);
  const [saving, setSaving] = useState(false);
  const [saveError, setSaveError] = useState<string | null>(null);
  const [notes, setNotes] = useState<NoteResponse | null>(null);
  const [notesOpen, setNotesOpen] = useState(false);
  const [notesDraft, setNotesDraft] = useState('');
  const [savingNotes, setSavingNotes] = useState(false);
  const [showChat, setShowChat] = useState(false);
  const [showFollowup, setShowFollowup] = useState(false);
  const [generatingPrep, setGeneratingPrep] = useState(false);
  const [agentActions, setAgentActions] = useState<AgentAction[]>([]);
  const [showAgentLog, setShowAgentLog] = useState(false);
  const [aiAvailable, setAiAvailable] = useState(false);

  const loadData = useCallback(async () => {
    if (!hostToken) return;
    setLoading(true);
    setError(null);

    const resultsRes = await getHostResults(hostToken);
    if (!resultsRes.ok) {
      setError(resultsRes.error?.message || 'Failed to load host workspace');
      showError(resultsRes.error?.message || 'Failed to load host workspace');
      setLoading(false);
      return;
    }

    setResults(resultsRes.data!);

    if (resultsRes.data?.publicId) {
      const [eventRes, notesRes, aiStatusRes, agentRes] = await Promise.all([
        getEvent(resultsRes.data.publicId),
        getEventNotes(resultsRes.data.publicId),
        getAIStatus(),
        getAgentActions(hostToken),
      ]);
      if (eventRes.ok) {
        setEvent(eventRes.data!);
      }
      if (notesRes.ok && notesRes.data) {
        setNotes(notesRes.data);
        setNotesDraft(notesRes.data.content);
      } else {
        setNotes(null);
        setNotesDraft('');
      }
      if (aiStatusRes.ok) {
        setAiAvailable(aiStatusRes.data?.available || false);
      }
      if (agentRes.ok) {
        setAgentActions(agentRes.data || []);
      }
    }

    setLoading(false);
  }, [hostToken, showError]);

  useEffect(() => {
    loadData();
  }, [loadData]);

  const handleCopyLink = async () => {
    if (!event?.publicId) return;
    const url = `${window.location.origin}/e/${event.publicId}`;
    try {
      await navigator.clipboard.writeText(url);
      setCopied('event');
      setTimeout(() => setCopied(null), 2000);
    } catch {
      // fallback ignored
    }
  };

  const handleCopyResults = async () => {
    if (!event?.publicId) return;
    const url = `${window.location.origin}/e/${event.publicId}/results`;
    try {
      await navigator.clipboard.writeText(url);
      setCopied('results');
      setTimeout(() => setCopied(null), 2000);
    } catch {
      // fallback ignored
    }
  };

  const handleFinalize = async (slotStartUtc: string) => {
    if (!results?.publicId || !hostToken) return;
    if (!window.confirm('Pick this time? This finalizes the event for everyone.')) return;

    setFinalizingSlot(slotStartUtc);
    setFinalizeError(null);

    const res = await finalizeEvent(results.publicId, slotStartUtc, hostToken);
    setFinalizingSlot(null);

    if (!res.ok) {
      failedSlotRef.current = slotStartUtc;
      setFinalizeError(res.error?.message || 'Failed to finalize');
      showError(res.error?.message || 'Failed to finalize');
      return;
    }

    failedSlotRef.current = null;
    loadData();
  };

  const openEditor = () => {
    if (!event) return;
    setEditData({
      title: event.title,
      description: event.description ?? '',
      location: event.location ?? '',
      meetingUrl: event.meetingUrl ?? '',
    });
    setSaveError(null);
    setEditing(true);
  };

  const closeEditor = () => {
    setEditing(false);
    setEditData(null);
    setSaveError(null);
  };

  const handleSaveEvent = async () => {
    if (!hostToken || !event) return;
    setSaving(true);
    setSaveError(null);
    const payload = {
      title: editData?.title ?? event.title,
      description: (editData?.description ?? event.description) || undefined,
      timezone: event.timezone,
      slotMinutes: event.slotMinutes,
      durationMinutes: event.durationMinutes,
      startDate: event.startDate,
      endDate: event.endDate,
      dailyStartTime: event.dailyStartTime,
      dailyEndTime: event.dailyEndTime,
      location: (editData?.location ?? event.location) || undefined,
      meetingUrl: (editData?.meetingUrl ?? event.meetingUrl) || undefined,
      resultsVisibility: event.resultsVisibility,
    };
    const res = await updateEvent(hostToken, payload);
    setSaving(false);
    if (!res.ok) {
      setSaveError(res.error?.message || 'Failed to save changes');
      return;
    }
    closeEditor();
    loadData();
  };

  if (loading) {
    return (
      <div className="max-w-4xl mx-auto px-4 py-12">
        <LoadingState message="Preparing your command center..." />
      </div>
    );
  }

  if (error) {
    return (
      <div className="max-w-4xl mx-auto px-4 py-12">
        <ErrorMessage
          title="Host workspace not found"
          message={error}
          onRetry={loadData}
        />
      </div>
    );
  }

  if (!results) {
    return (
      <div className="max-w-4xl mx-auto px-4 py-12">
        <EmptyState
          icon="🦎"
          title="Nothing to see here"
          description="Your host workspace appears to be empty."
        />
      </div>
    );
  }

  const { topSlots, finalSelection, participantCount, respondentCount, timezone, publicId } = results;
  const icsUrl = getIcsUrl(publicId);
  const sortedSlots = [...(topSlots ?? [])].sort((a, b) => (b.score || 0) - (a.score || 0));
  const maxPercent = sortedSlots[0]?.percentOfMax || 100;
  const responsePercent =
    participantCount > 0 ? Math.min(100, Math.round((respondentCount / participantCount) * 100)) : 0;
  const finalSlot = finalSelection ? formatSlotLocal(finalSelection.slotStartUtc, timezone) : null;
  const notesPreview = notes?.content.split('\n').find((line) => line.trim().length > 0) ?? '';

  const handleNudge = async () => {
    if (!hostToken || !publicId) return;
    setNudging(true);
    const res = await nudgeNonRespondents(publicId, hostToken);
    if (res.ok) {
      setNudgeSent(res.data!.sent);
      setTimeout(() => setNudgeSent(0), 3000);
    } else {
      showError(res.error?.message || 'Failed to nudge participants');
    }
    setNudging(false);
  };

  const handleConnectGoogle = async () => {
    const res = await getGoogleAuthUrl();
    if (res.ok && res.data?.url) {
      window.open(res.data.url, '_blank');
    } else {
      showError('Google Calendar integration is not configured');
    }
  };

  const handleAddToCalendar = async () => {
    if (!hostToken || !googleUserId) return;
    setAddingToCalendar(true);
    const res = await addEventToCalendar(publicId, hostToken, googleUserId);
    if (res.ok && res.data?.calendarLink) {
      setCalendarLink(res.data.calendarLink);
    } else {
      showError(res.error?.message || 'Failed to add to calendar');
    }
    setAddingToCalendar(false);
  };

  const handleGeneratePrep = async () => {
    if (!hostToken) return;
    setGeneratingPrep(true);
    const res = await generatePrepNotes(hostToken);
    setGeneratingPrep(false);
    if (res.ok && res.data?.content) {
      setNotesDraft(res.data.content);
      setNotesOpen(true);
    } else {
      showError('Failed to generate prep notes');
    }
  };

  const handleSaveNotes = async () => {
    if (!hostToken) return;
    setSavingNotes(true);
    const res = await saveEventNotes(hostToken, notesDraft);
    setSavingNotes(false);
    if (res.ok) {
      setNotes(res.data!);
      setNotesOpen(false);
    } else {
      showError(res.error?.message || 'Failed to save notes');
    }
  };

  return (
    <div className="mx-auto max-w-4xl px-4 py-8 sm:py-12">
      <Card padding="lg" shadow="stage" className="mb-6">
        <div className="flex flex-col gap-5">
          <div className="flex flex-col justify-between gap-4 sm:flex-row sm:items-start">
            <div className="min-w-0">
              <p className="eyebrow">Host workspace</p>
              <h1 className="mt-1 font-display text-2xl tracking-tight text-cream sm:text-3xl">
                {event?.title || 'Your event'}
              </h1>
              {event?.description && (
                <p className="mt-1 max-w-xl text-sm leading-relaxed text-silver">{event.description}</p>
              )}
              {(event?.location || event?.meetingUrl) && (
                <div className="mt-3 flex flex-wrap items-center gap-2">
                  {event.location && (
                    <span className="inline-flex items-center gap-1.5 rounded-md border border-line bg-cream/[0.03] px-2.5 py-1 text-xs text-cream-muted">
                      <svg className="h-3.5 w-3.5 text-silver-dim" fill="none" viewBox="0 0 24 24" stroke="currentColor" strokeWidth={2} aria-hidden="true">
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
                      className="inline-flex items-center gap-1.5 rounded-md border border-line bg-cream/[0.03] px-2.5 py-1 text-xs text-cream-muted transition-colors hover:border-line-strong hover:text-cream"
                    >
                      <svg className="h-3.5 w-3.5 text-silver-dim" fill="none" viewBox="0 0 24 24" stroke="currentColor" strokeWidth={2} aria-hidden="true">
                        <path strokeLinecap="round" strokeLinejoin="round" d="M15 10l4.553-2.276A1 1 0 0121 8.618v6.764a1 1 0 01-1.447.894L15 14M5 18h8a2 2 0 002-2V8a2 2 0 00-2-2H5a2 2 0 00-2 2v8a2 2 0 002 2z" />
                      </svg>
                      Join meeting
                    </a>
                  )}
                </div>
              )}
            </div>

            <div className="flex flex-wrap gap-2 sm:max-w-[20rem] sm:justify-end">
              <Button variant="secondary" size="sm" onClick={handleCopyLink}>
                {copied === 'event' ? '✓ Link copied' : 'Copy event link'}
              </Button>
              <Button variant="ghost" size="sm" onClick={handleCopyResults}>
                {copied === 'results' ? '✓ Results link copied' : 'Copy results link'}
              </Button>
              {event && (
                <Button variant="ghost" size="sm" onClick={openEditor}>
                  Edit details
                </Button>
              )}
            </div>
          </div>

          <div className="border-t border-line pt-4">
            <div className="mb-2 flex flex-wrap items-center justify-between gap-x-4 gap-y-1">
              <p className="text-xs text-silver-dim">
                <span className="text-sm font-medium tabular-nums text-cream">{respondentCount}</span> of {participantCount} invited responded
              </p>
              <div className="flex items-center gap-3">
                {!finalSelection && respondentCount < participantCount && (
                  <Button variant="ghost" size="sm" onClick={handleNudge} disabled={nudging}>
                    <span aria-live="polite">
                      {nudging ? 'Sending…' : nudgeSent > 0 ? `${nudgeSent} reminded` : 'Nudge non-respondents'}
                    </span>
                  </Button>
                )}
                <span className="text-xs tabular-nums text-silver-dim">{responsePercent}%</span>
              </div>
            </div>
            <div
              className="h-1.5 w-full overflow-hidden rounded-full bg-charcoal-light"
              role="progressbar"
              aria-label="Response progress"
              aria-valuemin={0}
              aria-valuemax={100}
              aria-valuenow={responsePercent}
            >
              <div
                className="h-full rounded-full bg-cream/60 transition-all duration-500"
                style={{ width: `${responsePercent}%` }}
              />
            </div>
          </div>
        </div>
      </Card>

      {finalSelection && finalSlot && (
        <Card padding="md" border="emerald" className="mb-6 bg-emerald/[0.06]">
          <div className="flex flex-col justify-between gap-4 sm:flex-row sm:items-center">
            <div>
              <div className="flex items-center gap-2">
                <span className="flex h-5 w-5 items-center justify-center rounded-full bg-emerald/20 text-[10px] text-jade" aria-hidden="true">✓</span>
                <span className="text-[11px] font-semibold uppercase tracking-[0.18em] text-jade">Final time</span>
              </div>
              <div className="mt-1 font-display text-lg text-cream">
                {finalSlot.dateStr} at {finalSlot.timeStr}
              </div>
            </div>
            <div className="flex flex-wrap gap-2">
              <a href={icsUrl} download className={SECONDARY_LINK}>
                Download .ICS
              </a>
              {!googleUserId && (
                <Button variant="ghost" size="sm" onClick={handleConnectGoogle}>
                  Connect Google Calendar
                </Button>
              )}
              {googleUserId && !calendarLink && (
                <Button variant="ghost" size="sm" loading={addingToCalendar} onClick={handleAddToCalendar}>
                  Add to Google Calendar
                </Button>
              )}
              {calendarLink && (
                <a href={calendarLink} target="_blank" rel="noopener noreferrer" className={SECONDARY_LINK}>
                  Open in Google Calendar
                </a>
              )}
              {aiAvailable && (
                <Button variant="ghost" size="sm" loading={generatingPrep} onClick={handleGeneratePrep}>
                  Generate prep notes
                </Button>
              )}
              {aiAvailable && (
                <Button variant="ghost" size="sm" onClick={() => setShowFollowup(true)}>
                  Draft follow-up
                </Button>
              )}
            </div>
          </div>
        </Card>
      )}

      {editing && event && (
        <Card padding="lg" shadow="stage" className="mb-6">
          <SectionTitle title="Edit details" />
          <div className="space-y-4">
            <Input
              label="Title"
              value={editData?.title ?? ''}
              onChange={(e) => setEditData((prev) => (prev ? { ...prev, title: e.target.value } : prev))}
              placeholder="Event title"
            />
            <div>
              <label htmlFor="edit-description" className="mb-1.5 block text-sm font-medium text-cream-muted">
                Description
              </label>
              <textarea
                id="edit-description"
                value={editData?.description ?? ''}
                onChange={(e) => setEditData((prev) => (prev ? { ...prev, description: e.target.value } : prev))}
                rows={3}
                placeholder="What is this event about?"
                className="field resize-none"
              />
            </div>
            <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
              <Input
                label="Location"
                value={editData?.location ?? ''}
                onChange={(e) => setEditData((prev) => (prev ? { ...prev, location: e.target.value } : prev))}
                placeholder="Where, or leave blank"
              />
              <Input
                label="Meeting URL"
                type="url"
                value={editData?.meetingUrl ?? ''}
                onChange={(e) => setEditData((prev) => (prev ? { ...prev, meetingUrl: e.target.value } : prev))}
                placeholder="https://"
              />
            </div>
            {saveError && <ErrorMessage variant="inline" message={saveError} />}
            <div className="flex justify-end gap-2 pt-1">
              <Button variant="ghost" onClick={closeEditor}>
                Cancel
              </Button>
              <Button variant="primary" loading={saving} onClick={handleSaveEvent}>
                Save changes
              </Button>
            </div>
          </div>
        </Card>
      )}

      <section aria-labelledby="times-heading" className="mb-6">
        <SectionTitle
          id="times-heading"
          title="Top times"
          count={sortedSlots.length}
          action={
            !finalSelection && sortedSlots.length > 0 ? (
              <Button variant="ghost" size="sm" onClick={() => setShowSuggestions(true)}>
                Smart suggest
              </Button>
            ) : undefined
          }
        />
        {sortedSlots.length > 0 ? (
          <div className="space-y-3">
            {sortedSlots.map((slot, index) => (
              <SlotCard
                key={slot.slotStartUtc}
                slot={slot}
                timezone={timezone}
                isBest={index === 0 && (slot.percentOfMax || 0) > 0}
                isFinalized={finalSelection?.slotStartUtc === slot.slotStartUtc}
                locked={!!finalSelection}
                picking={finalizingSlot === slot.slotStartUtc}
                primaryEnabled={!editing}
                onPick={() => handleFinalize(slot.slotStartUtc)}
              />
            ))}
          </div>
        ) : (
          <div className="rounded-xl border border-dashed border-line px-4 py-8 text-center text-sm text-silver-dim">
            No candidate times yet.
          </div>
        )}
      </section>

      {finalizeError && (
        <div className="mb-6">
          <ErrorMessage
            variant="inline"
            message={finalizeError}
            onRetry={() => {
              const slot = failedSlotRef.current;
              if (slot) handleFinalize(slot);
            }}
          />
        </div>
      )}

      <Card padding="md" className="mb-6">
        <SectionTitle
          title="Agenda & notes"
          action={
            <Button variant="ghost" size="sm" onClick={() => setNotesOpen((o) => !o)}>
              {notesOpen ? 'Close' : notes ? 'Edit' : 'Add'}
            </Button>
          }
        />
        {!notesOpen && (
          notes ? (
            <p className="truncate text-sm leading-relaxed text-cream-muted" title={notes.content}>
              {notesPreview || 'Empty notes'}
            </p>
          ) : (
            <p className="text-sm text-silver-dim">No agenda or notes yet.</p>
          )
        )}
        {notesOpen && (
          <div className="space-y-3">
            <label htmlFor="agenda-notes" className="sr-only">Agenda and notes</label>
            <textarea
              id="agenda-notes"
              value={notesDraft}
              onChange={(e) => setNotesDraft(e.target.value)}
              placeholder="Add agenda items, notes, or discussion points…"
              rows={6}
              className="field resize-none"
            />
            <div className="flex justify-end gap-2">
              <Button
                variant="ghost"
                size="sm"
                onClick={() => {
                  setNotesOpen(false);
                  setNotesDraft(notes?.content || '');
                }}
              >
                Cancel
              </Button>
              <Button variant="primary" size="sm" loading={savingNotes} onClick={handleSaveNotes}>
                Save notes
              </Button>
            </div>
          </div>
        )}
      </Card>

      <div className="mb-6">
        <EventCommentsPanel publicId={publicId} hostToken={hostToken} title={event?.title} />
      </div>

      {agentActions.length > 0 && (
        <section className="mb-6" aria-label="Agent activity">
          <button
            type="button"
            onClick={() => setShowAgentLog((o) => !o)}
            aria-expanded={showAgentLog}
            className="flex w-full items-center justify-between gap-3 text-left"
          >
            <span className="flex items-center gap-2 font-display text-lg text-cream">
              Agent activity
              <CountBadge count={agentActions.length} />
            </span>
            <svg
              className={`h-4 w-4 text-silver-dim transition-transform ${showAgentLog ? 'rotate-90' : ''}`}
              fill="none"
              viewBox="0 0 24 24"
              stroke="currentColor"
              strokeWidth={2}
              aria-hidden="true"
            >
              <path strokeLinecap="round" strokeLinejoin="round" d="M9 5l7 7-7 7" />
            </svg>
          </button>
          {showAgentLog && (
            <div className="mt-3 space-y-2">
              {agentActions.map((action) => (
                <Card key={action.id} padding="sm" border="subtle" className="bg-charcoal/30">
                  <div className="flex items-center justify-between gap-3">
                    <span className="text-xs font-medium capitalize text-cream">
                      {action.actionType?.replace(/_/g, ' ')}
                    </span>
                    <span className="shrink-0 text-[10px] tabular-nums text-silver-dim">
                      {new Date(action.createdAt).toLocaleString()}
                    </span>
                  </div>
                  {action.result && <p className="mt-1 text-xs leading-relaxed text-silver">{action.result}</p>}
                </Card>
              ))}
            </div>
          )}
        </section>
      )}

      <div className="mt-8 flex flex-wrap items-center gap-2 border-t border-line pt-5">
        <Button variant="ghost" size="sm" onClick={() => navigate(`/e/${publicId}`)}>
          View public page
        </Button>
        <Button variant="ghost" size="sm" onClick={() => navigate(`/e/${publicId}/results`)}>
          View results page
        </Button>
        <Button variant="ghost" size="sm" onClick={loadData}>
          Refresh
        </Button>
      </div>

      {showSuggestions && (
        <SmartSuggestModal
          hostToken={hostToken!}
          timezone={timezone}
          onClose={() => setShowSuggestions(false)}
          onPick={(slotUtc) => {
            setShowSuggestions(false);
            handleFinalize(slotUtc);
          }}
        />
      )}

      {aiAvailable && (
        <button
          type="button"
          onClick={() => setShowChat(true)}
          className="fixed bottom-6 right-6 z-40 flex h-12 w-12 items-center justify-center rounded-full border border-line-strong bg-charcoal-light text-cream shadow-raised transition-colors hover:bg-[#2B2721]"
          aria-label="Open AI assistant"
          title="AI assistant"
        >
          <svg className="h-5 w-5" fill="none" viewBox="0 0 24 24" stroke="currentColor" strokeWidth={1.8} aria-hidden="true">
            <path strokeLinecap="round" strokeLinejoin="round" d="M8 10h.01M12 10h.01M16 10h.01M9 16H5a2 2 0 01-2-2V6a2 2 0 012-2h14a2 2 0 012 2v8a2 2 0 01-2 2h-5l-5 5v-5z" />
          </svg>
        </button>
      )}

      {showChat && (
        <AIChatPanel hostToken={hostToken!} onClose={() => setShowChat(false)} />
      )}

      {showFollowup && (
        <FollowupDraftModal hostToken={hostToken!} onClose={() => setShowFollowup(false)} />
      )}
    </div>
  );
}
