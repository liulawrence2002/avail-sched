import { STATE_META } from '../availability';

interface AvailabilityGridProps {
  slots: string[];
  availabilityMap: Record<string, number>;
  onCycleSlot: (slotUtc: string) => void;
  timezone: string;
}

interface DayColumn {
  key: string;
  weekday: string;
  date: string;
}

function dayKey(iso: string, timezone: string): string {
  return new Date(iso).toLocaleDateString('en-CA', {
    timeZone: timezone,
    year: 'numeric',
    month: '2-digit',
    day: '2-digit',
  });
}

function timeKey(iso: string, timezone: string): string {
  return new Date(iso).toLocaleTimeString('en-GB', {
    timeZone: timezone,
    hour: '2-digit',
    minute: '2-digit',
    hour12: false,
  });
}

function timeLabel(iso: string, timezone: string): string {
  return new Date(iso).toLocaleTimeString('en-US', {
    timeZone: timezone,
    hour: 'numeric',
    minute: '2-digit',
  });
}

function dayLabel(iso: string, timezone: string): { weekday: string; date: string } {
  const d = new Date(iso);
  return {
    weekday: d.toLocaleDateString('en-US', { timeZone: timezone, weekday: 'short' }),
    date: d.toLocaleDateString('en-US', { timeZone: timezone, month: 'short', day: 'numeric' }),
  };
}

export default function AvailabilityGrid({ slots, availabilityMap, onCycleSlot, timezone }: AvailabilityGridProps) {
  const days: DayColumn[] = [];
  const times: string[] = [];
  const cells = new Map<string, string>();

  for (const slot of slots) {
    const dk = dayKey(slot, timezone);
    const tk = timeKey(slot, timezone);
    if (!days.some((d) => d.key === dk)) {
      const label = dayLabel(slot, timezone);
      days.push({ key: dk, ...label });
    }
    if (!times.includes(tk)) times.push(tk);
    cells.set(`${dk}|${tk}`, slot);
  }

  times.sort();

  return (
    <div className="w-full">
      <div
        className="grid gap-1"
        style={{ gridTemplateColumns: `3.6rem repeat(${Math.max(days.length, 1)}, minmax(0, 1fr))` }}
      >
        <span className="text-[11px] text-silver-dim self-end pb-1.5" aria-hidden="true">Time</span>
        {days.map((day) => (
          <span key={day.key} className="text-center pb-1.5 leading-tight">
            <span className="block text-[11px] font-medium text-cream-muted">{day.weekday}</span>
            <span className="block text-[10px] text-silver-dim">{day.date}</span>
          </span>
        ))}

        {times.map((time) => (
          <div key={time} className="contents">
            <span className="text-[11px] text-silver-dim flex items-center pr-1 tabular-nums">{time}</span>
            {days.map((day) => {
              const slot = cells.get(`${day.key}|${time}`);
              if (!slot) {
                return <span key={`${day.key}-${time}`} className="h-10 rounded-md border border-transparent" aria-hidden="true" />;
              }
              const weight = availabilityMap[slot];
              const meta = weight === undefined ? undefined : STATE_META[weight];
              const label = meta ? meta.label : 'Not answered';

              return (
                <button
                  key={slot}
                  type="button"
                  onClick={() => onCycleSlot(slot)}
                  aria-label={`${day.weekday} ${day.date} ${time}: ${label}`}
                  className={`h-10 rounded-md border text-[13px] leading-none flex items-center justify-center transition-colors duration-150 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-cream/70 focus-visible:ring-offset-1 focus-visible:ring-offset-void ${
                    meta
                      ? meta.cell
                      : 'bg-ink border-line text-silver-dim hover:border-line-strong hover:bg-cream/[0.03]'
                  }`}
                >
                  {meta ? meta.glyph : '·'}
                  <span className="sr-only">
                    {day.weekday} {day.date} {time}: {label}
                  </span>
                </button>
              );
            })}
          </div>
        ))}
      </div>
    </div>
  );
}
