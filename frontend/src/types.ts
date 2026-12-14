export interface ApiError {
  status: number;
  message: string;
  body?: unknown;
}

export interface ApiResult<T> {
  ok: boolean;
  data?: T;
  error?: ApiError;
}

export interface User {
  id: number;
  email: string;
  displayName: string;
}

export interface AuthResponse {
  token: string;
  userId: number;
  email: string;
  displayName: string;
}

export interface LoginRequest {
  email: string;
  password: string;
}

export interface RegisterRequest {
  email: string;
  password: string;
  displayName: string;
}

export interface CreateEventRequest {
  title: string;
  description?: string;
  timezone: string;
  slotMinutes: number;
  durationMinutes: number;
  startDate: string;
  endDate: string;
  dailyStartTime: string;
  dailyEndTime: string;
  location?: string;
  meetingUrl?: string;
  resultsVisibility?: string;
  deadline?: string;
  autoFinalize?: boolean;
  agentEnabled?: boolean;
}

export interface CreateEventResponse {
  publicId: string;
  hostToken: string;
  hostLink: string;
}

export interface EventDetailResponse {
  publicId: string;
  title: string;
  description: string | null;
  timezone: string;
  slotMinutes: number;
  durationMinutes: number;
  startDate: string;
  endDate: string;
  dailyStartTime: string;
  dailyEndTime: string;
  location: string | null;
  meetingUrl: string | null;
  resultsVisibility: string;
  candidateSlotsUtc: string[];
  stats: StatsDto;
  finalSelection: FinalSelectionDto | null;
}

export interface EventSummaryResponse {
  publicId: string;
  title: string;
  description: string | null;
  startDate: string | null;
  endDate: string | null;
  finalized: boolean;
  hostToken: string;
  respondentCount: number;
  viewCount: number;
  createdAt: string | null;
  finalizedAt: string | null;
  deadline: string | null;
}

export interface StatsDto {
  viewCount: number;
  respondentCount: number;
}

export interface FinalSelectionDto {
  slotStartUtc: string;
  finalizedAt: string | null;
}

export interface SlotResultDto {
  slotStartUtc: string;
  score: number;
  percentOfMax: number;
  yesCount: number;
  maybeCount: number;
  bribeCount: number;
  noCount: number;
  canAttend: string[];
  cannotAttend: string[];
}

export interface SlotSuggestionDto {
  slotStartUtc: string;
  score: number;
  percentOfMax: number;
  confidenceScore: number;
  reasoning: string;
  yesCount: number;
  maybeCount: number;
  bribeCount: number;
  noCount: number;
}

export interface ResultsResponse {
  publicId: string;
  timezone: string;
  participantCount: number;
  respondentCount: number;
  finalSelection: FinalSelectionDto | null;
  participantDetailsVisible: boolean;
  topSlots: SlotResultDto[];
}

export interface ParticipantAvailabilityResponse {
  displayName: string;
  email: string | null;
  items: AvailabilityItemDto[];
}

export interface AvailabilityItemDto {
  slotStartUtc: string;
  weight: number;
}

export interface JoinParticipantRequest {
  displayName: string;
  email?: string;
}

export interface JoinParticipantResponse {
  participantToken: string;
  participantLink: string;
  existingParticipant: boolean;
}

export interface PutAvailabilityRequest {
  items: AvailabilityItemDto[];
}

export interface InsightDto {
  type: string;
  severity: string;
  title: string;
  description: string;
  hostToken: string;
  publicId: string;
  actionLabel: string;
  actionUrl: string;
}

export interface SlotSuggestionResponse {
  aiEnhanced: boolean;
  suggestions: SlotSuggestionDto[];
}

export interface ChatMessage {
  role: string;
  content: string;
}

export interface NoteResponse {
  id: number;
  content: string;
  createdAt: string;
  updatedAt: string;
}

export interface EventComment {
  id: number;
  eventId: number;
  participantId: number | null;
  authorName: string;
  content: string;
  createdAt: string;
}

export interface EventTemplate {
  id: number;
  name: string;
  description?: string;
  timezone?: string;
  slotMinutes?: number;
  durationMinutes?: number;
  dailyStartTime?: string;
  dailyEndTime?: string;
  resultsVisibility?: string;
  location?: string;
  meetingUrl?: string;
}

export interface AgentAction {
  id: number;
  actionType: string;
  status: string;
  result: string | null;
  createdAt: string;
}

export interface GoogleAuthUrlResponse {
  url: string;
}

export interface CalendarResponse {
  calendarLink?: string;
}

export interface NudgeResponse {
  sent: number;
}

export interface AIStatusResponse {
  available: boolean;
}

export interface ParseEventResponse {
  available: boolean;
  parsed: Record<string, unknown>;
}

export interface GeneratePrepResponse {
  available: boolean;
  content: string;
}

export interface GenerateFollowupResponse {
  available: boolean;
  subject: string;
  body: string;
}

export interface ParseRecurrenceResponse {
  available: boolean;
  dates: { startDate: string; endDate: string }[];
}

export interface CreateEventSeriesRequest {
  eventData: Record<string, unknown>;
  dates: { startDate: string; endDate: string }[];
}

export interface UpdateEventRequest {
  title: string;
  description?: string;
  timezone: string;
  slotMinutes: number;
  durationMinutes: number;
  startDate: string;
  endDate: string;
  dailyStartTime: string;
  dailyEndTime: string;
  location?: string;
  meetingUrl?: string;
  resultsVisibility: string;
}

export interface FinalizeEventRequest {
  slotStartUtc: string;
}

export interface SaveNoteRequest {
  content: string;
}

export interface CreateCommentRequest {
  content: string;
}

export interface LookupEventsRequest {
  hostTokens: string[];
}
