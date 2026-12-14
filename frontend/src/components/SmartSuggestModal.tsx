import { useEffect, useState } from 'react';
import { getSuggestions, getAISuggestions } from '../api';
import Button from './Button';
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

export default function SmartSuggestModal({ hostToken, timezone, onClose, onPick }: SmartSuggestModalProps) {
  const [suggestions, setSuggestions] = useState<SlotSuggestionDto[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [aiEnhanced, setAiEnhanced] = useState(false);
  const [aiToggle, setAiToggle] = useState(false);

  useEffect(() => {
    async function load() {
      setLoading(true);
      try {
        if (aiToggle) {
          const res = await getAISuggestions(hostToken);
          if (res.ok) {
            setSuggestions(res.data?.suggestions || []);
            setAiEnhanced(res.data?.aiEnhanced || false);
            setError(null);
          } else {
            setError('Failed to load AI suggestions');
          }
        } else {
          const res = await getSuggestions(hostToken);
          if (res.ok) {
            setSuggestions(res.data?.suggestions || []);
            setAiEnhanced(false);
            setError(null);
          } else {
            setError('Failed to load suggestions');
          }
        }
      } catch {
        setError('Failed to load suggestions');
      } finally {
        setLoading(false);
      }
    }
    load();
  }, [hostToken, aiToggle]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') onClose();
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [onClose]);

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center p-4 bg-black/60 backdrop-blur-sm">
      <div role="dialog" aria-modal="true" aria-labelledby="smart-suggest-title" className="panel shadow-raised p-6 w-full max-w-lg max-h-[85vh] overflow-y-auto">
        <div className="flex items-center justify-between mb-4">
          <div className="flex items-center gap-2">
            <h3 id="smart-suggest-title" className="text-xl font-display font-bold text-cream">Smart Suggest</h3>
            {aiEnhanced && <span className="px-1.5 py-0.5 rounded text-[9px] font-bold bg-cream/10 text-cream-muted uppercase tracking-widest border border-line">AI</span>}
          </div>
          <button onClick={onClose} className="text-silver hover:text-cream transition-colors" aria-label="Close suggestions">✕</button>
        </div>

        <div className="mb-4">
          <label className="flex items-center gap-2 cursor-pointer">
            <input type="checkbox" checked={aiToggle} onChange={(e) => setAiToggle(e.target.checked)} className="accent-cream" />
            <span className="text-sm text-cream-muted">Enhance with AI</span>
          </label>
        </div>

        {loading ? (
          <div className="text-center text-silver py-8">Analyzing availability...</div>
        ) : error ? (
          <div className="text-crimson text-center py-8">{error}</div>
        ) : suggestions.length === 0 ? (
          <div className="text-center text-silver py-8">Not enough responses yet. Check back later!</div>
        ) : (
          <div className="space-y-3">
            {suggestions.map((s, i) => {
              const { dateStr, timeStr } = formatSlotLocal(s.slotStartUtc, timezone);
              const rankColor = i === 0 ? 'border-line-strong bg-cream/[0.06]' : 'border-line bg-charcoal/40';
              const confidenceColor = s.confidenceScore >= 85 ? 'text-jade' : s.confidenceScore >= 60 ? 'text-cream-muted' : 'text-crimson';
              return (
                <div key={s.slotStartUtc} className={`border rounded-xl p-4 ${rankColor}`}>
                  <div className="flex items-center justify-between mb-2">
                    <div className="flex items-center gap-2">
                      <span className="text-lg font-bold text-cream tabular-nums">#{i + 1}</span>
                      <span className="font-medium text-cream">{dateStr}</span>
                      <span className="text-sm text-silver">{timeStr}</span>
                    </div>
                    <span className={`text-sm font-bold ${confidenceColor}`}>{s.confidenceScore}% match</span>
                  </div>
                  <p className="text-sm text-silver mb-3 leading-relaxed">{s.reasoning}</p>
                  <div className="flex items-center gap-3 text-xs text-silver mb-3">
                    <span className="text-jade">✓ {s.yesCount} definitely</span>
                    <span className="text-sapphire-bright">~ {s.maybeCount} probably</span>
                    <span className="text-cream-muted">? {s.bribeCount} if needed</span>
                    {s.noCount > 0 && <span className="text-crimson">✕ {s.noCount} no</span>}
                  </div>
                  <Button variant={i === 0 ? 'primary' : 'ghost'} size="sm" onClick={() => onPick(s.slotStartUtc)}>Pick This Slot</Button>
                </div>
              );
            })}
          </div>
        )}
      </div>
    </div>
  );
}
