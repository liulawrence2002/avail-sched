import { useState } from 'react';
import { parseEventText } from '../api';
import Button from './Button';

interface NLParseBannerProps {
  onParsed: (data: Record<string, unknown>) => void;
  aiAvailable: boolean | null;
}

export default function NLParseBanner({ onParsed, aiAvailable }: NLParseBannerProps) {
  const [text, setText] = useState('');
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState(false);

  if (aiAvailable === false) return null;

  const handleParse = async () => {
    if (!text.trim()) return;
    setLoading(true);
    setError(null);
    setSuccess(false);

    const res = await parseEventText(text.trim());
    setLoading(false);

    if (!res.ok) {
      setError(res.error?.message || 'Failed to parse');
      return;
    }

    if (!res.data?.available) {
      setError('AI parsing is not available');
      return;
    }

    const parsed = res.data.parsed;
    if (parsed && Object.keys(parsed).length > 0) {
      onParsed(parsed);
      setSuccess(true);
      setTimeout(() => setSuccess(false), 3000);
    } else {
      setError('Could not extract event details. Try being more specific.');
    }
  };

  return (
    <div className="bg-ink/60 border border-line rounded-xl p-4 mb-6">
      <div className="flex items-center gap-2 mb-2">
        <span className="text-sm font-medium text-cream">Describe your event in plain English</span>
        <span className="px-1.5 py-0.5 rounded text-[9px] font-bold bg-cream/10 text-cream-muted uppercase tracking-widest border border-line">AI</span>
      </div>
      <div className="flex gap-2">
        <input
          type="text"
          value={text}
          onChange={(e) => { setText(e.target.value); setError(null); setSuccess(false); }}
          onKeyDown={(e) => { if (e.key === 'Enter') handleParse(); }}
          placeholder='e.g., "Team lunch next Tuesday-Thursday 12-2pm, 30 min slots"'
          aria-label="Describe your event in plain English"
          className="field flex-1"
        />
        <Button variant="goldGhost" size="sm" onClick={handleParse} loading={loading} disabled={!text.trim()}>
          {success ? 'Filled!' : 'Parse'}
        </Button>
      </div>
      {error && <p className="text-xs text-crimson mt-2">{error}</p>}
      {success && <p className="text-xs text-jade mt-2">Event details extracted and filled into the form below.</p>}
    </div>
  );
}
