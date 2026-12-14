import { useEffect, useRef, useState } from 'react';
import { getEventComments, postEventComment } from '../api';
import type { EventComment } from '../types';

interface EventCommentsPanelProps {
  publicId: string;
  participantToken?: string;
  hostToken?: string;
  title?: string;
}

export default function EventCommentsPanel({ publicId, participantToken, hostToken }: EventCommentsPanelProps) {
  const [comments, setComments] = useState<EventComment[]>([]);
  const [content, setContent] = useState('');
  const [loading, setLoading] = useState(true);
  const [posting, setPosting] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const bottomRef = useRef<HTMLDivElement>(null);
  const isHost = !!hostToken;
  const token = hostToken || participantToken;

  async function load() {
    setLoading(true);
    try {
      const res = await getEventComments(publicId);
      setComments(res.data || []);
      setError(null);
    } catch {
      setError('Failed to load comments');
    } finally {
      setLoading(false);
    }
  }

  useEffect(() => {
    load();
    const interval = setInterval(load, 15000);
    return () => clearInterval(interval);
  }, [publicId]);

  useEffect(() => {
    bottomRef.current?.scrollIntoView({ behavior: 'smooth' });
  }, [comments]);

  async function handleSubmit(e: React.FormEvent) {
    e.preventDefault();
    const text = content.trim();
    if (!text || !token) return;
    setPosting(true);
    try {
      const res = await postEventComment(publicId, token, text, isHost);
      if (res.data) {
        setComments((prev) => [...prev, res.data!]);
      }
      setContent('');
      setError(null);
    } catch {
      setError('Failed to post comment');
    } finally {
      setPosting(false);
    }
  }

  function formatTime(iso: string) {
    const d = new Date(iso);
    return d.toLocaleString(undefined, { month: 'short', day: 'numeric', hour: 'numeric', minute: '2-digit' });
  }

  return (
    <section className="panel p-5 sm:p-6" aria-label="Discussion">
      <div className="flex items-baseline justify-between gap-3 mb-4">
        <h2 className="font-display text-lg text-cream">Discussion</h2>
        <span className="text-xs text-silver-dim">
          {comments.length} {comments.length === 1 ? 'message' : 'messages'}
        </span>
      </div>

      {loading ? (
        <div className="text-silver text-sm text-center py-6">Loading comments…</div>
      ) : (
        <div className="space-y-4 max-h-[400px] overflow-y-auto pr-2 mb-4">
          {comments.length === 0 ? (
            <div className="text-silver text-sm text-center py-8">No comments yet. Start the conversation.</div>
          ) : (
            comments.map((c) => (
              <div key={c.id} className="flex gap-3">
                <div className="w-8 h-8 rounded-full bg-charcoal-light border border-line flex items-center justify-center text-cream-muted text-xs font-semibold shrink-0">
                  {c.authorName.charAt(0).toUpperCase()}
                </div>
                <div className="flex-1 min-w-0">
                  <div className="flex items-baseline gap-2">
                    <span className="text-sm font-medium text-cream">{c.authorName}</span>
                    <span className="text-xs text-silver-dim">{formatTime(c.createdAt)}</span>
                  </div>
                  <p className="text-sm text-silver mt-0.5 whitespace-pre-wrap leading-relaxed">{c.content}</p>
                </div>
              </div>
            ))
          )}
          <div ref={bottomRef} />
        </div>
      )}

      {token && (
        <form onSubmit={handleSubmit} className="flex gap-2">
          <input
            type="text"
            value={content}
            onChange={(e) => setContent(e.target.value)}
            placeholder="Write a comment…"
            maxLength={4000}
            aria-label="Write a comment"
            className="field flex-1 !py-2.5"
          />
          <button
            type="submit"
            disabled={posting || !content.trim()}
            className="px-4 py-2.5 rounded-lg border border-line-strong bg-cream/[0.06] text-cream text-sm font-medium hover:bg-cream/[0.1] disabled:opacity-40 disabled:cursor-not-allowed transition-colors"
          >
            {posting ? '…' : 'Send'}
          </button>
        </form>
      )}

      {error && <p className="text-crimson text-xs mt-2">{error}</p>}
    </section>
  );
}
