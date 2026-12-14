import { createContext, useContext, useState, ReactNode } from 'react';

interface AppStateContextType {
  globalError: string | null;
  showError: (err: unknown) => void;
  clearError: () => void;
  navTitle: string;
  setNavTitle: (title: string) => void;
}

const AppStateContext = createContext<AppStateContextType | null>(null);

export function AppStateProvider({ children }: { children: ReactNode }) {
  const [globalError, setGlobalError] = useState<string | null>(null);
  const [navTitle, setNavTitle] = useState('Goblin Scheduler');

  const showError = (err: unknown) => {
    const message = typeof err === 'string' ? err : (err as Record<string, string>)?.message || 'Something went wrong';
    setGlobalError(message);
    setTimeout(() => setGlobalError(null), 6000);
  };

  const clearError = () => setGlobalError(null);

  return (
    <AppStateContext.Provider value={{ globalError, showError, clearError, navTitle, setNavTitle }}>
      {children}
    </AppStateContext.Provider>
  );
}

export function useAppState(): AppStateContextType {
  const ctx = useContext(AppStateContext);
  if (!ctx) throw new Error('useAppState must be used within AppStateProvider');
  return ctx;
}
