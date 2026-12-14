import type {
  ApiResult,
  AuthResponse,
  CreateEventRequest,
  CreateEventResponse,
  EventDetailResponse,
  EventSummaryResponse,
  ResultsResponse,
  ParticipantAvailabilityResponse,
  JoinParticipantRequest,
  JoinParticipantResponse,
  PutAvailabilityRequest,
  SlotSuggestionDto,
  SlotSuggestionResponse,
  InsightDto,
  ChatMessage,
  NoteResponse,
  EventComment,
  EventTemplate,
  AgentAction,
  GoogleAuthUrlResponse,
  CalendarResponse,
  NudgeResponse,
  AIStatusResponse,
  ParseEventResponse,
  GeneratePrepResponse,
  GenerateFollowupResponse,
  ParseRecurrenceResponse,
  UpdateEventRequest,
  FinalizeEventRequest,
  SaveNoteRequest,
  CreateCommentRequest,
} from './types';

const API_BASE: string = import.meta.env.VITE_API_BASE_URL || '/api';

interface FetchOptions extends RequestInit {
  headers?: Record<string, string>;
}

function getAuthHeaders(): Record<string, string> {
  const token = localStorage.getItem('goblin_token');
  if (token) {
    return { 'Authorization': `Bearer ${token}` };
  }
  return {};
}

async function apiFetch<T = unknown>(path: string, options: FetchOptions = {}): Promise<ApiResult<T>> {
  const url = `${API_BASE}${path}`;
  const headers: Record<string, string> = {
    'Content-Type': 'application/json',
    ...getAuthHeaders(),
    ...options.headers,
  };

  try {
    const response = await fetch(url, { ...options, headers });

    if (response.status === 204) {
      return { ok: true } as ApiResult<T>;
    }

    const contentType = response.headers.get('content-type') || '';
    const isJson = contentType.includes('application/json');
    const data = isJson ? await response.json() : await response.text();

    if (!response.ok) {
      const errorMessage =
        (data as Record<string, string>)?.message || (data as Record<string, string>)?.error || `HTTP ${response.status}: ${response.statusText}`;
      return {
        ok: false,
        error: {
          status: response.status,
          message: errorMessage,
          body: data,
        },
      };
    }

    return { ok: true, data: data as T };
  } catch (networkError) {
    return {
      ok: false,
      error: {
        status: 0,
        message: (networkError as Error)?.message || 'Network error. Is the backend running?',
        body: null,
      },
    };
  }
}

export async function getMyEvents(): Promise<ApiResult<EventSummaryResponse[]>> {
  return apiFetch<EventSummaryResponse[]>('/user/events');
}

export async function login(email: string, password: string): Promise<ApiResult<AuthResponse>> {
  return apiFetch<AuthResponse>('/auth/login', {
    method: 'POST',
    body: JSON.stringify({ email, password }),
  });
}

export async function register(email: string, password: string, displayName: string): Promise<ApiResult<AuthResponse>> {
  return apiFetch<AuthResponse>('/auth/register', {
    method: 'POST',
    body: JSON.stringify({ email, password, displayName }),
  });
}

export async function createEvent(eventData: CreateEventRequest): Promise<ApiResult<CreateEventResponse>> {
  return apiFetch<CreateEventResponse>('/events', {
    method: 'POST',
    body: JSON.stringify(eventData),
  });
}

export async function getEvent(publicId: string): Promise<ApiResult<EventDetailResponse>> {
  return apiFetch<EventDetailResponse>(`/events/${encodeURIComponent(publicId)}`);
}

export async function joinParticipant(publicId: string, { displayName, email }: JoinParticipantRequest): Promise<ApiResult<JoinParticipantResponse>> {
  return apiFetch<JoinParticipantResponse>(`/events/${encodeURIComponent(publicId)}/participants`, {
    method: 'POST',
    body: JSON.stringify({ displayName, email }),
  });
}

export async function getAvailability(publicId: string, token: string): Promise<ApiResult<ParticipantAvailabilityResponse>> {
  return apiFetch<ParticipantAvailabilityResponse>(
    `/events/${encodeURIComponent(publicId)}/participants/${encodeURIComponent(token)}/availability`
  );
}

export async function saveAvailability(publicId: string, token: string, { items }: PutAvailabilityRequest): Promise<ApiResult<null>> {
  return apiFetch<null>(
    `/events/${encodeURIComponent(publicId)}/participants/${encodeURIComponent(token)}/availability`,
    {
      method: 'PUT',
      body: JSON.stringify({ items }),
    }
  );
}

export async function getPublicResults(publicId: string): Promise<ApiResult<ResultsResponse>> {
  return apiFetch<ResultsResponse>(`/events/${encodeURIComponent(publicId)}/results`);
}

export async function getHostResults(hostToken: string): Promise<ApiResult<ResultsResponse>> {
  return apiFetch<ResultsResponse>(`/host/${encodeURIComponent(hostToken)}/results`);
}

export async function finalizeEvent(publicId: string, slotStartUtc: string, hostToken: string): Promise<ApiResult<null>> {
  return apiFetch<null>(`/events/${encodeURIComponent(publicId)}/finalize`, {
    method: 'POST',
    headers: { 'X-Host-Token': hostToken },
    body: JSON.stringify({ slotStartUtc } as FinalizeEventRequest),
  });
}

export async function getFinalSelection(publicId: string): Promise<ApiResult<EventDetailResponse>> {
  return apiFetch<EventDetailResponse>(`/events/${encodeURIComponent(publicId)}/final`);
}

export function getIcsUrl(publicId: string): string {
  return `${API_BASE}/events/${encodeURIComponent(publicId)}/final.ics`;
}

export async function updateEvent(hostToken: string, eventData: UpdateEventRequest): Promise<ApiResult<null>> {
  return apiFetch<null>(`/host/${encodeURIComponent(hostToken)}`, {
    method: 'PATCH',
    body: JSON.stringify(eventData),
  });
}

export async function deleteEvent(hostToken: string): Promise<ApiResult<null>> {
  return apiFetch<null>(`/host/${encodeURIComponent(hostToken)}`, {
    method: 'DELETE',
  });
}

export async function lookupEvents(hostTokens: string[]): Promise<ApiResult<EventSummaryResponse[]>> {
  return apiFetch<EventSummaryResponse[]>('/events/lookup', {
    method: 'POST',
    body: JSON.stringify({ hostTokens }),
  });
}

export async function getEventNotes(publicId: string): Promise<ApiResult<NoteResponse>> {
  return apiFetch<NoteResponse>(`/events/${encodeURIComponent(publicId)}/notes`);
}

export async function saveEventNotes(hostToken: string, content: string): Promise<ApiResult<NoteResponse>> {
  return apiFetch<NoteResponse>(`/host/${encodeURIComponent(hostToken)}/notes`, {
    method: 'PUT',
    body: JSON.stringify({ content } as SaveNoteRequest),
  });
}

export async function getEventComments(publicId: string): Promise<ApiResult<EventComment[]>> {
  return apiFetch<EventComment[]>(`/events/${encodeURIComponent(publicId)}/comments`);
}

export async function postEventComment(publicId: string, token: string, content: string, isHost: boolean = false): Promise<ApiResult<EventComment>> {
  const headers: Record<string, string> = {};
  if (isHost) headers['X-Host-Token'] = token;
  else headers['X-Participant-Token'] = token;
  return apiFetch<EventComment>(`/events/${encodeURIComponent(publicId)}/comments`, {
    method: 'POST',
    headers,
    body: JSON.stringify({ content } as CreateCommentRequest),
  });
}

export async function listTemplates(): Promise<ApiResult<EventTemplate[]>> {
  return apiFetch<EventTemplate[]>('/templates');
}

export async function createTemplate(data: Record<string, unknown>): Promise<ApiResult<EventTemplate>> {
  return apiFetch<EventTemplate>('/templates', {
    method: 'POST',
    body: JSON.stringify(data),
  });
}

export async function deleteTemplate(id: number): Promise<ApiResult<null>> {
  return apiFetch<null>(`/templates/${id}`, { method: 'DELETE' });
}

export async function getGoogleAuthUrl(): Promise<ApiResult<GoogleAuthUrlResponse>> {
  return apiFetch<GoogleAuthUrlResponse>('/oauth/google/url');
}

export async function addEventToCalendar(publicId: string, hostToken: string, providerUserId: string): Promise<ApiResult<CalendarResponse>> {
  return apiFetch<CalendarResponse>(`/events/${encodeURIComponent(publicId)}/calendar`, {
    method: 'POST',
    headers: { 'X-Host-Token': hostToken },
    body: JSON.stringify({ providerUserId }),
  });
}

export async function getSuggestions(hostToken: string): Promise<ApiResult<SlotSuggestionDto[]>> {
  return apiFetch<SlotSuggestionDto[]>(`/host/${encodeURIComponent(hostToken)}/suggestions`);
}

export async function nudgeNonRespondents(publicId: string, hostToken: string): Promise<ApiResult<NudgeResponse>> {
  return apiFetch<NudgeResponse>(`/events/${encodeURIComponent(publicId)}/nudge`, {
    method: 'POST',
    headers: { 'X-Host-Token': hostToken },
  });
}

export async function getAIStatus(): Promise<ApiResult<AIStatusResponse>> {
  return apiFetch<AIStatusResponse>('/ai/status');
}

export async function parseEventText(text: string): Promise<ApiResult<ParseEventResponse>> {
  return apiFetch<ParseEventResponse>('/ai/parse-event', {
    method: 'POST',
    body: JSON.stringify({ text }),
  });
}

export async function getAISuggestions(hostToken: string): Promise<ApiResult<SlotSuggestionResponse>> {
  return apiFetch<SlotSuggestionResponse>(`/host/${encodeURIComponent(hostToken)}/ai-suggestions`);
}

export async function getInsights(hostTokens: string[]): Promise<ApiResult<InsightDto[]>> {
  return apiFetch<InsightDto[]>('/insights', {
    method: 'POST',
    body: JSON.stringify({ hostTokens }),
  });
}

export async function sendChatMessage(hostToken: string, message: string): Promise<ApiResult<ChatMessage>> {
  return apiFetch<ChatMessage>(`/host/${encodeURIComponent(hostToken)}/chat`, {
    method: 'POST',
    body: JSON.stringify({ message }),
  });
}

export async function getChatHistory(hostToken: string): Promise<ApiResult<ChatMessage[]>> {
  return apiFetch<ChatMessage[]>(`/host/${encodeURIComponent(hostToken)}/chat`);
}

export async function generatePrepNotes(hostToken: string): Promise<ApiResult<GeneratePrepResponse>> {
  return apiFetch<GeneratePrepResponse>(`/host/${encodeURIComponent(hostToken)}/generate-prep`, {
    method: 'POST',
  });
}

export async function generateFollowup(hostToken: string, variant: string): Promise<ApiResult<GenerateFollowupResponse>> {
  return apiFetch<GenerateFollowupResponse>(`/host/${encodeURIComponent(hostToken)}/generate-followup`, {
    method: 'POST',
    body: JSON.stringify({ variant }),
  });
}

export async function getAgentActions(hostToken: string): Promise<ApiResult<AgentAction[]>> {
  return apiFetch<AgentAction[]>(`/host/${encodeURIComponent(hostToken)}/agent-actions`);
}

export async function parseRecurrence(text: string, timezone: string): Promise<ApiResult<ParseRecurrenceResponse>> {
  return apiFetch<ParseRecurrenceResponse>('/ai/parse-recurrence', {
    method: 'POST',
    body: JSON.stringify({ text, timezone }),
  });
}

export async function createEventSeries(eventData: Record<string, unknown>, dates: { startDate: string; endDate: string }[]): Promise<ApiResult<CreateEventResponse[]>> {
  return apiFetch<CreateEventResponse[]>('/ai/create-series', {
    method: 'POST',
    body: JSON.stringify({ eventData, dates }),
  });
}
