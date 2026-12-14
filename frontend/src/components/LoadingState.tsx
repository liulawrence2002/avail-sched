export default function LoadingState({ message = 'Summoning the goblins...', className = '' }: { message?: string; className?: string }) {
  return (
    <div className={`flex flex-col items-center justify-center gap-5 py-16 ${className}`} role="status" aria-live="polite">
      <div className="relative" aria-hidden="true">
        <div className="text-4xl animate-float select-none opacity-80">🦎</div>
        <div className="absolute -top-1 -right-2 text-xs animate-pulse">✨</div>
      </div>
      <p className="text-sm text-cream-muted font-display italic text-center max-w-sm">{message}</p>
      <div className="w-40 h-0.5 bg-charcoal-light rounded-full overflow-hidden">
        <div className="h-full w-1/2 rounded-full bg-cream-muted animate-pulse" />
      </div>
      <span className="sr-only">Loading, please wait.</span>
    </div>
  );
}
