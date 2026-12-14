use chrono::{DateTime, Utc};

#[derive(Clone, Debug, Default)]
pub struct Participant {
    pub id: i64,
    pub event_id: i64,
    pub token: String,
    pub display_name: String,
    pub email: Option<String>,
    pub created_at: Option<DateTime<Utc>>,
}

#[derive(Clone, Debug)]
pub struct AvailabilityItem {
    pub id: i64,
    pub participant_id: i64,
    pub slot_start: DateTime<Utc>,
    /// Weight in hundredths: 100 = 1.0, 60 = 0.6, 30 = 0.3. Exact integer arithmetic.
    pub weight_hundredths: i64,
}

impl AvailabilityItem {
    pub fn weight(&self) -> f64 {
        self.weight_hundredths as f64 / 100.0
    }
}

/// One row of the results LEFT JOIN.
#[derive(Clone, Debug)]
pub struct ParticipantAvailabilityView {
    pub participant_id: i64,
    pub display_name: String,
    #[allow(dead_code)]
    pub email: Option<String>,
    pub slot_start: Option<DateTime<Utc>>,
    pub weight_hundredths: Option<i64>,
}
