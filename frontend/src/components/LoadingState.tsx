export default function LoadingState({ message = 'Summoning the goblins...', className = '' }: { message?: string; className?: string }) {
  return (
    <div className={`flex flex-col items-center justify-center gap-6 py-16 ${className}`} role="status" aria-live="polite">
      <div className="relative">
        <div className="text-6xl sm:text-7xl animate-float select-none" aria-hidden="true">🦎</div>
        <div className="absolute -top-2 -right-2 text-lg animate-pulse" aria-hidden="true">✨</div>
        <div className="absolute -bottom-1 -left-3 text-base animate-pulse" style={{ animationDelay: '0.5s' }} aria-hidden="true">⭐</div>
      </div>
      <p className="text-lg text-cream-muted font-display italic text-center max-w-sm">{message}</p>
      <div className="w-48 h-1 bg-charcoal rounded-full overflow-hidden">
        <div className="h-full bg-gradient-to-r from-gold via-gold-bright to-gold rounded-full animate-shimmer" style={{ backgroundSize: '200% 100%', width: '60%' }} />
      </div>
      <span className="sr-only">Loading, please wait.</span>
    </div>
  );
}
