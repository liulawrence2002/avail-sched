use std::collections::HashMap;

use chrono::Local;
use serde_json::{json, Map, Value};

use crate::config::Config;

const MAX_RETRIES: usize = 2;

// Prompt text is ported verbatim from the Java AIService text blocks.

const PARSE_EVENT_PROMPT: &str = r#"You are a scheduling assistant. Today's date is $DATE.
Parse the user's event description into structured JSON fields.
Return ONLY valid JSON with these optional fields:
{
  "title": "string",
  "description": "string or null",
  "startDate": "YYYY-MM-DD",
  "endDate": "YYYY-MM-DD",
  "dailyStartTime": "HH:mm",
  "dailyEndTime": "HH:mm",
  "slotMinutes": 15|30|60,
  "durationMinutes": 30|60|90,
  "location": "string or null",
  "meetingUrl": "string or null"
}
Only include fields you can confidently extract. For relative dates like "next Tuesday",
resolve them to actual dates. If a day range is given like "Tuesday-Thursday", set startDate
to the Tuesday and endDate to the Thursday. If a time range like "12-2pm" is given, set
dailyStartTime and dailyEndTime. Infer slotMinutes from context (e.g., "30 min slots" → 30).
"#;

const SUGGESTION_PROMPT: &str = r#"You are a scheduling advisor. Given event details and slot availability data,
provide a concise, friendly analysis of each time slot. Mention specific participant
names and patterns. Keep each slot explanation to 1-2 sentences. Return a JSON array
of objects with "slotStartUtc" and "reasoning" fields.
"#;

const CHAT_SYSTEM_PROMPT: &str = r#"You are an AI scheduling assistant for Goblin Scheduler. You help event hosts
manage their events. You can answer questions about participant availability,
suggest times, draft messages, and provide actionable advice.
Be concise and helpful. Use the event context provided.

"#;

const MEETING_PREP_PROMPT: &str = r#"You are a meeting preparation assistant. Generate well-structured meeting prep notes
in markdown format. Include:
- Meeting overview (title, time, attendees)
- Suggested agenda items (based on title/description)
- Logistics checklist
- Action items template
Keep it professional and concise.
"#;

const FOLLOWUP_PROMPT: &str = r#"Generate a $VARIANT message for a scheduled meeting. Return JSON with "subject" and "body" fields.
The body should be ready to copy-paste into email or Slack. Keep it warm but professional.
Do not use markdown in the body — use plain text.
"#;

const AGENT_PROMPT: &str = r#"You are an autonomous scheduling agent. Given the current state of an event,
decide if any action should be taken. Return JSON with:
{
  "action": "none" | "send_reminder" | "suggest_finalize" | "status_update" | "stuck_alert",
  "reason": "why this action",
  "message": "message to include if applicable"
}
Only suggest actions that are genuinely helpful. Prefer "none" if the event
is progressing normally. Consider:
- Low response rate after significant time
- Strong consensus on a slot (ready to finalize)
- Event approaching deadline with no action
- Stale event with no activity
"#;

const RECURRENCE_PROMPT: &str = r#"You are a date parser. Today is $DATE, timezone $TZ.
Parse the recurrence pattern into concrete event dates.
Return a JSON array of objects with "startDate" (YYYY-MM-DD) and "endDate" (YYYY-MM-DD) fields.
Each object represents one occurrence. Resolve all relative dates.
Examples:
- "every Friday for 4 weeks" → 4 objects, each with startDate = endDate = that Friday
- "every other Tuesday from May to June" → objects for alternating Tuesdays
"#;

/// Gemini client. Mirrors the Java `AIService`: same prompts, same request
/// body, same text extraction and the same no-key fallbacks.
#[derive(Clone)]
pub struct AiService {
    api_key: String,
    model: String,
    base_url: String,
    max_tokens: u32,
    client: reqwest::Client,
}

impl AiService {
    pub fn from_config(config: &Config) -> Self {
        Self {
            api_key: config.gemini_api_key.clone(),
            model: config.gemini_model.clone(),
            base_url: config.gemini_base_url.trim_end_matches('/').to_string(),
            max_tokens: config.gemini_max_tokens,
            client: reqwest::Client::new(),
        }
    }

    pub fn is_available(&self) -> bool {
        !self.api_key.trim().is_empty()
    }

    /// Parse a natural language event description into structured fields.
    pub async fn parse_event_description(&self, text: &str) -> Map<String, Value> {
        let prompt = PARSE_EVENT_PROMPT.replace("$DATE", &today());
        match self.call_gemini(&prompt, text).await {
            None => Map::new(),
            Some(response) => parse_json_response(&response),
        }
    }

    /// Generate AI-enhanced reasoning for slot suggestions.
    pub async fn generate_suggestion_reasoning(
        &self,
        event_title: &str,
        slot_data: &[Value],
    ) -> Option<String> {
        let user_message = format!("Event: {event_title}\nSlot data: {}", to_json(&slot_data));
        self.call_gemini(SUGGESTION_PROMPT, &user_message).await
    }

    /// Chat with context about an event; returns the assistant response.
    pub async fn chat(
        &self,
        system_context: &str,
        messages: &[(String, String)],
    ) -> Option<String> {
        let system_prompt = format!("{CHAT_SYSTEM_PROMPT}{system_context}");
        self.call_gemini_with_history(&system_prompt, messages)
            .await
    }

    /// Generate meeting prep notes for a finalized event.
    pub async fn generate_meeting_prep(
        &self,
        event_title: &str,
        event_description: Option<&str>,
        participants: &[String],
        existing_notes: Option<&str>,
        final_time: &str,
    ) -> Option<String> {
        let user_message = format!(
            "Title: {event_title}\nDescription: {}\nParticipants: {}\nExisting notes: {}\nFinal time: {final_time}",
            event_description.unwrap_or("None"),
            participants.join(", "),
            existing_notes.unwrap_or("None"),
        );
        self.call_gemini(MEETING_PREP_PROMPT, &user_message).await
    }

    /// Generate a follow-up message (confirmation or thank-you).
    pub async fn generate_followup(
        &self,
        variant: &str,
        event_title: &str,
        final_time: &str,
        participants: &[String],
    ) -> HashMap<String, String> {
        let variant_label = if variant == "confirmation" {
            "confirmation/calendar invite"
        } else {
            "thank-you/follow-up"
        };
        let prompt = FOLLOWUP_PROMPT.replace("$VARIANT", variant_label);
        let user_message = format!(
            "Event: {event_title}\nFinal time: {final_time}\nParticipants: {}",
            participants.join(", ")
        );
        match self.call_gemini(&prompt, &user_message).await {
            None => HashMap::from([
                ("subject".to_string(), event_title.to_string()),
                ("body".to_string(), String::new()),
            ]),
            Some(response) => parse_json_string_map(&response),
        }
    }

    /// Agent decision: given event state, decide what action to take.
    pub async fn agent_decide(&self, event_state: &Value) -> Value {
        let response = self.call_gemini(AGENT_PROMPT, &to_json(event_state)).await;
        match response {
            None => json!({ "action": "none", "reason": "AI unavailable" }),
            Some(response) => Value::Object(parse_json_response(&response)),
        }
    }

    /// Parse a natural language recurrence pattern into concrete dates.
    pub async fn parse_recurrence(&self, text: &str, timezone: &str) -> Vec<Value> {
        let prompt = RECURRENCE_PROMPT
            .replace("$DATE", &today())
            .replace("$TZ", timezone);
        match self.call_gemini(&prompt, text).await {
            None => Vec::new(),
            Some(response) => parse_json_list(&response),
        }
    }

    // ── Gemini API helpers ──────────────────────────────────────────────────

    /// Java `callGemini`: up to 3 attempts, no backoff. A response that parses
    /// but carries no text is returned as `None` without a retry.
    async fn call_gemini(&self, system_prompt: &str, user_message: &str) -> Option<String> {
        if !self.is_available() {
            tracing::debug!("Gemini API not configured, skipping AI call");
            return None;
        }
        let messages = [("user".to_string(), user_message.to_string())];
        for attempt in 0..=MAX_RETRIES {
            match self.request_once(system_prompt, &messages).await {
                Ok(text) => return text,
                Err(()) => {
                    tracing::warn!("Gemini API call failed (attempt {})", attempt + 1);
                    if attempt == MAX_RETRIES {
                        tracing::error!("Gemini API call exhausted retries");
                        return None;
                    }
                }
            }
        }
        None
    }

    /// Java `callGeminiWithHistory`: a single attempt, no retry.
    async fn call_gemini_with_history(
        &self,
        system_prompt: &str,
        messages: &[(String, String)],
    ) -> Option<String> {
        if !self.is_available() {
            return None;
        }
        match self.request_once(system_prompt, messages).await {
            Ok(text) => text,
            Err(()) => {
                tracing::error!("Gemini chat API call failed");
                None
            }
        }
    }

    /// `Ok` carries the extracted text (which may be absent); `Err` marks a
    /// transport or status failure that `call_gemini` retries.
    async fn request_once(
        &self,
        system_prompt: &str,
        messages: &[(String, String)],
    ) -> Result<Option<String>, ()> {
        let url = format!(
            "{}/v1beta/models/{}:generateContent",
            self.base_url, self.model
        );
        let body = self.gemini_body(system_prompt, messages);
        let response = self
            .client
            .post(&url)
            .header("x-goog-api-key", &self.api_key)
            .header("Content-Type", "application/json")
            .json(&body)
            .send()
            .await
            .map_err(|e| tracing::warn!("Gemini request failed: {e}"))?;
        if !response.status().is_success() {
            tracing::warn!("Gemini API returned status {}", response.status());
            return Err(());
        }
        let text = response
            .text()
            .await
            .map_err(|e| tracing::warn!("Gemini response read failed: {e}"))?;
        Ok(extract_gemini_text(&text))
    }

    /// Build Gemini API request body.
    /// Format: `{ systemInstruction: {parts: [{text}]}, contents: [{role, parts: [{text}]}], generationConfig }`
    /// Gemini uses "model" instead of "assistant" for the AI role.
    fn gemini_body(&self, system_prompt: &str, messages: &[(String, String)]) -> Value {
        let contents: Vec<Value> = messages
            .iter()
            .map(|(role, content)| {
                json!({
                    "role": if role == "assistant" { "model" } else { "user" },
                    "parts": [{ "text": content }],
                })
            })
            .collect();
        json!({
            "systemInstruction": { "parts": [{ "text": system_prompt }] },
            "contents": contents,
            "generationConfig": { "maxOutputTokens": self.max_tokens },
        })
    }
}

fn today() -> String {
    Local::now().date_naive().to_string()
}

fn to_json<T: serde::Serialize>(value: &T) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| "null".to_string())
}

// ── Gemini response parsing ─────────────────────────────────────────────────

/// Extract text from Gemini API response JSON.
/// Response format: `{"candidates": [{"content": {"parts": [{"text": "..."}]}}]}`
fn extract_gemini_text(response_json: &str) -> Option<String> {
    match serde_json::from_str::<Value>(response_json) {
        Ok(value) => value
            .get("candidates")?
            .get(0)?
            .get("content")?
            .get("parts")?
            .get(0)?
            .get("text")?
            .as_str()
            .map(str::to_string),
        Err(_) => extract_text_fallback(response_json),
    }
}

/// Fallback text extraction if JSON parsing fails. Mirrors the Java scanner:
/// find `"text"`, then `:`, then the opening quote, and decode escapes until
/// the closing quote (or end of input).
fn extract_text_fallback(response_json: &str) -> Option<String> {
    let text_start = response_json.find("\"text\"")?;
    let colon = text_start + response_json[text_start..].find(':')?;
    let quote = colon + 1 + response_json[colon + 1..].find('"')?;

    let mut out = String::new();
    let mut escaped = false;
    for c in response_json[quote + 1..].chars() {
        if escaped {
            match c {
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                'n' => out.push('\n'),
                't' => out.push('\t'),
                'r' => out.push('\r'),
                other => {
                    out.push('\\');
                    out.push(other);
                }
            }
            escaped = false;
        } else if c == '\\' {
            escaped = true;
        } else if c == '"' {
            break;
        } else {
            out.push(c);
        }
    }
    Some(out)
}

// ── JSON parsing helpers ───────────────────────────────────────────────────

fn parse_json_response(text: &str) -> Map<String, Value> {
    let Some(json) = extract_json_block(text) else {
        return Map::new();
    };
    match serde_json::from_str::<Value>(json) {
        Ok(Value::Object(map)) => map,
        _ => Map::new(),
    }
}

fn parse_json_string_map(text: &str) -> HashMap<String, String> {
    parse_json_response(text)
        .into_iter()
        .map(|(k, v)| (k, value_to_string(&v)))
        .collect()
}

fn value_to_string(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

fn parse_json_list(text: &str) -> Vec<Value> {
    let Some(json) = extract_json_block(text) else {
        return Vec::new();
    };
    match serde_json::from_str::<Value>(json) {
        Ok(Value::Array(items)) => items,
        _ => Vec::new(),
    }
}

/// First balanced JSON block: an object if `{` comes before `[`, otherwise an
/// array. String contents and escapes are respected while matching brackets.
fn extract_json_block(text: &str) -> Option<&str> {
    let obj_start = text.find('{');
    let arr_start = text.find('[');
    let (start, open, close) = match (obj_start, arr_start) {
        (Some(o), Some(a)) if o < a => (o, '{', '}'),
        (Some(_), Some(a)) => (a, '[', ']'),
        (Some(o), None) => (o, '{', '}'),
        (None, Some(a)) => (a, '[', ']'),
        (None, None) => return None,
    };

    let mut depth = 0i32;
    let mut in_string = false;
    let mut escaped = false;
    for (offset, c) in text[start..].char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if c == '\\' {
            escaped = true;
            continue;
        }
        if c == '"' {
            in_string = !in_string;
            continue;
        }
        if in_string {
            continue;
        }
        if c == open {
            depth += 1;
        } else if c == close {
            depth -= 1;
            if depth == 0 {
                return Some(&text[start..start + offset + c.len_utf8()]);
            }
        }
    }
    None
}

/// Port of the controller helper: the first balanced JSON array, or `[]`.
pub fn extract_json_array(text: &str) -> &str {
    let Some(start) = text.find('[') else {
        return "[]";
    };
    let mut depth = 0i32;
    let mut in_string = false;
    let mut escaped = false;
    for (offset, c) in text[start..].char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if c == '\\' {
            escaped = true;
            continue;
        }
        if c == '"' {
            in_string = !in_string;
            continue;
        }
        if in_string {
            continue;
        }
        if c == '[' {
            depth += 1;
        } else if c == ']' {
            depth -= 1;
            if depth == 0 {
                return &text[start..start + offset + c.len_utf8()];
            }
        }
    }
    "[]"
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    fn unavailable() -> AiService {
        AiService::from_config(&Config::for_tests())
    }

    #[test]
    fn extracts_the_first_balanced_object() {
        assert_eq!(
            extract_json_block("```json\n{\"title\": \"Lunch\"}\n```"),
            Some("{\"title\": \"Lunch\"}")
        );
        // Nested objects and braces inside strings do not end the block early.
        let text = "prefix {\"a\": \"}{\", \"b\": {\"c\": 2}} suffix";
        assert_eq!(
            extract_json_block(text),
            Some("{\"a\": \"}{\", \"b\": {\"c\": 2}}")
        );
        // Escaped quotes inside a string keep the scanner in the string.
        assert_eq!(
            extract_json_block(r#"{"a": "say \"hi\""} tail"#),
            Some(r#"{"a": "say \"hi\""}"#)
        );
    }

    #[test]
    fn extracts_arrays_and_prefers_whichever_comes_first() {
        assert_eq!(
            extract_json_block("dates: [{\"startDate\": \"2026-01-05\"}]"),
            Some("[{\"startDate\": \"2026-01-05\"}]")
        );
        assert_eq!(
            extract_json_block("first [1, 2] then {\"a\": 1}"),
            Some("[1, 2]")
        );
        assert_eq!(
            extract_json_block("first {\"a\": 1} then [1, 2]"),
            Some("{\"a\": 1}")
        );
    }

    #[test]
    fn unbalanced_or_absent_json_is_none() {
        assert_eq!(extract_json_block("no json here"), None);
        assert_eq!(extract_json_block("{\"a\": 1"), None);
        assert_eq!(extract_json_block("[1, 2"), None);
        assert_eq!(extract_json_block(""), None);
    }

    #[test]
    fn json_array_helper_falls_back_to_empty_array() {
        assert_eq!(
            extract_json_array("reasoning [{\"a\": 1}] more"),
            "[{\"a\": 1}]"
        );
        assert_eq!(extract_json_array("no array"), "[]");
        assert_eq!(extract_json_array("[unbalanced"), "[]");
    }

    #[test]
    fn parses_structured_responses() {
        let map = parse_json_response("Sure! {\"title\": \"Dinner\", \"slotMinutes\": 30}");
        assert_eq!(map.get("title").unwrap(), "Dinner");
        assert_eq!(map.get("slotMinutes").unwrap(), 30);
        assert!(parse_json_response("[1, 2]").is_empty());
        assert!(parse_json_response("not json").is_empty());

        let string_map = parse_json_string_map("{\"subject\": \"Hi\", \"body\": null}");
        assert_eq!(string_map.get("subject").unwrap(), "Hi");
        assert_eq!(string_map.get("body").unwrap(), "");

        let list =
            parse_json_list("[{\"startDate\": \"2026-01-05\"}, {\"startDate\": \"2026-01-12\"}]");
        assert_eq!(list.len(), 2);
        assert!(parse_json_list("{\"a\": 1}").is_empty());
    }

    #[test]
    fn gemini_text_comes_from_the_first_candidate_part() {
        let response = r#"{"candidates": [{"content": {"parts": [{"text": "hello"}]}}]}"#;
        assert_eq!(extract_gemini_text(response), Some("hello".to_string()));
        assert_eq!(extract_gemini_text(r#"{"candidates": []}"#), None);
        assert_eq!(
            extract_gemini_text(r#"{"candidates": [{"content": {}}]}"#),
            None
        );
        // Invalid JSON falls back to the manual scanner, escapes included.
        let broken = r#"{"candidates": [{"content": {"parts": [{"text": "line\nquote \" done"#;
        assert_eq!(
            extract_gemini_text(broken),
            Some("line\nquote \" done".to_string())
        );
    }

    #[tokio::test]
    async fn no_key_returns_the_java_fallbacks() {
        let ai = unavailable();
        assert!(!ai.is_available());
        assert!(ai
            .parse_event_description("Lunch tomorrow")
            .await
            .is_empty());
        assert!(ai
            .generate_suggestion_reasoning("Dinner", &[])
            .await
            .is_none());
        assert!(ai.chat("context", &[]).await.is_none());
        assert!(ai
            .generate_meeting_prep("Dinner", None, &[], None, "2026-01-05T09:00:00Z")
            .await
            .is_none());
        let followup = ai
            .generate_followup("confirmation", "Dinner", "", &[])
            .await;
        assert_eq!(followup.get("subject").map(String::as_str), Some("Dinner"));
        assert_eq!(followup.get("body").map(String::as_str), Some(""));
        assert_eq!(ai.agent_decide(&json!({})).await["action"], "none");
        assert_eq!(
            ai.agent_decide(&json!({})).await["reason"],
            "AI unavailable"
        );
        assert!(ai.parse_recurrence("every Friday", "UTC").await.is_empty());
    }

    // ── Retry counts against a fake Gemini endpoint ────────────────────────

    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    use axum::extract::State;
    use axum::http::StatusCode;
    use axum::response::IntoResponse;
    use axum::{Json, Router};

    #[derive(Clone)]
    struct FakeGemini {
        counter: Arc<AtomicUsize>,
        status: StatusCode,
        body: Value,
    }

    async fn respond(State(state): State<FakeGemini>) -> impl IntoResponse {
        state.counter.fetch_add(1, Ordering::SeqCst);
        (state.status, Json(state.body.clone()))
    }

    /// Serves any path on a random localhost port and counts requests.
    async fn fake_gemini(status: StatusCode, body: Value) -> (String, Arc<AtomicUsize>) {
        let counter = Arc::new(AtomicUsize::new(0));
        let app = Router::new().fallback(respond).with_state(FakeGemini {
            counter: counter.clone(),
            status,
            body,
        });
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        (format!("http://{addr}"), counter)
    }

    fn with_key(base_url: &str) -> Config {
        let mut config = Config::for_tests();
        config.gemini_api_key = "test-key".into();
        config.gemini_base_url = base_url.to_string();
        config
    }

    #[tokio::test]
    async fn generate_content_retries_three_times_but_chat_only_once() {
        let (base_url, counter) = fake_gemini(
            StatusCode::INTERNAL_SERVER_ERROR,
            json!({ "error": "boom" }),
        )
        .await;
        let ai = AiService::from_config(&with_key(&base_url));

        // callGemini: 1 initial attempt + MAX_RETRIES (2), no backoff.
        assert!(ai.parse_event_description("Lunch").await.is_empty());
        assert_eq!(counter.load(Ordering::SeqCst), 3);

        // callGeminiWithHistory never retries.
        counter.store(0, Ordering::SeqCst);
        assert!(ai.chat("context", &[]).await.is_none());
        assert_eq!(counter.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn a_textless_success_response_is_not_retried() {
        let (base_url, counter) = fake_gemini(StatusCode::OK, json!({ "candidates": [] })).await;
        let ai = AiService::from_config(&with_key(&base_url));
        assert!(ai.parse_event_description("Lunch").await.is_empty());
        assert_eq!(counter.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn successful_generation_extracts_the_text() {
        let body = json!({
            "candidates": [{
                "content": { "parts": [{ "text": "{\"title\": \"Lunch\", \"slotMinutes\": 30}" }] }
            }]
        });
        let (base_url, counter) = fake_gemini(StatusCode::OK, body).await;
        let ai = AiService::from_config(&with_key(&base_url));
        let parsed = ai.parse_event_description("Lunch with Ada at noon").await;
        assert_eq!(parsed.get("title").unwrap(), "Lunch");
        assert_eq!(parsed.get("slotMinutes").unwrap(), 30);
        assert_eq!(counter.load(Ordering::SeqCst), 1);
    }
}
