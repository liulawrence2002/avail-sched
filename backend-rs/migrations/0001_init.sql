-- Consolidated SQLite schema, ported from the 13 Flyway Postgres migrations.
-- Timestamps are ISO-8601 UTC text, dates are YYYY-MM-DD, times are HH:MM.
-- Duplicate indexes from the Postgres schema are dropped on purpose.

CREATE TABLE users (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    email TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    display_name TEXT,
    settings TEXT DEFAULT '{}',
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
);

CREATE TABLE events (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    public_id TEXT NOT NULL UNIQUE,
    host_token TEXT NOT NULL UNIQUE,
    title TEXT NOT NULL,
    description TEXT,
    timezone TEXT NOT NULL,
    slot_minutes INTEGER NOT NULL,
    duration_minutes INTEGER NOT NULL,
    start_date TEXT NOT NULL,
    end_date TEXT NOT NULL,
    daily_start_time TEXT NOT NULL,
    daily_end_time TEXT NOT NULL,
    results_visibility TEXT NOT NULL DEFAULT 'aggregate_public',
    view_count INTEGER NOT NULL DEFAULT 0,
    respondent_count INTEGER NOT NULL DEFAULT 0,
    final_slot_start TEXT,
    finalized_at TEXT,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    location TEXT,
    meeting_url TEXT,
    deleted_at TEXT,
    user_id INTEGER REFERENCES users(id),
    deadline TEXT,
    auto_finalize INTEGER NOT NULL DEFAULT 0,
    reminder_sent_at TEXT,
    agent_enabled INTEGER NOT NULL DEFAULT 0,
    series_id TEXT,
    series_index INTEGER
);

CREATE INDEX idx_events_user_id ON events(user_id);
CREATE INDEX idx_events_deleted_at_cleanup ON events(deleted_at) WHERE deleted_at IS NOT NULL;
CREATE INDEX idx_events_created_at_cleanup ON events(created_at, deleted_at, respondent_count, finalized_at);
CREATE INDEX idx_events_deadline ON events(deadline) WHERE deadline IS NOT NULL AND finalized_at IS NULL AND deleted_at IS NULL;
CREATE INDEX idx_events_reminder ON events(reminder_sent_at) WHERE reminder_sent_at IS NOT NULL;
CREATE INDEX idx_events_series ON events(series_id) WHERE series_id IS NOT NULL;

CREATE TABLE participants (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    event_id INTEGER NOT NULL REFERENCES events(id) ON DELETE CASCADE,
    token TEXT NOT NULL UNIQUE,
    display_name TEXT NOT NULL,
    email TEXT,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    UNIQUE(event_id, email)
);

CREATE INDEX idx_participants_event_id ON participants(event_id);

CREATE TABLE availability_items (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    participant_id INTEGER NOT NULL REFERENCES participants(id) ON DELETE CASCADE,
    slot_start TEXT NOT NULL,
    weight_hundredths INTEGER NOT NULL,
    UNIQUE(participant_id, slot_start)
);

CREATE TABLE event_notes (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    event_id INTEGER NOT NULL REFERENCES events(id) ON DELETE CASCADE,
    content TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
);

CREATE INDEX idx_event_notes_event_id ON event_notes(event_id);

CREATE TABLE event_comments (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    event_id INTEGER NOT NULL REFERENCES events(id) ON DELETE CASCADE,
    participant_id INTEGER REFERENCES participants(id) ON DELETE SET NULL,
    author_name TEXT NOT NULL,
    content TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
);

CREATE INDEX idx_event_comments_event_id ON event_comments(event_id);
CREATE INDEX idx_event_comments_created_at ON event_comments(created_at);

CREATE TABLE event_templates (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    description TEXT,
    timezone TEXT,
    slot_minutes INTEGER,
    duration_minutes INTEGER,
    daily_start_time TEXT,
    daily_end_time TEXT,
    results_visibility TEXT,
    location TEXT,
    meeting_url TEXT,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
);

CREATE INDEX idx_event_templates_name ON event_templates(name);

CREATE TABLE user_tokens (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    provider TEXT NOT NULL DEFAULT 'google',
    provider_user_id TEXT NOT NULL,
    access_token TEXT NOT NULL,
    refresh_token TEXT,
    expires_at TEXT,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    UNIQUE(provider, provider_user_id)
);

CREATE TABLE ai_chat_messages (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    event_id INTEGER NOT NULL REFERENCES events(id) ON DELETE CASCADE,
    role TEXT NOT NULL,
    content TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
);

CREATE INDEX idx_ai_chat_event_id ON ai_chat_messages(event_id);
CREATE INDEX idx_ai_chat_created ON ai_chat_messages(event_id, created_at);

CREATE TABLE agent_actions (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    event_id INTEGER NOT NULL REFERENCES events(id) ON DELETE CASCADE,
    action_type TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'pending',
    payload TEXT,
    result TEXT,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    executed_at TEXT
);

CREATE INDEX idx_agent_actions_event ON agent_actions(event_id);
CREATE INDEX idx_agent_actions_created ON agent_actions(event_id, created_at DESC);
