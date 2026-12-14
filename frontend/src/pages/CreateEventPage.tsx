import { useEffect, useMemo, useState } from 'react';
import { type ReactNode } from 'react';
import { useNavigate } from 'react-router-dom';
import {
  createEvent,
  listTemplates,
  createTemplate,
  deleteTemplate,
  getAIStatus,
  parseRecurrence,
  createEventSeries,
} from '../api';
import { saveHostToken } from './DashboardPage';
import { useAppState } from '../hooks/useAppState';
import type { EventTemplate } from '../types';
import Button from '../components/Button';
import Input from '../components/Input';
import ErrorMessage from '../components/ErrorMessage';
import NLParseBanner from '../components/NLParseBanner';

const SLOT_SIZES = [15, 30, 60];
// Mirrors the backend's accepted durations. Options are further filtered to
// the ones divisible by the chosen slot size.
const DURATION_CHOICES = [30, 60, 90];

const FALLBACK_TIMEZONES = [
  'UTC',
  'America/New_York',
  'America/Chicago',
  'America/Denver',
  'America/Los_Angeles',
  'America/Sao_Paulo',
  'Europe/London',
  'Europe/Berlin',
  'Europe/Paris',
  'Europe/Madrid',
  'Europe/Warsaw',
  'Asia/Kolkata',
  'Asia/Shanghai',
  'Asia/Tokyo',
  'Asia/Singapore',
  'Australia/Sydney',
  'Pacific/Auckland',
];

function toMinutes(time: string): number {
  const [hours, minutes] = time.split(':').map(Number);
  return (hours || 0) * 60 + (minutes || 0);
}

function formatDuration(minutes: number): string {
  if (minutes < 60) return `${minutes} min`;
  const hours = Math.floor(minutes / 60);
  const rest = minutes % 60;
  return rest === 0 ? `${hours} hr` : `${hours} hr ${rest} min`;
}

function allowedDurations(slotMinutes: number): number[] {
  return DURATION_CHOICES.filter((duration) => duration % slotMinutes === 0);
}

function normalizeDuration(duration: number, slotMinutes: number): number {
  const allowed = allowedDurations(slotMinutes);
  if (allowed.includes(duration)) return duration;
  return allowed.find((option) => option >= duration) ?? allowed[allowed.length - 1] ?? 60;
}

interface SectionProps {
  index: string;
  id: string;
  title: string;
  hint?: string;
  children: ReactNode;
}

function Section({ index, id, title, hint, children }: SectionProps) {
  return (
    <section className="p-5 sm:p-7" aria-labelledby={id}>
      <div className="mb-5">
        <div className="flex items-baseline gap-3">
          <span className="eyebrow tabular-nums" aria-hidden="true">{index}</span>
          <h2 id={id} className="font-display text-xl tracking-tight text-cream">{title}</h2>
        </div>
        {hint && <p className="mt-1.5 text-xs leading-relaxed text-silver-dim">{hint}</p>}
      </div>
      <div className="space-y-5">{children}</div>
    </section>
  );
}

interface ToggleRowProps {
  id: string;
  checked: boolean;
  onChange: (checked: boolean) => void;
  label: string;
  hint?: string;
  disabled?: boolean;
  badge?: ReactNode;
}

function ToggleRow({ id, checked, onChange, label, hint, disabled = false, badge }: ToggleRowProps) {
  return (
    <label
      htmlFor={id}
      className={`flex items-start gap-3 rounded-lg border border-line bg-ink/40 px-4 py-3 transition-colors ${
        disabled ? 'cursor-not-allowed opacity-60' : 'cursor-pointer hover:border-line-strong'
      }`}
    >
      <input
        id={id}
        type="checkbox"
        checked={checked}
        disabled={disabled}
        onChange={(event) => onChange(event.target.checked)}
        className="mt-0.5 h-4 w-4 shrink-0 accent-gold"
      />
      <span className="min-w-0">
        <span className="flex flex-wrap items-center gap-2 text-sm text-cream">
          {label}
          {badge}
        </span>
        {hint && <span className="mt-0.5 block text-xs leading-relaxed text-silver-dim">{hint}</span>}
      </span>
    </label>
  );
}

function AiBadge() {
  return (
    <span className="rounded border border-line px-1.5 py-0.5 text-[9px] font-bold uppercase tracking-widest text-cream-muted">
      AI
    </span>
  );
}

function SlotSizeControl({ value, onChange }: { value: number; onChange: (value: number) => void }) {
  return (
    <fieldset>
      <legend className="mb-1.5 text-sm font-medium text-cream-muted">Slot size</legend>
      <div className="inline-flex rounded-lg border border-line bg-ink p-0.5">
        {SLOT_SIZES.map((size) => (
          <label key={size}>
            <input
              type="radio"
              name="slotMinutes"
              value={size}
              checked={value === size}
              onChange={() => onChange(size)}
              className="peer sr-only"
            />
            <span className="block cursor-pointer rounded-md px-4 py-1.5 text-sm text-silver transition-colors hover:text-cream-muted peer-checked:bg-charcoal-light peer-checked:text-cream peer-checked:shadow-product peer-focus-visible:ring-2 peer-focus-visible:ring-cream/60">
              {size} min
            </span>
          </label>
        ))}
      </div>
    </fieldset>
  );
}

const VISIBILITY_OPTIONS = [
  {
    value: 'aggregate_public',
    title: 'Public aggregate',
    description: 'Guests see the ranked tally. Individual answers stay anonymous.',
  },
  {
    value: 'host_only',
    title: 'Host only',
    description: 'Only you see the results. Guests just mark their availability.',
  },
] as const;

export default function CreateEventPage() {
  const navigate = useNavigate();
  const { showError } = useAppState();

  const [loading, setLoading] = useState(false);
  const [apiError, setApiError] = useState<string | null>(null);

  const [title, setTitle] = useState('');
  const [description, setDescription] = useState('');
  const [titleError, setTitleError] = useState('');

  const detectedTimezone = useMemo(() => Intl.DateTimeFormat().resolvedOptions().timeZone, []);
  const [timezone, setTimezone] = useState(detectedTimezone);
  const [slotMinutes, setSlotMinutes] = useState(30);
  const [durationMinutes, setDurationMinutes] = useState(60);
  const [startDate, setStartDate] = useState('');
  const [endDate, setEndDate] = useState('');
  const [dailyStartTime, setDailyStartTime] = useState('09:00');
  const [dailyEndTime, setDailyEndTime] = useState('18:00');
  const [resultsVisibility, setResultsVisibility] = useState('aggregate_public');
  const [location, setLocation] = useState('');
  const [meetingUrl, setMeetingUrl] = useState('');
  const [deadline, setDeadline] = useState('');
  const [autoFinalize, setAutoFinalize] = useState(false);
  const [agentEnabled, setAgentEnabled] = useState(false);

  const [recurrenceEnabled, setRecurrenceEnabled] = useState(false);
  const [recurrenceText, setRecurrenceText] = useState('');
  const [recurrenceDates, setRecurrenceDates] = useState<{ startDate: string; endDate: string }[]>([]);
  const [parsingRecurrence, setParsingRecurrence] = useState(false);

  const [scheduleErrors, setScheduleErrors] = useState<Record<string, string>>({});

  const [aiAvailable, setAiAvailable] = useState<boolean | null>(null);

  const [templates, setTemplates] = useState<EventTemplate[]>([]);
  const [templateName, setTemplateName] = useState('');
  const [savingTemplate, setSavingTemplate] = useState(false);
  const [templateSaved, setTemplateSaved] = useState(false);

  useEffect(() => {
    getAIStatus().then((result) => {
      if (result.ok) setAiAvailable(result.data?.available ?? false);
    });
    listTemplates().then((result) => {
      if (result.ok) setTemplates(result.data || []);
    });
  }, []);

  const timezoneOptions = useMemo(() => {
    let supported: string[] | undefined;
    try {
      supported = (Intl as unknown as { supportedValuesOf?: (key: string) => string[] }).supportedValuesOf?.('timeZone');
    } catch {
      supported = undefined;
    }
    const zones = new Set<string>(supported && supported.length > 0 ? supported : FALLBACK_TIMEZONES);
    zones.add(detectedTimezone);
    if (timezone) zones.add(timezone);
    return Array.from(zones).sort((a, b) => a.localeCompare(b));
  }, [detectedTimezone, timezone]);

  const durationOptions = useMemo(() => allowedDurations(slotMinutes), [slotMinutes]);

  const slotSummary = useMemo(() => {
    const datesFilled = Boolean(startDate && endDate);
    const rangeValid = datesFilled && endDate >= startDate;
    const days = rangeValid
      ? Math.round((Date.parse(`${endDate}T00:00:00`) - Date.parse(`${startDate}T00:00:00`)) / 86_400_000) + 1
      : 0;
    const windowMinutes = toMinutes(dailyEndTime) - toMinutes(dailyStartTime);
    const perDay = windowMinutes > 0 ? Math.floor(windowMinutes / slotMinutes) : 0;
    return { datesFilled, rangeValid, days, windowMinutes, perDay, slots: days * perDay };
  }, [startDate, endDate, dailyStartTime, dailyEndTime, slotMinutes]);

  const summaryText = useMemo(() => {
    if (!slotSummary.datesFilled) return 'Pick a start and end date to see your slot count.';
    if (!slotSummary.rangeValid) return 'End date must be on or after the start date.';
    if (slotSummary.windowMinutes <= 0) return 'Daily end must be after the daily start.';
    if (slotSummary.perDay === 0) return `The daily window is shorter than one ${slotMinutes}-min slot.`;
    return `${slotSummary.slots} slots over ${slotSummary.days} ${slotSummary.days === 1 ? 'day' : 'days'} · ${formatDuration(durationMinutes)} each`;
  }, [slotSummary, slotMinutes, durationMinutes]);

  const hasErrors = Boolean(titleError) || Object.values(scheduleErrors).some(Boolean);

  const handleSlotChange = (nextSlot: number) => {
    setSlotMinutes(nextSlot);
    setDurationMinutes((previous) => normalizeDuration(previous, nextSlot));
    setScheduleErrors((previous) => ({ ...previous, durationMinutes: '' }));
  };

  const handleDeadlineChange = (value: string) => {
    setDeadline(value);
    if (!value) setAutoFinalize(false);
  };

  const applyTemplate = (template: EventTemplate) => {
    const nextSlot = template.slotMinutes ?? slotMinutes;
    if (template.slotMinutes) setSlotMinutes(nextSlot);
    if (template.durationMinutes) setDurationMinutes(normalizeDuration(template.durationMinutes, nextSlot));
    if (template.timezone) setTimezone(template.timezone);
    if (template.dailyStartTime) setDailyStartTime(template.dailyStartTime);
    if (template.dailyEndTime) setDailyEndTime(template.dailyEndTime);
    if (template.resultsVisibility) setResultsVisibility(template.resultsVisibility);
    if (template.location) setLocation(template.location);
    if (template.meetingUrl) setMeetingUrl(template.meetingUrl);
    setTemplateSaved(false);
  };

  const handleDeleteTemplate = async (template: EventTemplate) => {
    const result = await deleteTemplate(template.id);
    if (result.ok) setTemplates((previous) => previous.filter((item) => item.id !== template.id));
  };

  const handleSaveTemplate = async () => {
    const name = templateName.trim();
    if (!name) return;
    setSavingTemplate(true);
    const result = await createTemplate({
      name,
      description: description.trim() || undefined,
      timezone,
      slotMinutes: Number(slotMinutes),
      durationMinutes: Number(durationMinutes),
      dailyStartTime,
      dailyEndTime,
      resultsVisibility,
      location: location.trim() || undefined,
      meetingUrl: meetingUrl.trim() || undefined,
    });
    if (result.ok) {
      setTemplates((previous) => [result.data!, ...previous]);
      setTemplateName('');
      setTemplateSaved(true);
    }
    setSavingTemplate(false);
  };

  const validateTitle = (): boolean => {
    const trimmed = title.trim();
    if (!trimmed) {
      setTitleError('Event title is required');
      return false;
    }
    if (trimmed.length < 2) {
      setTitleError('Title must be at least 2 characters');
      return false;
    }
    setTitleError('');
    return true;
  };

  const validateSchedule = (): boolean => {
    const errors: Record<string, string> = {};
    if (!startDate) errors.startDate = 'Start date is required';
    if (!endDate) errors.endDate = 'End date is required';
    if (startDate && endDate && endDate < startDate) {
      errors.endDate = 'End date must be on or after start date';
    }
    if (!dailyStartTime) errors.dailyStartTime = 'Daily start time is required';
    if (!dailyEndTime) errors.dailyEndTime = 'Daily end time is required';
    if (dailyStartTime && dailyEndTime && dailyEndTime <= dailyStartTime) {
      errors.dailyEndTime = 'Daily end time must be after start time';
    }
    if (durationMinutes % slotMinutes !== 0) {
      errors.durationMinutes = `Duration must be divisible by slot size (${slotMinutes} min)`;
    }
    setScheduleErrors(errors);
    return Object.keys(errors).length === 0;
  };

  const handleNLParsed = (parsed: Record<string, unknown>) => {
    if (parsed.title) setTitle(parsed.title as string);
    if (parsed.description) setDescription(parsed.description as string);
    if (parsed.startDate) setStartDate(parsed.startDate as string);
    if (parsed.endDate) setEndDate(parsed.endDate as string);
    if (parsed.dailyStartTime) setDailyStartTime(parsed.dailyStartTime as string);
    if (parsed.dailyEndTime) setDailyEndTime(parsed.dailyEndTime as string);
    const nextSlot = parsed.slotMinutes ? Number(parsed.slotMinutes) : slotMinutes;
    if (parsed.slotMinutes) setSlotMinutes(nextSlot);
    if (parsed.durationMinutes) setDurationMinutes(normalizeDuration(Number(parsed.durationMinutes), nextSlot));
    if (parsed.location) setLocation(parsed.location as string);
    if (parsed.meetingUrl) setMeetingUrl(parsed.meetingUrl as string);
  };

  const handleParseRecurrence = async () => {
    if (!recurrenceText.trim()) return;
    setParsingRecurrence(true);
    const result = await parseRecurrence(recurrenceText.trim(), timezone);
    setParsingRecurrence(false);
    if (result.ok && result.data?.dates) {
      setRecurrenceDates(result.data.dates);
    }
  };

  const handleSubmit = async () => {
    if (loading) return;
    // Run both so a single click surfaces every problem on the page, not just
    // the first section's.
    const titleValid = validateTitle();
    const scheduleValid = validateSchedule();
    if (!titleValid || !scheduleValid) return;

    setLoading(true);
    setApiError(null);

    const eventData = {
      title: title.trim(),
      description: description.trim() || undefined,
      timezone,
      slotMinutes: Number(slotMinutes),
      durationMinutes: Number(durationMinutes),
      startDate,
      endDate,
      dailyStartTime,
      dailyEndTime,
      location: location.trim() || undefined,
      meetingUrl: meetingUrl.trim() || undefined,
      resultsVisibility,
      deadline: deadline ? new Date(deadline).toISOString() : undefined,
      autoFinalize: autoFinalize || undefined,
      agentEnabled: agentEnabled || undefined,
    };

    if (recurrenceEnabled && recurrenceDates.length > 0) {
      const seriesResult = await createEventSeries(eventData as unknown as Record<string, unknown>, recurrenceDates);
      setLoading(false);
      if (!seriesResult.ok) {
        const message = seriesResult.error?.message || 'Failed to create event series';
        setApiError(message);
        showError(message);
        return;
      }
      const events = seriesResult.data;
      if (events && events.length > 0) {
        events.forEach((event) => saveHostToken(event.hostToken, `${title.trim()} (series)`));
        navigate(`/host/${events[0].hostToken}`);
      }
      return;
    }

    const result = await createEvent(eventData);

    setLoading(false);

    if (!result.ok) {
      const message = result.error?.message || 'Failed to create event';
      setApiError(message);
      showError(message);
      return;
    }

    const { hostToken } = result.data!;
    saveHostToken(hostToken, title.trim());
    navigate(`/host/${hostToken}`);
  };

  return (
    <div className="mx-auto max-w-3xl px-4 py-8 pb-16 sm:py-12">
      <header className="mb-6">
        <p className="eyebrow">New event</p>
        <h1 className="mt-2 font-display text-3xl tracking-tight text-cream sm:text-4xl">Set the window. Send the link.</h1>
        <p className="mt-2 max-w-lg text-sm leading-relaxed text-silver">
          Pick the days and hours that could work. The goblins turn them into slots your crew can mark.
        </p>
      </header>

      {templates.length > 0 && (
        <div className="mb-6 flex flex-wrap items-center gap-2">
          <span className="eyebrow mr-1">Templates</span>
          {templates.map((template) => (
            <span
              key={template.id}
              className="inline-flex items-center overflow-hidden rounded-full border border-line bg-cream/[0.03] transition-colors hover:border-line-strong"
            >
              <button
                type="button"
                onClick={() => applyTemplate(template)}
                className="py-1.5 pl-3.5 pr-2 text-xs font-medium text-cream-muted transition-colors hover:text-cream"
                title={`${template.dailyStartTime || '09:00'}–${template.dailyEndTime || '18:00'}, ${template.slotMinutes || 30}-min slots`}
              >
                {template.name}
              </button>
              <button
                type="button"
                onClick={() => handleDeleteTemplate(template)}
                aria-label={`Delete template ${template.name}`}
                className="py-1.5 pl-1 pr-3 text-sm leading-none text-silver-dim transition-colors hover:text-crimson"
              >
                ×
              </button>
            </span>
          ))}
        </div>
      )}

      <NLParseBanner onParsed={handleNLParsed} aiAvailable={aiAvailable} />

      <form
        onSubmit={(event) => {
          event.preventDefault();
          handleSubmit();
        }}
        noValidate
      >
        <div className="panel divide-y divide-line">
          <Section index="01" id="basics-heading" title="The basics" hint="A name your guests will recognize in their inbox.">
            <Input
              label="Event title"
              value={title}
              onChange={(event) => {
                setTitle(event.target.value);
                if (titleError) setTitleError('');
              }}
              error={titleError}
              placeholder="e.g., Dragon's Lair Raid Night"
              required
            />

            <div className="flex flex-col gap-1.5">
              <label htmlFor="event-description" className="text-sm font-medium text-cream-muted">
                Description <span className="font-normal text-silver-dim">(optional)</span>
              </label>
              <textarea
                id="event-description"
                value={description}
                onChange={(event) => setDescription(event.target.value)}
                placeholder="What should the crew know before they answer?"
                rows={3}
                className="field min-h-[88px] resize-none"
              />
            </div>
          </Section>

          <Section
            index="02"
            id="window-heading"
            title="The window"
            hint="Every slot inside these days and hours becomes a candidate the crew can mark."
          >
            <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
              <Input
                label="Start date"
                type="date"
                value={startDate}
                onChange={(event) => {
                  setStartDate(event.target.value);
                  setScheduleErrors((previous) => ({ ...previous, startDate: '' }));
                }}
                error={scheduleErrors.startDate}
                required
              />
              <Input
                label="End date"
                type="date"
                min={startDate || undefined}
                value={endDate}
                onChange={(event) => {
                  setEndDate(event.target.value);
                  setScheduleErrors((previous) => ({ ...previous, endDate: '' }));
                }}
                error={scheduleErrors.endDate}
                required
              />
            </div>

            <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
              <Input
                label="Daily start"
                type="time"
                value={dailyStartTime}
                onChange={(event) => {
                  setDailyStartTime(event.target.value);
                  setScheduleErrors((previous) => ({ ...previous, dailyStartTime: '' }));
                }}
                error={scheduleErrors.dailyStartTime}
                required
              />
              <Input
                label="Daily end"
                type="time"
                min={dailyStartTime || undefined}
                value={dailyEndTime}
                onChange={(event) => {
                  setDailyEndTime(event.target.value);
                  setScheduleErrors((previous) => ({ ...previous, dailyEndTime: '' }));
                }}
                error={scheduleErrors.dailyEndTime}
                required
              />
            </div>

            <div className="flex flex-col gap-1.5">
              <label htmlFor="timezone" className="text-sm font-medium text-cream-muted">Timezone</label>
              <select
                id="timezone"
                value={timezone}
                onChange={(event) => setTimezone(event.target.value)}
                className="field"
              >
                {timezoneOptions.map((zone) => (
                  <option key={zone} value={zone}>
                    {zone}
                    {zone === detectedTimezone ? ' (your time)' : ''}
                  </option>
                ))}
              </select>
              <p className="text-xs text-silver-dim">Slots are generated here, then shown to guests in their own time.</p>
            </div>

            <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
              <SlotSizeControl value={slotMinutes} onChange={handleSlotChange} />

              <div className="flex flex-col gap-1.5">
                <label htmlFor="duration" className="text-sm font-medium text-cream-muted">Event length</label>
                <select
                  id="duration"
                  value={durationMinutes}
                  onChange={(event) => {
                    setDurationMinutes(Number(event.target.value));
                    setScheduleErrors((previous) => ({ ...previous, durationMinutes: '' }));
                  }}
                  aria-invalid={Boolean(scheduleErrors.durationMinutes)}
                  aria-describedby={scheduleErrors.durationMinutes ? 'duration-error' : undefined}
                  className={`field ${scheduleErrors.durationMinutes ? 'border-crimson/60' : ''}`}
                >
                  {durationOptions.map((duration) => (
                    <option key={duration} value={duration}>{formatDuration(duration)}</option>
                  ))}
                </select>
                {durationOptions.length === 1 && (
                  <p className="text-xs text-silver-dim">{slotMinutes}-min slots only fit a {durationOptions[0]}-min event.</p>
                )}
                {scheduleErrors.durationMinutes && (
                  <p id="duration-error" className="text-xs text-crimson">{scheduleErrors.durationMinutes}</p>
                )}
              </div>
            </div>
          </Section>

          <Section
            index="03"
            id="visibility-heading"
            title="Who sees what"
            hint="This only controls results. Guests always see the event and their own answers."
          >
            <div className="grid gap-3 sm:grid-cols-2">
              {VISIBILITY_OPTIONS.map((option) => {
                const selected = resultsVisibility === option.value;
                return (
                  <label
                    key={option.value}
                    className={`flex cursor-pointer items-start gap-3 rounded-xl border p-4 transition-colors ${
                      selected ? 'border-line-strong bg-cream/[0.05]' : 'border-line bg-ink/40 hover:border-line-strong'
                    }`}
                  >
                    <input
                      type="radio"
                      name="resultsVisibility"
                      value={option.value}
                      checked={selected}
                      onChange={() => setResultsVisibility(option.value)}
                      className="mt-0.5 h-4 w-4 shrink-0 accent-gold"
                    />
                    <span>
                      <span className="block text-sm font-medium text-cream">{option.title}</span>
                      <span className="mt-0.5 block text-xs leading-relaxed text-silver-dim">{option.description}</span>
                    </span>
                  </label>
                );
              })}
            </div>
          </Section>

          <details className="group">
            <summary className="flex cursor-pointer list-none items-center justify-between gap-4 p-5 transition-colors hover:bg-cream/[0.02] sm:p-7 [&::-webkit-details-marker]:hidden">
              <span className="min-w-0">
                <span className="block text-sm font-medium text-cream">Options</span>
                <span className="mt-0.5 block text-xs text-silver-dim">Location, deadline, AI help, repeats and templates.</span>
              </span>
              <svg
                className="h-4 w-4 shrink-0 text-silver-dim transition-transform duration-200 group-open:rotate-180"
                fill="none"
                viewBox="0 0 24 24"
                stroke="currentColor"
                strokeWidth={1.5}
                aria-hidden="true"
              >
                <path strokeLinecap="round" strokeLinejoin="round" d="M19.5 8.25l-7.5 7.5-7.5-7.5" />
              </svg>
            </summary>

            <div className="space-y-5 border-t border-line px-5 pb-6 pt-5 sm:px-7 sm:pb-7">
              <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
                <Input
                  label="Location (optional)"
                  value={location}
                  onChange={(event) => setLocation(event.target.value)}
                  placeholder="e.g., Conference Room A"
                />
                <Input
                  label="Meeting URL (optional)"
                  type="url"
                  value={meetingUrl}
                  onChange={(event) => setMeetingUrl(event.target.value)}
                  placeholder="https://zoom.us/j/..."
                />
              </div>

              <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
                <div className="flex flex-col gap-1.5">
                  <label htmlFor="deadline" className="text-sm font-medium text-cream-muted">Response deadline (optional)</label>
                  <input
                    id="deadline"
                    type="datetime-local"
                    value={deadline}
                    onChange={(event) => handleDeadlineChange(event.target.value)}
                    className="field"
                  />
                  <p className="text-xs text-silver-dim">Guests can&apos;t answer after this.</p>
                </div>
                <div className="flex flex-col justify-end">
                  <ToggleRow
                    id="auto-finalize"
                    checked={autoFinalize}
                    onChange={setAutoFinalize}
                    disabled={!deadline}
                    label="Auto-finalize at the deadline"
                    hint={deadline ? 'The top slot locks in when time runs out.' : 'Set a deadline to enable.'}
                  />
                </div>
              </div>

              {aiAvailable && (
                <ToggleRow
                  id="agent-enabled"
                  checked={agentEnabled}
                  onChange={setAgentEnabled}
                  label="Enable the AI agent"
                  hint="Lets the goblins draft prep notes and follow-ups for this event."
                  badge={<AiBadge />}
                />
              )}

              {aiAvailable && (
                <div>
                  <ToggleRow
                    id="recurring"
                    checked={recurrenceEnabled}
                    onChange={setRecurrenceEnabled}
                    label="Repeat this event"
                    hint="Describe the cadence and the goblins will work out the dates."
                    badge={<AiBadge />}
                  />
                  {recurrenceEnabled && (
                    <div className="mt-3 space-y-2">
                      <div className="flex gap-2">
                        <input
                          type="text"
                          value={recurrenceText}
                          onChange={(event) => setRecurrenceText(event.target.value)}
                          onKeyDown={(event) => {
                            if (event.key === 'Enter') {
                              event.preventDefault();
                              handleParseRecurrence();
                            }
                          }}
                          placeholder='e.g., "Every other Friday at 3pm for 6 weeks"'
                          aria-label="Recurrence description"
                          className="field flex-1"
                        />
                        <Button
                          variant="goldGhost"
                          size="sm"
                          onClick={handleParseRecurrence}
                          loading={parsingRecurrence}
                          disabled={!recurrenceText.trim()}
                        >
                          Parse
                        </Button>
                      </div>
                      {recurrenceDates.length > 0 && (
                        <div className="space-y-1">
                          <p className="text-xs text-silver-dim">{recurrenceDates.length} occurrences:</p>
                          <div className="flex flex-wrap gap-1">
                            {recurrenceDates.map((date, index) => (
                              <span key={index} className="rounded border border-line bg-cream/[0.04] px-2 py-0.5 text-xs text-cream-muted">
                                {date.startDate}
                                {date.endDate && date.endDate !== date.startDate ? ` → ${date.endDate}` : ''}
                              </span>
                            ))}
                          </div>
                        </div>
                      )}
                    </div>
                  )}
                </div>
              )}

              <div className="rounded-lg border border-line bg-ink/40 p-4">
                <p className="text-sm font-medium text-cream-muted">Save this setup as a template</p>
                <div className="mt-2 flex gap-2">
                  <input
                    type="text"
                    value={templateName}
                    onChange={(event) => {
                      setTemplateName(event.target.value);
                      setTemplateSaved(false);
                    }}
                    placeholder="Template name"
                    aria-label="Template name"
                    className="field flex-1"
                  />
                  <Button
                    variant="secondary"
                    size="sm"
                    onClick={handleSaveTemplate}
                    loading={savingTemplate}
                    disabled={!templateName.trim()}
                  >
                    Save
                  </Button>
                </div>
                {templateSaved && <p className="mt-2 text-xs text-jade">Saved. It&apos;s waiting at the top of this page.</p>}
              </div>
            </div>
          </details>
        </div>

        {apiError && (
          <div className="mt-4">
            <ErrorMessage message={apiError} onRetry={handleSubmit} />
          </div>
        )}

        <div className="sticky bottom-0 z-20 mt-5 border-t border-line bg-void/90 py-3 backdrop-blur-md">
          <div className="flex flex-col gap-2 sm:flex-row sm:items-center sm:justify-between sm:gap-6">
            <div className="min-w-0">
              <p className="truncate text-xs text-silver" aria-live="polite">{summaryText}</p>
              {hasErrors && <p className="text-xs text-crimson">Check the highlighted fields.</p>}
            </div>
            <div className="shrink-0">
              <Button type="submit" variant="primary" loading={loading} className="w-full sm:w-auto">
                {recurrenceEnabled && recurrenceDates.length > 0
                  ? `Create ${recurrenceDates.length} events`
                  : 'Create event'}
              </Button>
            </div>
          </div>
        </div>
      </form>
    </div>
  );
}
