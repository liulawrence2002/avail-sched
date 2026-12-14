import { useState, useEffect, useCallback } from 'react';
import { getEvent, joinParticipant, getAvailability } from '../api';

export function useLocalStorage<T>(key: string, initialValue: T): [T, (value: T | ((prev: T) => T)) => void, () => void] {
  const [stored, setStored] = useState<T>(() => {
    try {
      const item = window.localStorage.getItem(key);
      return item ? JSON.parse(item) : initialValue;
    } catch {
      return initialValue;
    }
  });

  const setValue = useCallback(
    (value: T | ((prev: T) => T)) => {
      try {
        const valueToStore = value instanceof Function ? value(stored) : value;
        setStored(valueToStore);
        window.localStorage.setItem(key, JSON.stringify(valueToStore));
      } catch {
        // silently ignore storage errors
      }
    },
    [key, stored]
  );

  const removeValue = useCallback(() => {
    try {
      window.localStorage.removeItem(key);
      setStored(initialValue);
    } catch {
      // silently ignore
    }
  }, [key, initialValue]);

  return [stored, setValue, removeValue];
}

export function useApi<T>(apiFn: (...args: any[]) => Promise<{ ok: boolean; data?: T; error?: unknown }>) {
  const [data, setData] = useState<T | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<unknown>(null);

  const execute = useCallback(
    async (...args: any[]) => {
      setLoading(true);
      setError(null);
      try {
        const result = await apiFn(...args);
        if (!result.ok) {
          setError(result.error);
          setData(null);
          return result;
        }
        setData(result.data ?? null);
        return result;
      } catch (err) {
        setError(err);
        setData(null);
        return { ok: false, error: err };
      } finally {
        setLoading(false);
      }
    },
    [apiFn]
  );

  const reset = useCallback(() => {
    setData(null);
    setError(null);
    setLoading(false);
  }, []);

  return { data, loading, error, execute, reset, setData };
}

export function useParticipantToken(publicId: string | null) {
  const key = publicId ? `goblin_participant_${publicId}` : '';
  const [token, setToken, removeToken] = useLocalStorage<string | null>(key, null);

  const storeToken = useCallback(
    (newToken: string) => {
      if (key && newToken) setToken(newToken);
    },
    [key, setToken]
  );

  return { token, storeToken, removeToken };
}

export function useEvent(publicId: string | null) {
  const { token, storeToken } = useParticipantToken(publicId);
  const eventApi = useApi(getEvent);
  const joinApi = useApi(joinParticipant);
  const availabilityApi = useApi(getAvailability);

  const { data: event, loading: eventLoading, error: eventError, execute: fetchEvent } = eventApi;

  const loadAvailability = useCallback(
    async (participantToken: string) => {
      if (!publicId || !participantToken) return null;
      return availabilityApi.execute(publicId, participantToken);
    },
    [publicId, availabilityApi]
  );

  const join = useCallback(
    async (participantData: { displayName: string; email?: string }) => {
      if (!publicId) return null;
      const result = await joinApi.execute(publicId, participantData);
      if (result.ok && (result.data as { participantToken?: string })?.participantToken) {
        storeToken((result.data as { participantToken: string }).participantToken);
      }
      return result;
    },
    [publicId, joinApi, storeToken]
  );

  useEffect(() => {
    if (publicId) {
      fetchEvent(publicId);
    }
  }, [publicId, fetchEvent]);

  return {
    event,
    eventLoading,
    eventError,
    token,
    storeToken,
    join,
    joinLoading: joinApi.loading,
    joinError: joinApi.error,
    loadAvailability,
    availabilityLoading: availabilityApi.loading,
    availabilityError: availabilityApi.error,
  };
}
