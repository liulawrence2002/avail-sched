use axum_test::TestServer;
use goblin_scheduler::config::Config;
use goblin_scheduler::routes;
use serde_json::json;
use sqlx::sqlite::SqlitePoolOptions;

async fn test_server() -> TestServer {
    let _ = tracing_subscriber::fmt()
        .with_env_filter("goblin_scheduler=debug")
        .try_init();
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .expect("in-memory sqlite");
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("migrations");
    let app = routes::router(pool, Config::for_tests());
    TestServer::new(app).expect("test server")
}

#[tokio::test]
async fn serves_spa_and_keeps_api_404_json() {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .expect("in-memory sqlite");
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("migrations");
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(dir.path().join("index.html"), "<html>goblin-spa</html>").expect("index");
    let app = routes::router_with_static(pool, Config::for_tests(), Some(dir.path().to_path_buf()));
    let server = TestServer::new(app).expect("test server");

    let response = server.get("/").await;
    response.assert_status_ok();
    assert!(response.text().contains("goblin-spa"));

    // client-side route falls back to the SPA
    let response = server.get("/host/some-token").await;
    response.assert_status_ok();
    assert!(response.text().contains("goblin-spa"));

    // unknown API paths stay JSON
    let response = server.get("/api/does-not-exist").await;
    response.assert_status_not_found();
    let body: serde_json::Value = response.json();
    assert_eq!(body["message"], "Not found");
}

#[tokio::test]
async fn full_event_lifecycle() {
    let server = test_server().await;

    // register
    let response = server
        .post("/api/auth/register")
        .json(&json!({
            "email": "smoke@test.dev",
            "password": "password123",
            "displayName": "Smoke"
        }))
        .await;
    response.assert_status_ok();
    let auth: serde_json::Value = response.json();
    let jwt = auth["token"].as_str().expect("jwt").to_string();

    // duplicate registration conflicts
    let response = server
        .post("/api/auth/register")
        .json(&json!({
            "email": "smoke@test.dev",
            "password": "password123",
            "displayName": "Smoke"
        }))
        .await;
    response.assert_status_conflict();

    // create event
    let response = server
        .post("/api/events")
        .add_header("Authorization", format!("Bearer {jwt}"))
        .json(&json!({
            "title": "Smoke Dinner",
            "timezone": "America/New_York",
            "slotMinutes": 30,
            "durationMinutes": 60,
            "startDate": "2026-01-05",
            "endDate": "2026-01-05",
            "dailyStartTime": "18:00",
            "dailyEndTime": "20:00"
        }))
        .await;
    response.assert_status_ok();
    let created: serde_json::Value = response.json();
    let public_id = created["publicId"].as_str().unwrap().to_string();
    let host_token = created["hostToken"].as_str().unwrap().to_string();
    assert_eq!(public_id.len(), 16);
    assert_eq!(host_token.len(), 32);

    // public detail without a JWT, view count increments
    let detail: serde_json::Value = server.get(&format!("/api/events/{public_id}")).await.json();
    assert_eq!(detail["title"], "Smoke Dinner");
    assert_eq!(detail["stats"]["viewCount"], 1);
    let slots = detail["candidateSlotsUtc"].as_array().unwrap();
    assert_eq!(slots.len(), 4);
    let first_slot = slots[0].as_str().unwrap().to_string();

    // join as guest
    let response = server
        .post(&format!("/api/events/{public_id}/participants"))
        .json(&json!({ "displayName": "Guest", "email": "guest@test.dev" }))
        .await;
    response.assert_status_ok();
    let joined: serde_json::Value = response.json();
    let participant_token = joined["participantToken"].as_str().unwrap().to_string();
    assert_eq!(joined["existingParticipant"], false);

    // re-join with the same email returns the same participant
    let rejoined: serde_json::Value = server
        .post(&format!("/api/events/{public_id}/participants"))
        .json(&json!({ "displayName": "Guest Again", "email": "guest@test.dev" }))
        .await
        .json();
    assert_eq!(rejoined["participantToken"], participant_token);
    assert_eq!(rejoined["existingParticipant"], true);

    // save availability, one invalid slot dropped
    let response = server
        .put(&format!(
            "/api/events/{public_id}/participants/{participant_token}/availability"
        ))
        .json(&json!({
            "items": [
                { "slotStartUtc": first_slot, "weight": 1.0 },
                { "slotStartUtc": "2026-01-05T23:30:00Z", "weight": 0.6 },
                { "slotStartUtc": "1999-01-01T00:00:00Z", "weight": 0.3 }
            ]
        }))
        .await;
    response.assert_status(axum::http::StatusCode::NO_CONTENT);

    let saved_response = server
        .get(&format!(
            "/api/events/{public_id}/participants/{participant_token}/availability"
        ))
        .await;
    saved_response.assert_status_ok();
    let saved: serde_json::Value = saved_response.json();
    assert_eq!(saved["items"].as_array().unwrap().len(), 2);

    // results
    let results: serde_json::Value = server
        .get(&format!("/api/events/{public_id}/results"))
        .await
        .json();
    assert_eq!(results["participantCount"], 1);
    assert_eq!(results["topSlots"][0]["yesCount"], 1);
    assert!(results["topSlots"][0]["canAttend"]
        .as_array()
        .unwrap()
        .is_empty());

    // host results expose attendee names
    let host: serde_json::Value = server
        .get(&format!("/api/host/{host_token}/results"))
        .await
        .json();
    assert_eq!(host["participantDetailsVisible"], true);
    assert!(!host["topSlots"][0]["canAttend"]
        .as_array()
        .unwrap()
        .is_empty());

    // wrong host header is a validation error
    let response = server
        .post(&format!("/api/events/{public_id}/finalize"))
        .add_header("X-Host-Token", "wrong")
        .json(&json!({ "slotStartUtc": first_slot }))
        .await;
    response.assert_status_bad_request();

    // finalize
    let response = server
        .post(&format!("/api/events/{public_id}/finalize"))
        .add_header("X-Host-Token", &host_token)
        .json(&json!({ "slotStartUtc": first_slot }))
        .await;
    response.assert_status_ok();

    // second finalize conflicts
    let response = server
        .post(&format!("/api/events/{public_id}/finalize"))
        .add_header("X-Host-Token", &host_token)
        .json(&json!({ "slotStartUtc": first_slot }))
        .await;
    response.assert_status_conflict();

    // ICS download
    let response = server
        .get(&format!("/api/events/{public_id}/final.ics"))
        .await;
    response.assert_status_ok();
    let body = response.text();
    assert!(body.starts_with("BEGIN:VCALENDAR"));
    assert!(body.contains("DTSTART:"));

    // availability is closed after finalize
    let response = server
        .put(&format!(
            "/api/events/{public_id}/participants/{participant_token}/availability"
        ))
        .json(&json!({ "items": [] }))
        .await;
    response.assert_status_conflict();

    // host-only visibility blocks public results
    let response = server
        .patch(&format!("/api/host/{host_token}"))
        .json(&json!({
            "title": "Smoke Dinner 2",
            "timezone": "America/New_York",
            "slotMinutes": 30,
            "durationMinutes": 60,
            "startDate": "2026-01-05",
            "endDate": "2026-01-05",
            "dailyStartTime": "18:00",
            "dailyEndTime": "20:00"
        }))
        .await;
    response.assert_status_conflict(); // finalized events cannot be edited

    // soft delete then 404
    let response = server.delete(&format!("/api/host/{host_token}")).await;
    response.assert_status(axum::http::StatusCode::NO_CONTENT);
    let response = server.get(&format!("/api/events/{public_id}")).await;
    response.assert_status_not_found();
}

async fn register(server: &TestServer, email: &str) -> String {
    let auth: serde_json::Value = server
        .post("/api/auth/register")
        .json(&json!({
            "email": email,
            "password": "password123",
            "displayName": "AI Smoke"
        }))
        .await
        .json();
    auth["token"].as_str().expect("jwt").to_string()
}

async fn create_event(server: &TestServer, jwt: &str, deadline: Option<&str>) -> (String, String) {
    let mut payload = json!({
        "title": "AI Smoke",
        "timezone": "UTC",
        "slotMinutes": 30,
        "durationMinutes": 60,
        "startDate": "2026-03-02",
        "endDate": "2026-03-02",
        "dailyStartTime": "09:00",
        "dailyEndTime": "11:00"
    });
    if let Some(deadline) = deadline {
        payload["deadline"] = json!(deadline);
    }
    let created: serde_json::Value = server
        .post("/api/events")
        .add_header("Authorization", format!("Bearer {jwt}"))
        .json(&payload)
        .await
        .json();
    (
        created["publicId"].as_str().unwrap().to_string(),
        created["hostToken"].as_str().unwrap().to_string(),
    )
}

#[tokio::test]
async fn ai_and_insight_routes_without_a_key() {
    let server = test_server().await;
    let jwt = register(&server, "ai@test.dev").await;
    let deadline = (chrono::Utc::now() + chrono::Duration::hours(2))
        .to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
    let (_public_id, host_token) = create_event(&server, &jwt, Some(&deadline)).await;

    // Status and the no-key fallbacks documented in the Java controller.
    let status: serde_json::Value = server.get("/api/ai/status").await.json();
    assert_eq!(status, json!({ "available": false }));

    let parsed: serde_json::Value = server
        .post("/api/ai/parse-event")
        .json(&json!({ "text": "Lunch tomorrow" }))
        .await
        .json();
    assert_eq!(parsed, json!({ "available": false, "parsed": {} }));

    // The availability check runs before the text validation, like Java.
    let no_text = server.post("/api/ai/parse-event").json(&json!({})).await;
    no_text.assert_status_ok();

    let recurrence: serde_json::Value = server
        .post("/api/ai/parse-recurrence")
        .json(&json!({ "text": "every Friday" }))
        .await
        .json();
    assert_eq!(recurrence, json!({ "available": false, "dates": [] }));

    let prep: serde_json::Value = server
        .post(&format!("/api/host/{host_token}/generate-prep"))
        .await
        .json();
    assert_eq!(prep, json!({ "available": false, "content": "" }));

    let followup: serde_json::Value = server
        .post(&format!("/api/host/{host_token}/generate-followup"))
        .json(&json!({ "variant": "confirmation" }))
        .await
        .json();
    assert_eq!(
        followup,
        json!({ "available": false, "subject": "", "body": "" })
    );

    // Chat without a key answers with the unavailable message and stores nothing.
    let reply: serde_json::Value = server
        .post(&format!("/api/host/{host_token}/chat"))
        .json(&json!({ "message": "hi" }))
        .await
        .json();
    assert_eq!(reply["role"], "assistant");
    assert!(reply["content"].as_str().unwrap().contains("unavailable"));
    let history: serde_json::Value = server
        .get(&format!("/api/host/{host_token}/chat"))
        .await
        .json();
    assert_eq!(history, json!([]));

    let suggestions: serde_json::Value = server
        .get(&format!("/api/host/{host_token}/ai-suggestions"))
        .await
        .json();
    assert_eq!(suggestions["aiEnhanced"], false);

    // The approaching deadline rule fires through the HTTP layer.
    let insights: serde_json::Value = server
        .post("/api/insights")
        .json(&json!({ "hostTokens": [host_token] }))
        .await
        .json();
    let insights = insights.as_array().unwrap();
    assert!(insights.iter().any(|i| i["type"] == "APPROACHING_DEADLINE"));
    assert!(insights
        .iter()
        .all(|i| i["actionUrl"] == json!(format!("/host/{host_token}"))));

    let empty: serde_json::Value = server
        .post("/api/insights")
        .json(&json!({ "hostTokens": [] }))
        .await
        .json();
    assert_eq!(empty, json!([]));

    // Series creation fills the per-occurrence dates over the base request.
    let series: serde_json::Value = server
        .post("/api/ai/create-series")
        .add_header("Authorization", format!("Bearer {jwt}"))
        .json(&json!({
            "eventData": {
                "title": "Series",
                "timezone": "UTC",
                "slotMinutes": 30,
                "durationMinutes": 60,
                "dailyStartTime": "09:00",
                "dailyEndTime": "10:00"
            },
            "dates": [
                { "startDate": "2026-02-02" },
                { "startDate": "2026-02-03", "endDate": "2026-02-04" }
            ]
        }))
        .await
        .json();
    let series = series.as_array().unwrap();
    assert_eq!(series.len(), 2);

    let first: serde_json::Value = server
        .get(&format!(
            "/api/events/{}",
            series[0]["publicId"].as_str().unwrap()
        ))
        .await
        .json();
    assert_eq!(first["title"], "Series (#1)");
    assert_eq!(first["startDate"], "2026-02-02");
    assert_eq!(first["endDate"], "2026-02-02");
    let second: serde_json::Value = server
        .get(&format!(
            "/api/events/{}",
            series[1]["publicId"].as_str().unwrap()
        ))
        .await
        .json();
    assert_eq!(second["endDate"], "2026-02-04");

    // Missing inputs keep the Java controller's bare message body.
    let bad = server
        .post("/api/ai/create-series")
        .json(&json!({ "dates": [] }))
        .await;
    bad.assert_status_bad_request();
    assert_eq!(
        bad.json::<serde_json::Value>(),
        json!({ "message": "eventData and dates are required" })
    );
}
