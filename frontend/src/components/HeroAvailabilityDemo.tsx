import { Fragment, ReactNode, useState } from 'react';

const DAYS = ['Thu', 'Fri', 'Sat', 'Sun'];
const TIMES = ['6:00 PM', '7:00 PM', '8:00 PM', '9:00 PM'];

// Seeded "other guests" interest per cell, so the demo has a believable
// group signal before the visitor adds their own answer.
const GROUP_BASE = [
  [3, 1, 0, 2],
  [2, 4, 1, 0],
  [0, 2, 4, 1],
  [1, 0, 2, 3],
];

import { CYCLE_ORDER, nextWeight, STATE_META } from '../availability';

function heat(score: number): string {
  if (score >= 4.5) return 'bg-cream/[0.22]';
  if (score >= 3.5) return 'bg-cream/[0.15]';
  if (score >= 2.5) return 'bg-cream/[0.09]';
  if (score >= 1.5) return 'bg-cream/[0.055]';
  if (score >= 0.5) return 'bg-cream/[0.03]';
  return 'bg-cream/[0.015]';
}

export default function HeroAvailabilityDemo() {
  const [answers, setAnswers] = useState<Record<string, number>>({});

  const cycle = (key: string) => {
    setAnswers((prev) => ({ ...prev, [key]: nextWeight(prev[key]) }));
  };

  let best = { day: DAYS[0], time: TIMES[0], score: -1 };
  let answered = 0;

  DAYS.forEach((day, d) => {
    TIMES.forEach((time, t) => {
      const key = `${d}-${t}`;
      const mine = answers[key] ?? 0;
      if (answers[key] !== undefined) answered += 1;
      const score = GROUP_BASE[t][d] + mine;
      if (score > best.score) best = { day, time, score };
    });
  });

  return (
    <div className="panel shadow-raised p-5 sm:p-6">
      <div className="flex items-start justify-between gap-4">
        <div>
          <p className="eyebrow">Live preview</p>
          <h2 className="font-display text-xl sm:text-2xl text-cream mt-1 leading-tight">Friday game night</h2>
          <p className="text-xs text-silver-dim mt-1">6 guests · this week</p>
        </div>
        <div className="flex -space-x-2 shrink-0" aria-hidden="true">
          {['AR', 'JM', 'SK'].map((initials) => (
            <span
              key={initials}
              className="w-7 h-7 rounded-full bg-charcoal-light border border-void text-[10px] font-medium text-cream-muted flex items-center justify-center"
            >
              {initials}
            </span>
          ))}
          <span className="w-7 h-7 rounded-full bg-charcoal border border-void text-[10px] font-medium text-silver-dim flex items-center justify-center">
            +3
          </span>
        </div>
      </div>

      <div className="mt-5 grid gap-1" style={{ gridTemplateColumns: '3.2rem repeat(4, minmax(0, 1fr))' }}>
        <span aria-hidden="true" />
        {DAYS.map((day) => (
          <span key={day} className="text-center text-[11px] text-silver-dim pb-1">
            {day}
          </span>
        ))}

        {TIMES.map((time, t) => (
          <Fragment key={time}>
            <span className="text-[11px] text-silver-dim flex items-center pr-1">{time}</span>
            {DAYS.map((day, d) => {
              const key = `${d}-${t}`;
              const weight = answers[key];
              const meta = weight === undefined ? undefined : STATE_META[weight];
              const score = GROUP_BASE[t][d] + (weight ?? 0);
              const isBest = day === best.day && time === best.time;

              return (
                <button
                  key={key}
                  type="button"
                  onClick={() => cycle(key)}
                  aria-label={`${day} ${time}: ${score} guest${score === 1 ? '' : 's'} free, your answer ${meta ? meta.label : 'not set'}`}
                  className={`h-10 rounded-md border text-[13px] leading-none flex items-center justify-center transition-colors duration-150 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-cream/70 focus-visible:ring-offset-1 focus-visible:ring-offset-void ${
                    meta ? meta.cell : `${heat(score)} border-line hover:border-line-strong`
                  } ${isBest ? 'ring-1 ring-cream/45' : ''}`}
                >
                  {meta ? meta.glyph : ''}
                </button>
              );
            })}
          </Fragment>
        ))}
      </div>

      <div className="mt-4 flex flex-wrap items-center gap-x-4 gap-y-1.5 text-[11px] text-silver-dim">
        {CYCLE_ORDER.map((weight) => (
          <span key={weight} className="inline-flex items-center gap-1.5">
            <span className={`w-4 h-4 rounded-sm border text-[10px] leading-none flex items-center justify-center ${STATE_META[weight].cell}`} aria-hidden="true">
              {STATE_META[weight].glyph}
            </span>
            {STATE_META[weight].label}
          </span>
        ))}
      </div>

      <div className="mt-5 pt-4 border-t border-line flex items-end justify-between gap-4">
        <div>
          <p className="eyebrow">Top pick</p>
          <p className="text-sm text-cream mt-0.5">
            {best.day} · {best.time}
          </p>
        </div>
        <div className="text-right">
          <p className="eyebrow">Your marks</p>
          <p className="text-sm text-cream-muted mt-0.5">{answered} of 16</p>
        </div>
      </div>
    </div>
  );
}
