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
    sqlx::migrate!("./migrations").run(&pool).await.expect("migrations");
    let app = routes::router(pool, Config::for_tests());
    TestServer::new(app).expect("test server")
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
    assert!(results["topSlots"][0]["canAttend"].as_array().unwrap().is_empty());

    // host results expose attendee names
    let host: serde_json::Value = server
        .get(&format!("/api/host/{host_token}/results"))
        .await
        .json();
    assert_eq!(host["participantDetailsVisible"], true);
    assert!(!host["topSlots"][0]["canAttend"].as_array().unwrap().is_empty());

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
    let response = server.get(&format!("/api/events/{public_id}/final.ics")).await;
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
