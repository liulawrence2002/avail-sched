use chrono::{DateTime, Utc};

#[derive(Clone, Debug, Default)]
pub struct User {
    pub id: i64,
    pub email: String,
    pub password_hash: String,
    pub display_name: Option<String>,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Clone, Debug)]
pub struct UserToken {
    pub id: i64,
    pub provider: String,
    pub provider_user_id: String,
    pub access_token: String,
    pub refresh_token: Option<String>,
    pub expires_at: Option<DateTime<Utc>>,
}

#[derive(Clone, Debug)]
pub struct EventNote {
    pub id: i64,
    pub event_id: i64,
    pub content: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Clone, Debug)]
pub struct EventComment {
    pub id: i64,
    pub event_id: i64,
    pub participant_id: Option<i64>,
    pub author_name: String,
    pub content: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Clone, Debug)]
pub struct EventTemplate {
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
    pub created_at: Option<DateTime<Utc>>,
}

#[derive(Clone, Debug)]
pub struct AgentAction {
    pub id: i64,
    pub action_type: String,
    pub status: String,
    pub payload: Option<String>,
    pub result: Option<String>,
    pub created_at: DateTime<Utc>,
    pub executed_at: Option<DateTime<Utc>>,
}
