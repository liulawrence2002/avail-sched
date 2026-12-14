import { ReactNode } from 'react';
import { useNavigate } from 'react-router-dom';
import HeroBackground from '../components/HeroBackground';
import HeroAvailabilityDemo from '../components/HeroAvailabilityDemo';
import Button from '../components/Button';

interface Feature {
  title: string;
  desc: string;
  icon: ReactNode;
}

interface Step {
  num: string;
  title: string;
  desc: string;
}

const iconClass = 'w-5 h-5 stroke-current fill-none';
const iconProps = { strokeWidth: 1.5, strokeLinecap: 'round' as const, strokeLinejoin: 'round' as const, 'aria-hidden': true };

export default function LandingPage() {
  const navigate = useNavigate();

  const features: Feature[] = [
    {
      icon: (
        <svg className={iconClass} viewBox="0 0 24 24" {...iconProps}>
          <path d="M15.75 5.25a3 3 0 013 3m3 0a6 6 0 01-7.03 5.91L7.5 21.5H3v-4.5l7.34-7.22A6 6 0 1118.75 8.25z" />
        </svg>
      ),
      title: 'No account required',
      desc: 'Create an event from a link. Guests join with a name, nothing else.',
    },
    {
      icon: (
        <svg className={iconClass} viewBox="0 0 24 24" {...iconProps}>
          <path d="M4 5h16M4 12h16M4 19h16" />
          <path d="M8 3v4M14 10v4M17 17v4" />
        </svg>
      ),
      title: 'Everyone on one grid',
      desc: 'One link for the whole crew. Each person marks their own hours.',
    },
    {
      icon: (
        <svg className={iconClass} viewBox="0 0 24 24" {...iconProps}>
          <path d="M4 19V9m5 10V5m5 14v-7m5 7V8" />
        </svg>
      ),
      title: 'Ranked, not guessed',
      desc: 'Weighted answers surface the slot that actually works, not the loudest voice.',
    },
    {
      icon: (
        <svg className={iconClass} viewBox="0 0 24 24" {...iconProps}>
          <rect x="3.5" y="5" width="17" height="15" rx="2" />
          <path d="M3.5 10h17M8 3v4M16 3v4" />
        </svg>
      ),
      title: 'Out to your calendar',
      desc: 'Finalize a slot and export an ICS file every calendar app understands.',
    },
  ];

  const steps: Step[] = [
    {
      num: '01',
      title: 'Create the event',
      desc: 'Name it, set the days and hours, get a shareable link. No sign-up wall.',
    },
    {
      num: '02',
      title: 'Send one link',
      desc: 'Everyone marks availability from their phone. The grid keeps it in one place.',
    },
    {
      num: '03',
      title: 'Pick the winner',
      desc: 'Read the ranked results, lock in the best slot, export it to a calendar.',
    },
  ];

  return (
    <div className="relative">
      <section className="relative overflow-hidden">
        <HeroBackground />

        <div className="relative z-10 max-w-6xl mx-auto px-4 sm:px-6 lg:px-8 pt-10 sm:pt-20 lg:pt-24 pb-14 sm:pb-20 lg:pb-24">
          <div className="grid lg:grid-cols-[1.02fr_0.98fr] gap-12 lg:gap-16 items-center">
            <div className="animate-fade-up">
              <p className="eyebrow flex items-center gap-3">
                <span className="h-px w-8 bg-cream/25" aria-hidden="true" />
                Group scheduling, minus the group chat
              </p>

              <h1 className="font-display text-[2.35rem] sm:text-6xl lg:text-[4.1rem] leading-[1.03] tracking-tight text-cream mt-5 text-balance">
                Find the hour your whole crew can make.
              </h1>

              <p className="mt-5 sm:mt-6 text-base sm:text-lg text-silver max-w-md leading-relaxed">
                One link. Everyone marks when they&apos;re free. The best slot rises to the top.
                No accounts, no app, no twelve-message thread.
              </p>

              <div className="mt-7 sm:mt-8 flex flex-col sm:flex-row items-stretch sm:items-center gap-3">
                <Button variant="primary" size="lg" onClick={() => navigate('/create')}>
                  Create an event
                  <span aria-hidden="true">→</span>
                </Button>
                <Button
                  variant="ghost"
                  size="lg"
                  onClick={() => {
                    const el = document.getElementById('how-it-works');
                    el?.scrollIntoView({ behavior: 'smooth' });
                  }}
                >
                  See how it works
                </Button>
              </div>

              <p className="mt-6 text-xs text-silver-dim tracking-wide">
                No account <span aria-hidden="true" className="mx-2 text-silver-dim/60">·</span> No download
                <span aria-hidden="true" className="mx-2 text-silver-dim/60">·</span> 30 seconds
              </p>
            </div>

            <div className="animate-fade-up lg:justify-self-end w-full max-w-md lg:max-w-none">
              <HeroAvailabilityDemo />
            </div>
          </div>
        </div>
      </section>

      <section aria-label="Why Goblin Scheduler">
        <div className="max-w-6xl mx-auto px-4 sm:px-6 lg:px-8">
          <div className="grid sm:grid-cols-2 lg:grid-cols-4 gap-x-8 gap-y-10 py-12 sm:py-16">
            {features.map((f) => (
              <div key={f.title} className="border-t border-line pt-5">
                <div className="text-cream-muted">{f.icon}</div>
                <h2 className="mt-4 text-sm font-semibold text-cream">{f.title}</h2>
                <p className="mt-1.5 text-sm text-silver leading-relaxed">{f.desc}</p>
              </div>
            ))}
          </div>
        </div>
      </section>

      <section id="how-it-works" className="border-t border-line scroll-mt-16">
        <div className="max-w-6xl mx-auto px-4 sm:px-6 lg:px-8 py-16 sm:py-24">
          <div className="max-w-xl">
            <p className="eyebrow">How it works</p>
            <h2 className="font-display text-3xl sm:text-4xl text-cream mt-3 tracking-tight">
              Three steps, one link.
            </h2>
            <p className="text-silver mt-3 text-sm sm:text-base leading-relaxed">
              The grid does the coordinating. The goblins do the counting.
            </p>
          </div>

          <ol className="mt-12 grid md:grid-cols-3 gap-10 md:gap-8 border-t border-line">
            {steps.map((step, i) => (
              <li key={step.num} className={`pt-6 ${i > 0 ? 'md:border-l md:border-line md:pl-8' : ''}`}>
                <span className="font-display text-4xl text-cream/20 select-none" aria-hidden="true">
                  {step.num}
                </span>
                <h3 className="mt-4 text-base font-semibold text-cream">{step.title}</h3>
                <p className="mt-2 text-sm text-silver leading-relaxed">{step.desc}</p>
              </li>
            ))}
          </ol>
        </div>
      </section>

      <section className="pb-16 sm:pb-24">
        <div className="max-w-6xl mx-auto px-4 sm:px-6 lg:px-8">
          <div className="panel shadow-raised relative overflow-hidden px-6 py-12 sm:py-16 text-center">
            <div
              className="absolute inset-0 pointer-events-none"
              aria-hidden="true"
              style={{ background: 'radial-gradient(ellipse at 50% 0%, rgba(211,178,95,0.08) 0%, transparent 60%)' }}
            />
            <div className="relative">
              <p className="eyebrow">No accounts. No apps.</p>
              <h2 className="font-display text-3xl sm:text-4xl text-cream mt-3 tracking-tight text-balance">
                Start with a link, not an account.
              </h2>
              <p className="text-silver mt-3 max-w-md mx-auto text-sm sm:text-base leading-relaxed">
                Set up an event in about thirty seconds. Share it. Let the crew answer.
              </p>
              <div className="mt-8 flex justify-center">
                <Button variant="primary" size="lg" onClick={() => navigate('/create')}>
                  Create an event
                  <span aria-hidden="true">→</span>
                </Button>
              </div>
            </div>
          </div>
        </div>
      </section>
    </div>
  );
}
