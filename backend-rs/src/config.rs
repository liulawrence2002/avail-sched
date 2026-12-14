#[derive(Clone, Debug)]
pub struct Config {
    pub port: u16,
    pub database_url: String,
    pub app_url: String,
    pub jwt_secret: String,
    pub gemini_api_key: String,
    pub gemini_model: String,
    pub gemini_base_url: String,
    pub gemini_max_tokens: u32,
    pub mail_from: String,
    pub mail_enabled: bool,
    pub mail_host: String,
    pub mail_port: u16,
    pub mail_username: String,
    pub mail_password: String,
}

fn env_or(key: &str, default: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| default.to_string())
}

impl Config {
    /// Deterministic config for tests. Mail is off and no AI key is set.
    pub fn for_tests() -> Self {
        Self {
            port: 0,
            database_url: "sqlite::memory:".into(),
            app_url: "http://localhost:3001".into(),
            jwt_secret: "test-secret".into(),
            gemini_api_key: String::new(),
            gemini_model: "gemini-2.0-flash".into(),
            gemini_base_url: "https://generativelanguage.googleapis.com".into(),
            gemini_max_tokens: 1024,
            mail_from: "noreply@test.local".into(),
            mail_enabled: false,
            mail_host: "localhost".into(),
            mail_port: 1025,
            mail_username: String::new(),
            mail_password: String::new(),
        }
    }

    pub fn from_env() -> anyhow::Result<Self> {        Ok(Self {
            port: env_or("PORT", "8080").parse()?,
            database_url: env_or("DATABASE_URL", "sqlite://goblin_scheduler.db"),
            app_url: env_or("APP_URL", "http://localhost:3001"),
            jwt_secret: env_or("JWT_SECRET", "dev-secret-change-in-production-min-256-bits"),
            gemini_api_key: env_or("GEMINI_API_KEY", ""),
            gemini_model: env_or("GEMINI_MODEL", "gemini-2.0-flash"),
            gemini_base_url: env_or("GEMINI_BASE_URL", "https://generativelanguage.googleapis.com"),
            gemini_max_tokens: env_or("GEMINI_MAX_TOKENS", "1024").parse()?,
            mail_from: env_or("MAIL_FROM", "noreply@goblin-scheduler.local"),
            mail_enabled: env_or("MAIL_ENABLED", "false") == "true",
            mail_host: env_or("MAIL_HOST", "localhost"),
            mail_port: env_or("MAIL_PORT", "1025").parse()?,
            mail_username: env_or("MAIL_USERNAME", ""),
            mail_password: env_or("MAIL_PASSWORD", ""),
        })
    }
}
