export default function HeroBackground() {
  return (
    <div className="absolute inset-0 overflow-hidden pointer-events-none" aria-hidden="true">
      <div className="absolute inset-0 graph-paper opacity-60" />
      <div
        className="absolute inset-x-0 top-0 h-[70%]"
        style={{ background: 'radial-gradient(ellipse at 50% -20%, rgba(211,178,95,0.09) 0%, transparent 62%)' }}
      />
      <div className="absolute inset-x-0 bottom-0 h-32 bg-gradient-to-b from-transparent to-void" />
      <div
        className="absolute inset-y-0 right-0 w-1/2 hidden lg:block"
        style={{ background: 'radial-gradient(ellipse at 80% 30%, rgba(242,237,225,0.03) 0%, transparent 60%)' }}
      />
    </div>
  );
}
