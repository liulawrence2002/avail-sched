import { useEffect, useState } from 'react';
import { generateFollowup } from '../api';
import Button from './Button';

interface FollowupDraftModalProps {
  hostToken: string;
  onClose: () => void;
}

export default function FollowupDraftModal({ hostToken, onClose }: FollowupDraftModalProps) {
  const [variant, setVariant] = useState('confirmation');
  const [loading, setLoading] = useState(false);
  const [result, setResult] = useState<{ subject: string; body: string } | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [copied, setCopied] = useState(false);

  const handleGenerate = async () => {
    setLoading(true);
    setError(null);
    setResult(null);

    const res = await generateFollowup(hostToken, variant);
    setLoading(false);

    if (!res.ok) {
      setError(res.error?.message || 'Failed to generate');
      return;
    }

    if (!res.data?.available) {
      setError('AI is not available. Check that the API key is configured.');
      return;
    }

    setResult({ subject: res.data.subject, body: res.data.body });
  };

  const handleCopy = async () => {
    if (!result) return;
    const text = `Subject: ${result.subject}\n\n${result.body}`;
    try {
      await navigator.clipboard.writeText(text);
      setCopied(true);
      setTimeout(() => setCopied(false), 2000);
    } catch {
      // fallback
    }
  };

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') onClose();
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [onClose]);

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center p-4 bg-black/60 backdrop-blur-sm">
      <div role="dialog" aria-modal="true" aria-labelledby="followup-title" className="panel shadow-raised p-6 w-full max-w-lg max-h-[85vh] overflow-y-auto">
        <div className="flex items-center justify-between mb-4">
          <h3 id="followup-title" className="text-xl font-display font-bold text-cream">Draft follow-up</h3>
          <button onClick={onClose} className="text-silver hover:text-cream transition-colors" aria-label="Close draft follow-up">✕</button>
        </div>

        <div className="flex gap-2 mb-4">
          <button onClick={() => { setVariant('confirmation'); setResult(null); }} className={`px-3 py-1.5 rounded-lg text-sm transition-colors ${variant === 'confirmation' ? 'bg-cream/10 text-cream border border-line-strong' : 'bg-charcoal/40 text-silver border border-line hover:border-line-strong'}`}>
            Confirmation
          </button>
          <button onClick={() => { setVariant('thankyou'); setResult(null); }} className={`px-3 py-1.5 rounded-lg text-sm transition-colors ${variant === 'thankyou' ? 'bg-cream/10 text-cream border border-line-strong' : 'bg-charcoal/40 text-silver border border-line hover:border-line-strong'}`}>
            Thank you
          </button>
        </div>

        {!result && (
          <div className="text-center py-6">
            <p className="text-sm text-silver mb-4">Generate a {variant === 'confirmation' ? 'confirmation email' : 'thank-you message'} ready to copy-paste.</p>
            <Button variant="primary" onClick={handleGenerate} loading={loading}>Generate Draft</Button>
          </div>
        )}

        {error && <p className="text-sm text-crimson text-center mb-4">{error}</p>}

        {result && (
          <div className="space-y-3">
            <div>
              <label className="text-xs text-silver-dim uppercase tracking-wider">Subject</label>
              <div className="mt-1 px-3 py-2 rounded-lg bg-charcoal/60 border border-white/10 text-sm text-cream">{result.subject}</div>
            </div>
            <div>
              <label className="text-xs text-silver-dim uppercase tracking-wider">Body</label>
              <div className="mt-1 px-3 py-2 rounded-lg bg-charcoal/60 border border-white/10 text-sm text-cream-muted whitespace-pre-wrap max-h-60 overflow-y-auto">{result.body}</div>
            </div>
            <div className="flex justify-between pt-2">
              <Button variant="ghost" size="sm" onClick={handleGenerate} loading={loading}>Regenerate</Button>
              <Button variant="primary" size="sm" onClick={handleCopy} success={copied}>{copied ? 'Copied!' : 'Copy to Clipboard'}</Button>
            </div>
          </div>
        )}
      </div>
    </div>
  );
}
