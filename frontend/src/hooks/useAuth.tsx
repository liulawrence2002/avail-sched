import { createContext, useContext, useState, useCallback, ReactNode, useEffect } from 'react';
import { login as apiLogin, register as apiRegister } from '../api';
import type { User } from '../types';

const TOKEN_KEY = 'goblin_token';
const USER_KEY = 'goblin_user';

interface AuthContextType {
  user: User | null;
  token: string | null;
  isAuthenticated: boolean;
  login: (email: string, password: string) => Promise<string | null>;
  register: (email: string, password: string, displayName: string) => Promise<string | null>;
  logout: () => void;
}

const AuthContext = createContext<AuthContextType | null>(null);

function loadUser(): User | null {
  try {
    const raw = localStorage.getItem(USER_KEY);
    if (!raw) return null;
    return JSON.parse(raw) as User;
  } catch {
    return null;
  }
}

function loadToken(): string | null {
  try {
    return localStorage.getItem(TOKEN_KEY);
  } catch {
    return null;
  }
}

function saveAuth(token: string, user: User): void {
  localStorage.setItem(TOKEN_KEY, token);
  localStorage.setItem(USER_KEY, JSON.stringify(user));
}

function clearAuth(): void {
  localStorage.removeItem(TOKEN_KEY);
  localStorage.removeItem(USER_KEY);
}

export function AuthProvider({ children }: { children: ReactNode }) {
  const [user, setUser] = useState<User | null>(loadUser);
  const [token, setToken] = useState<string | null>(loadToken);

  const isAuthenticated = !!token && !!user;

  useEffect(() => {
    const t = loadToken();
    const u = loadUser();
    if (t && u) {
      setToken(t);
      setUser(u);
    } else if (!t || !u) {
      setToken(null);
      setUser(null);
    }
  }, []);

  const login = useCallback(async (email: string, password: string): Promise<string | null> => {
    const res = await apiLogin(email, password);
    if (!res.ok) {
      return res.error?.message || 'Login failed';
    }
    const { token: jwt, userId, email: userEmail, displayName } = res.data!;
    const userData: User = { id: userId, email: userEmail, displayName };
    saveAuth(jwt, userData);
    setToken(jwt);
    setUser(userData);
    return null;
  }, []);

  const register = useCallback(async (email: string, password: string, displayName: string): Promise<string | null> => {
    const res = await apiRegister(email, password, displayName);
    if (!res.ok) {
      return res.error?.message || 'Registration failed';
    }
    const { token: jwt, userId, email: userEmail, displayName: name } = res.data!;
    const userData: User = { id: userId, email: userEmail, displayName: name };
    saveAuth(jwt, userData);
    setToken(jwt);
    setUser(userData);
    return null;
  }, []);

  const logout = useCallback(() => {
    clearAuth();
    setToken(null);
    setUser(null);
  }, []);

  return (
    <AuthContext.Provider value={{ user, token, isAuthenticated, login, register, logout }}>
      {children}
    </AuthContext.Provider>
  );
}

export function useAuth(): AuthContextType {
  const ctx = useContext(AuthContext);
  if (!ctx) throw new Error('useAuth must be used within AuthProvider');
  return ctx;
}
