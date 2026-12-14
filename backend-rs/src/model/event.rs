use chrono::{DateTime, NaiveDate, NaiveTime, Utc};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ResultsVisibility {
    #[default]
    AggregatePublic,
    HostOnly,
}

impl ResultsVisibility {
    pub fn as_str(self) -> &'static str {
        match self {
            ResultsVisibility::AggregatePublic => "aggregate_public",
            ResultsVisibility::HostOnly => "host_only",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "aggregate_public" => Some(ResultsVisibility::AggregatePublic),
            "host_only" => Some(ResultsVisibility::HostOnly),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Event {
    pub id: i64,
    pub public_id: String,
    pub host_token: String,
    pub title: String,
    pub description: Option<String>,
    pub timezone: String,
    pub slot_minutes: i32,
    pub duration_minutes: i32,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub daily_start_time: NaiveTime,
    pub daily_end_time: NaiveTime,
    pub results_visibility: ResultsVisibility,
    pub view_count: i32,
    pub respondent_count: i32,
    pub final_slot_start: Option<DateTime<Utc>>,
    pub finalized_at: Option<DateTime<Utc>>,
    pub created_at: Option<DateTime<Utc>>,
    pub location: Option<String>,
    pub meeting_url: Option<String>,
    pub deleted_at: Option<DateTime<Utc>>,
    pub user_id: Option<i64>,
    pub deadline: Option<DateTime<Utc>>,
    pub auto_finalize: bool,
    pub reminder_sent_at: Option<DateTime<Utc>>,
    pub agent_enabled: bool,
    pub series_id: Option<String>,
    pub series_index: Option<i32>,
}

impl Event {
    pub fn is_finalized(&self) -> bool {
        self.final_slot_start.is_some()
    }

    pub fn is_deleted(&self) -> bool {
        self.deleted_at.is_some()
    }
}
