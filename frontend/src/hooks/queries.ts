import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import * as api from '../api';
import type {
  EventDetailResponse,
  ResultsResponse,
  ParticipantAvailabilityResponse,
  SlotSuggestionResponse,
  InsightDto,
  EventComment,
  JoinParticipantRequest,
  AvailabilityItemDto,
} from '../types';

export function useEvent(publicId: string | undefined) {
  return useQuery<EventDetailResponse>({
    queryKey: ['event', publicId],
    queryFn: () => api.getEvent(publicId!).then(r => r.ok ? r.data! : Promise.reject(r.error)),
    enabled: !!publicId,
    retry: 1,
    staleTime: 30_000,
  });
}

export function usePublicResults(publicId: string | undefined) {
  return useQuery<ResultsResponse>({
    queryKey: ['results', publicId],
    queryFn: () => api.getPublicResults(publicId!).then(r => r.ok ? r.data! : Promise.reject(r.error)),
    enabled: !!publicId,
    staleTime: 15_000,
  });
}

export function useHostResults(hostToken: string | undefined) {
  return useQuery<ResultsResponse>({
    queryKey: ['hostResults', hostToken],
    queryFn: () => api.getHostResults(hostToken!).then(r => r.ok ? r.data! : Promise.reject(r.error)),
    enabled: !!hostToken,
    staleTime: 15_000,
  });
}

export function useFinalSelection(publicId: string | undefined) {
  return useQuery<EventDetailResponse>({
    queryKey: ['finalSelection', publicId],
    queryFn: () => api.getFinalSelection(publicId!).then(r => r.ok ? r.data! : Promise.reject(r.error)),
    enabled: !!publicId,
    retry: false,
  });
}

export function useJoinParticipant() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({ publicId, data }: { publicId: string; data: JoinParticipantRequest }) =>
      api.joinParticipant(publicId, data).then(r => r.ok ? r.data! : Promise.reject(r.error)),
    onSuccess: (_data, { publicId }) => {
      queryClient.invalidateQueries({ queryKey: ['event', publicId] });
    },
  });
}

export function useSaveAvailability() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({ publicId, token, items }: { publicId: string; token: string; items: AvailabilityItemDto[] }) =>
      api.saveAvailability(publicId, token, { items }).then(r => r.ok ? r.data! : Promise.reject(r.error)),
    onSuccess: (_data, { publicId }) => {
      queryClient.invalidateQueries({ queryKey: ['event', publicId] });
      queryClient.invalidateQueries({ queryKey: ['results', publicId] });
    },
  });
}

export function useGetAvailability(publicId: string | undefined, token: string | undefined) {
  return useQuery<ParticipantAvailabilityResponse>({
    queryKey: ['availability', publicId, token],
    queryFn: () => api.getAvailability(publicId!, token!).then(r => r.ok ? r.data! : Promise.reject(r.error)),
    enabled: !!publicId && !!token,
    staleTime: 60_000,
  });
}

export function useHostEvents(hostTokens: string[] | undefined) {
  return useQuery<import('../types').EventSummaryResponse[]>({
    queryKey: ['hostEvents', hostTokens],
    queryFn: () => api.lookupEvents(hostTokens!).then(r => r.ok ? r.data! : Promise.reject(r.error)),
    enabled: !!hostTokens && hostTokens.length > 0,
    staleTime: 30_000,
  });
}

export function useEventComments(publicId: string | undefined) {
  return useQuery<EventComment[]>({
    queryKey: ['comments', publicId],
    queryFn: () => api.getEventComments(publicId!).then(r => r.ok ? r.data! : Promise.reject(r.error)),
    enabled: !!publicId,
    refetchInterval: 15_000,
  });
}

export function usePostComment() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({ publicId, token, content, isHost }: { publicId: string; token: string; content: string; isHost: boolean }) =>
      api.postEventComment(publicId, token, content, isHost).then(r => r.ok ? r.data! : Promise.reject(r.error)),
    onSuccess: (_data, { publicId }) => {
      queryClient.invalidateQueries({ queryKey: ['comments', publicId] });
    },
  });
}

export function useAISuggestions(hostToken: string | undefined) {
  return useQuery<SlotSuggestionResponse>({
    queryKey: ['aiSuggestions', hostToken],
    queryFn: () => api.getAISuggestions(hostToken!).then(r => r.ok ? r.data! : Promise.reject(r.error)),
    enabled: !!hostToken,
    staleTime: 60_000,
  });
}

export function useInsights(hostTokens: string[] | undefined) {
  return useQuery<InsightDto[]>({
    queryKey: ['insights', hostTokens],
    queryFn: () => api.getInsights(hostTokens!).then(r => r.ok ? r.data! : Promise.reject(r.error)),
    enabled: !!hostTokens && hostTokens.length > 0,
    staleTime: 120_000,
  });
}

export function useFinalizeEvent() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({ publicId, slotStartUtc, hostToken }: { publicId: string; slotStartUtc: string; hostToken: string }) =>
      api.finalizeEvent(publicId, slotStartUtc, hostToken).then(r => r.ok ? r.data! : Promise.reject(r.error)),
    onSuccess: (_data, { publicId }) => {
      queryClient.invalidateQueries({ queryKey: ['event', publicId] });
      queryClient.invalidateQueries({ queryKey: ['results', publicId] });
      queryClient.invalidateQueries({ queryKey: ['finalSelection', publicId] });
    },
  });
}
