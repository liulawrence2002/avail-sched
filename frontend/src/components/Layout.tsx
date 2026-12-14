import { ReactNode } from 'react';
import { Link, useLocation } from 'react-router-dom';
import { useAppState } from '../hooks/useAppState';
import { useAuth } from '../hooks/useAuth';

export default function Layout({ children }: { children: ReactNode }) {
  const location = useLocation();
  const { globalError, clearError, navTitle } = useAppState();
  const { user, isAuthenticated, logout } = useAuth();
  const isHome = location.pathname === '/';

  return (
    <div className="min-h-screen bg-void text-cream font-body relative overflow-x-hidden flex flex-col">
      <a
        href="#main"
        className="sr-only focus:not-sr-only focus:absolute focus:top-2 focus:left-2 focus:z-50 focus:px-3 focus:py-2 focus:bg-cream focus:text-void focus:rounded-md text-sm font-medium"
      >
        Skip to content
      </a>

      <div
        className="fixed inset-0 pointer-events-none z-0"
        aria-hidden="true"
        style={{ background: 'radial-gradient(ellipse at 50% -10%, rgba(211,178,95,0.04) 0%, transparent 55%)' }}
      />

      <header
        className={`sticky top-0 z-30 w-full border-b backdrop-blur-md ${
          isHome ? 'bg-void/60 border-transparent' : 'bg-void/85 border-line'
        }`}
      >
        <div className="max-w-6xl mx-auto px-4 sm:px-6 lg:px-8">
          <div className="flex items-center justify-between h-14 sm:h-16 gap-4">
            <Link to="/" className="flex items-center gap-3 group focus-visible:outline-none min-w-0" aria-label="Goblin Scheduler home">
              <span className="font-display text-lg sm:text-xl font-semibold text-cream tracking-tight leading-none whitespace-nowrap">
                Goblin Scheduler
              </span>
              <span className="hidden md:block text-[10px] text-silver-dim tracking-[0.16em] uppercase leading-none border-l border-line pl-3">
                Availability
                <br />
                without accounts
              </span>
            </Link>

            <nav className="flex items-center gap-0.5 shrink-0" aria-label="Main navigation">
              <NavLink to="/" label="Home" className="hidden sm:inline-flex" />
              <NavLink to="/create" label="Create" />
              {isAuthenticated ? (
                <>
                  <NavLink to="/dashboard" label="My Events" className="hidden sm:inline-flex" />
                  <NavLink to="/settings" label="Settings" className="hidden sm:inline-flex" />
                  <div className="flex items-center gap-2 ml-2 pl-2 border-l border-line">
                    <span className="text-xs text-silver-dim hidden sm:block max-w-[10rem] truncate">{user?.displayName}</span>
                    <button
                      onClick={logout}
                      className="px-2.5 py-1.5 rounded-md text-sm font-medium text-silver hover:text-cream hover:bg-cream/[0.05] transition-colors duration-150"
                    >
                      Logout
                    </button>
                  </div>
                </>
              ) : (
                <>
                  <NavLink to="/login" label="Log in" />
                  <NavLink to="/register" label="Sign up" />
                  <NavLink to="/privacy" label="Privacy" className="hidden md:inline-flex" />
                </>
              )}
            </nav>
          </div>
        </div>
      </header>

      {!isHome && navTitle && (
        <div className="relative z-10 border-b border-line bg-ink/60">
          <div className="max-w-6xl mx-auto px-4 sm:px-6 lg:px-8 py-3">
            <h1 className="font-display text-lg sm:text-xl text-cream">{navTitle}</h1>
          </div>
        </div>
      )}

      {globalError && (
        <div className="relative z-40 bg-ruby/10 border-b border-ruby/25">
          <div className="max-w-6xl mx-auto px-4 sm:px-6 lg:px-8 py-2.5 flex items-center justify-between gap-4">
            <p className="text-sm text-crimson" role="alert">{globalError}</p>
            <button onClick={clearError} className="text-xs text-silver hover:text-cream transition-colors shrink-0" aria-label="Dismiss error">
              Dismiss
            </button>
          </div>
        </div>
      )}

      <main id="main" className="relative z-10 flex-1">{children}</main>

      <footer className="relative z-10 border-t border-line mt-auto">
        <div className="max-w-6xl mx-auto px-4 sm:px-6 lg:px-8 py-8">
          <div className="flex flex-col sm:flex-row items-center justify-between gap-4">
            <div className="flex items-center gap-2.5 text-sm text-silver-dim">
              <span aria-hidden="true" className="text-xs opacity-70">🦎</span>
              <span className="text-cream-muted">Goblin Scheduler</span>
            </div>
            <nav className="flex items-center gap-5 text-sm" aria-label="Footer navigation">
              <Link to="/privacy" className="text-silver hover:text-cream transition-colors duration-150">Privacy</Link>
              <Link to="/terms" className="text-silver hover:text-cream transition-colors duration-150">Terms</Link>
              <a href="/api-docs" className="text-silver hover:text-cream transition-colors duration-150" target="_blank" rel="noopener noreferrer">API Docs</a>
            </nav>
          </div>
          <p className="text-center sm:text-left text-xs text-silver-dim mt-5">Plan smarter with your goblin co-pilot.</p>
        </div>
      </footer>
    </div>
  );
}

function NavLink({ to, label, className = '' }: { to: string; label: string; className?: string }) {
  const location = useLocation();
  const isActive = location.pathname === to;

  return (
    <Link
      to={to}
      aria-current={isActive ? 'page' : undefined}
      className={`px-2.5 sm:px-3 py-1.5 rounded-md text-sm font-medium transition-colors duration-150 ${className} ${
        isActive ? 'text-cream bg-cream/[0.07]' : 'text-silver hover:text-cream hover:bg-cream/[0.04]'
      }`}
    >
      {label}
    </Link>
  );
}
