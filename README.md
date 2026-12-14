# Goblin Scheduler

Group availability app for dinners, clubs, workshops and small teams. Create one shareable event, guests mark when they can make it without an account, and the host locks the winning time and exports it to a calendar.

One Rust binary and one SQLite file. No Docker, no JVM, no database server.

## Stack

| Layer | Technology |
| --- | --- |
| Backend | Rust, axum, sqlx |
| Database | SQLite (embedded, file-based) |
| Frontend | React 18, Vite, TailwindCSS |
| Auth | Argon2 password hashing, JWT bearer tokens |

## Run the whole app as one binary

```powershell
cd frontend
npm install
npm run build
cd ../backend-rs
cargo run --release
```

Open http://localhost:8080. The Rust server serves both the API and the built frontend.

## Develop with hot reload

Terminal 1, the API:

```powershell
cd backend-rs
cargo run
```

Terminal 2, the frontend:

```powershell
cd frontend
npm install
npm run dev
```

Open http://localhost:5173. Vite proxies `/api` to `http://localhost:8080`.

## Configuration

All backend settings have working defaults. To override them, copy `backend-rs/.env.example` to `backend-rs/.env`.

- `PORT` (default `8080`)
- `DATABASE_URL` (default `sqlite://goblin_scheduler.db`)
- `STATIC_DIR` (default `../frontend/dist`)
- `APP_URL` (default `http://localhost:8080`), used for links in the UI and emails
- `JWT_SECRET`, `GEMINI_API_KEY`, `MAIL_*`, `GOOGLE_CLIENT_ID`, `GOOGLE_CLIENT_SECRET`

Optional integrations degrade gracefully. With no `GEMINI_API_KEY` the AI features report unavailable and the deterministic suggestions still work. With `MAIL_ENABLED=false` nothing is sent. Google Calendar needs OAuth credentials.

The frontend reads `VITE_API_BASE_URL` (default `/api`).

## Data

The database is `backend-rs/goblin_scheduler.db`, created on first run with the schema applied automatically. Delete the file to reset. Timestamps are stored as ISO-8601 UTC text, so the file is inspectable with any SQLite tool.

## Tests

```powershell
cd backend-rs
cargo test          # unit tests + end-to-end API tests on in-memory SQLite

cd ../frontend
npm run typecheck
npm run test:run
npm run build
```

## Repo layout

```text
avail-sched/
|-- backend-rs/   Rust API, SQLite schema, background jobs, SPA serving
|-- frontend/     React SPA
|-- arena/        design brief from the visual bakeoff
`-- README.md
```

## API summary

| Method | Path | Description |
| --- | --- | --- |
| `POST` | `/api/auth/register` | Create an account |
| `POST` | `/api/auth/login` | Log in, returns a JWT |
| `POST` | `/api/events` | Create event (JWT) |
| `GET` | `/api/events/{publicId}` | Public event details and candidate slots |
| `POST` | `/api/events/{publicId}/participants` | Join as a participant |
| `GET` | `/api/events/{publicId}/participants/{token}/availability` | Load saved availability |
| `PUT` | `/api/events/{publicId}/participants/{token}/availability` | Save availability |
| `GET` | `/api/events/{publicId}/results` | Ranked public results |
| `POST` | `/api/events/{publicId}/finalize` | Finalize a slot (`X-Host-Token`) |
| `GET` | `/api/events/{publicId}/final` | Finalized slot |
| `GET` | `/api/events/{publicId}/final.ics` | Calendar export |
| `GET` | `/api/host/{hostToken}/results` | Host results with names |
| `PATCH` | `/api/host/{hostToken}` | Update event |
| `DELETE` | `/api/host/{hostToken}` | Soft-delete event |
| `GET` | `/api/host/{hostToken}/suggestions` | Heuristic best-slot suggestions |
| `GET` | `/api/host/{hostToken}/chat` | AI chat history |
| `POST` | `/api/host/{hostToken}/chat` | Ask the AI assistant |
| `GET` | `/api/host/{hostToken}/agent-actions` | Autonomous agent log |
| `POST` | `/api/ai/parse-event` | Natural-language event parsing |
| `POST` | `/api/ai/parse-recurrence` | Natural-language recurrence parsing |
| `POST` | `/api/ai/create-series` | Create a series of events |
| `GET` | `/api/ai/status` | Whether AI is configured |
| `POST` | `/api/insights` | Host insights across events |
