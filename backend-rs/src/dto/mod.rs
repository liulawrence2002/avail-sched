use serde::{Deserialize, Serialize};

// ---------------------------------------------------------------- requests

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateEventRequest {
    pub title: String,
    pub description: Option<String>,
    pub timezone: String,
    pub slot_minutes: i32,
    pub duration_minutes: i32,
    pub start_date: String,
    pub end_date: String,
    pub daily_start_time: String,
    pub daily_end_time: String,
    pub location: Option<String>,
    pub meeting_url: Option<String>,
    pub results_visibility: Option<String>,
    pub deadline: Option<String>,
    pub auto_finalize: Option<bool>,
    pub agent_enabled: Option<bool>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateEventRequest {
    pub title: String,
    pub description: Option<String>,
    pub timezone: String,
    pub slot_minutes: i32,
    pub duration_minutes: i32,
    pub start_date: String,
    pub end_date: String,
    pub daily_start_time: String,
    pub daily_end_time: String,
    pub location: Option<String>,
    pub meeting_url: Option<String>,
    pub results_visibility: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RegisterRequest {
    pub email: String,
    pub password: String,
    pub display_name: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JoinParticipantRequest {
    pub display_name: String,
    pub email: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PutAvailabilityRequest {
    pub items: Vec<AvailabilityItemDto>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AvailabilityItemDto {
    pub slot_start_utc: String,
    pub weight: f64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FinalizeEventRequest {
    pub slot_start_utc: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LookupEventsRequest {
    pub host_tokens: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveNoteRequest {
    pub content: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateCommentRequest {
    pub content: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateTemplateRequest {
    pub name: String,
    pub description: Option<String>,
    pub timezone: Option<String>,
    pub slot_minutes: Option<i32>,
    pub duration_minutes: Option<i32>,
    pub daily_start_time: Option<String>,
    pub daily_end_time: Option<String>,
    pub results_visibility: Option<String>,
    pub location: Option<String>,
    pub meeting_url: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct TextRequest {
    pub text: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct RecurrenceRequest {
    pub text: Option<String>,
    pub timezone: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateSeriesRequest {
    pub event_data: Option<serde_json::Value>,
    #[serde(default)]
    pub dates: Vec<DateRange>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DateRange {
    pub start_date: String,
    pub end_date: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ChatRequest {
    pub message: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InsightsRequest {
    #[serde(default)]
    pub host_tokens: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct FollowupRequest {
    pub variant: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CalendarRequest {
    pub provider_user_id: String,
}

// ---------------------------------------------------------------- responses

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthResponse {
    pub token: String,
    pub user_id: i64,
    pub email: String,
    pub display_name: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateEventResponse {
    pub public_id: String,
    pub host_token: String,
    pub host_link: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JoinParticipantResponse {
    pub participant_token: String,
    pub participant_link: String,
    pub existing_participant: bool,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ParticipantAvailabilityResponse {
    pub display_name: String,
    pub email: Option<String>,
    pub items: Vec<AvailabilityItemDto>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StatsDto {
    pub view_count: i32,
    pub respondent_count: i32,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FinalSelectionDto {
    pub slot_start_utc: String,
    pub finalized_at: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EventDetailResponse {
    pub public_id: String,
    pub title: String,
    pub description: Option<String>,
    pub timezone: String,
    pub slot_minutes: i32,
    pub duration_minutes: i32,
    pub start_date: String,
    pub end_date: String,
    pub daily_start_time: String,
    pub daily_end_time: String,
    pub location: Option<String>,
    pub meeting_url: Option<String>,
    pub results_visibility: String,
    pub candidate_slots_utc: Vec<String>,
    pub stats: StatsDto,
    pub final_selection: Option<FinalSelectionDto>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EventSummaryResponse {
    pub public_id: String,
    pub title: String,
    pub description: Option<String>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub finalized: bool,
    pub host_token: String,
    pub participant_count: i32,
    pub respondent_count: i32,
    pub created_at: Option<String>,
    pub finalized_at: Option<String>,
    pub deadline: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SlotResultDto {
    pub slot_start_utc: String,
    pub score: f64,
    pub percent_of_max: i32,
    pub yes_count: i32,
    pub maybe_count: i32,
    pub bribe_count: i32,
    pub no_count: i32,
    pub can_attend: Vec<String>,
    pub cannot_attend: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResultsResponse {
    pub public_id: String,
    pub timezone: String,
    pub participant_count: i32,
    pub respondent_count: i32,
    pub final_selection: Option<FinalSelectionDto>,
    pub participant_details_visible: bool,
    pub top_slots: Vec<SlotResultDto>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SlotSuggestionDto {
    pub slot_start_utc: String,
    pub score: f64,
    pub percent_of_max: i32,
    pub confidence_score: i32,
    pub reasoning: String,
    pub yes_count: i32,
    pub maybe_count: i32,
    pub bribe_count: i32,
    pub no_count: i32,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InsightDto {
    #[serde(rename = "type")]
    pub insight_type: String,
    pub severity: String,
    pub title: String,
    pub message: String,
    pub host_token: String,
    pub public_id: String,
    pub action_label: String,
    pub action_url: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NoteResponse {
    pub id: i64,
    pub content: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EventCommentResponse {
    pub id: i64,
    pub event_id: i64,
    pub participant_id: Option<i64>,
    pub author_name: String,
    pub content: String,
    pub created_at: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EventTemplateResponse {
    pub id: i64,
    pub name: String,
    pub description: Option<String>,
    pub timezone: Option<String>,
    pub slot_minutes: Option<i32>,
    pub duration_minutes: Option<i32>,
    pub daily_start_time: Option<String>,
    pub daily_end_time: Option<String>,
    pub results_visibility: Option<String>,
    pub location: Option<String>,
    pub meeting_url: Option<String>,
    pub created_at: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatMessageResponse {
    pub role: String,
    pub content: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentActionResponse {
    pub id: i64,
    pub action_type: String,
    pub status: String,
    pub payload: Option<String>,
    pub result: Option<String>,
    pub created_at: String,
    pub executed_at: Option<String>,
}
