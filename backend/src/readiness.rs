use std::{env, error::Error, io, time::Duration};

use axum::{
    Json, Router,
    extract::{Path, Request, State, rejection::JsonRejection},
    http::{
        HeaderValue, StatusCode,
        header::{CACHE_CONTROL, HOST},
        uri::Authority,
    },
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, put},
};

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use sqlx::{
    PgPool,
    migrate::Migrator,
    postgres::{PgConnectOptions, PgPoolOptions},
};

static MIGRATOR: Migrator = sqlx::migrate!();

const USAGE: &str =
    "usage: --demo-db seed | list | record LEARNER_ID {ready|needs-practice} YYYY-MM-DD";

#[derive(Serialize, sqlx::FromRow)]
struct ReadinessRecord {
    learner_id: String,
    display_name: String,
    hired_on: NaiveDate,
    outcome: String,
    reviewed_on: Option<NaiveDate>,
    passed_on: Option<NaiveDate>,
    days_to_readiness: Option<i32>,
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
enum Outcome {
    Ready,
    NeedsPractice,
}

impl Outcome {
    fn parse(value: &str) -> Result<Self, &'static str> {
        match value {
            "ready" => Ok(Self::Ready),
            "needs-practice" => Ok(Self::NeedsPractice),
            _ => Err(USAGE),
        }
    }

    fn as_str(&self) -> &'static str {
        match self {
            Self::Ready => "ready",
            Self::NeedsPractice => "needs-practice",
        }
    }
}

async fn seed(pool: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO learner_readiness (learner_id, display_name, hired_on, outcome, reviewed_on)
         VALUES
            ('demo-avery', 'Avery North (demo)', DATE '2026-10-05', 'ready', DATE '2026-11-02'),
            ('demo-jules', 'Jules Kim (demo)', DATE '2026-10-19', 'needs-practice', DATE '2026-11-16'),
            ('demo-riley', 'Riley Brooks (demo)', DATE '2026-11-02', NULL, NULL)
         ON CONFLICT (learner_id) DO NOTHING",
    )
    .execute(pool)
    .await?;
    Ok(())
}

const RECORD_COLUMNS: &str =
    "learner_id, display_name, hired_on, COALESCE(outcome, 'pending') AS outcome,
     reviewed_on,
     CASE WHEN outcome = 'ready' THEN reviewed_on END AS passed_on,
     CASE WHEN outcome = 'ready' THEN reviewed_on - hired_on END AS days_to_readiness";

async fn list(pool: &PgPool) -> Result<Vec<ReadinessRecord>, sqlx::Error> {
    let statement = format!("SELECT {RECORD_COLUMNS} FROM learner_readiness ORDER BY learner_id");
    sqlx::query_as(&statement).fetch_all(pool).await
}

async fn record(
    pool: &PgPool,
    learner_id: &str,
    outcome: Outcome,
    reviewed_on: NaiveDate,
) -> Result<ReadinessRecord, io::Error> {
    let statement = format!(
        "UPDATE learner_readiness SET outcome = $2, reviewed_on = $3
         WHERE learner_id = $1 RETURNING {RECORD_COLUMNS}"
    );
    sqlx::query_as(&statement)
        .bind(learner_id)
        .bind(outcome.as_str())
        .bind(reviewed_on)
        .fetch_optional(pool)
        .await
        .map_err(|error| match error.as_database_error() {
            Some(error) if error.constraint() == Some("review_on_or_after_hire") => io::Error::new(
                io::ErrorKind::InvalidInput,
                "Review date cannot precede hire date",
            ),
            _ => io::Error::other(error),
        })?
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "Demo learner was not found"))
}

async fn connect() -> Result<PgPool, Box<dyn Error>> {
    match dotenvy::dotenv() {
        Ok(_) => {}
        Err(dotenvy::Error::Io(error)) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error.into()),
    }
    let password = env::var("CLL_POSTGRES_PASSWORD").map_err(
        |_| "Set CLL_POSTGRES_PASSWORD or follow the local PostgreSQL setup in README.md",
    )?;
    let pool = PgPoolOptions::new()
        .max_connections(2)
        .acquire_timeout(Duration::from_secs(5))
        .connect_with(
            PgConnectOptions::new()
                .host("127.0.0.1")
                .port(55432)
                .username("career_learning_lab")
                .database("career_learning_lab")
                .password(&password),
        )
        .await?;
    MIGRATOR.run(&pool).await?;
    Ok(pool)
}

pub async fn demo_routes() -> Result<Router, Box<dyn Error>> {
    let pool = connect().await?;
    seed(&pool).await?;
    Ok(Router::new()
        .route("/reviewer", get(list_for_reviewer))
        .route("/reviewer/{learner_id}", put(save_review))
        .with_state(pool)
        .layer(middleware::from_fn(require_local_host)))
}

async fn require_local_host(request: Request, next: Next) -> Response {
    let host = request
        .headers()
        .get(HOST)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse::<Authority>().ok());
    if !host
        .is_some_and(|authority| matches!(authority.host(), "localhost" | "127.0.0.1" | "[::1]"))
    {
        return StatusCode::FORBIDDEN.into_response();
    }
    let mut response = next.run(request).await;
    response
        .headers_mut()
        .insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

async fn list_for_reviewer(
    State(pool): State<PgPool>,
) -> Result<Json<Vec<ReadinessRecord>>, ApiError> {
    list(&pool)
        .await
        .map(Json)
        .map_err(|_| ApiError::unavailable())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Review {
    outcome: Outcome,
    reviewed_on: NaiveDate,
}

async fn save_review(
    State(pool): State<PgPool>,
    Path(learner_id): Path<String>,
    body: Result<Json<Review>, JsonRejection>,
) -> Result<Json<ReadinessRecord>, ApiError> {
    let Json(review) = body.map_err(|error| {
        ApiError(
            error.status(),
            "Choose an outcome and enter a valid review date.",
        )
    })?;
    record(&pool, &learner_id, review.outcome, review.reviewed_on)
        .await
        .map(Json)
        .map_err(|error| match error.kind() {
            io::ErrorKind::InvalidInput => ApiError(
                StatusCode::UNPROCESSABLE_ENTITY,
                "Review date cannot precede hire date.",
            ),
            io::ErrorKind::NotFound => {
                ApiError(StatusCode::NOT_FOUND, "Demo learner was not found.")
            }
            _ => ApiError::unavailable(),
        })
}

struct ApiError(StatusCode, &'static str);

impl ApiError {
    fn unavailable() -> Self {
        Self(
            StatusCode::SERVICE_UNAVAILABLE,
            "The local database is unavailable. Try again in a moment.",
        )
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.0, Json(serde_json::json!({ "message": self.1 }))).into_response()
    }
}

pub async fn run_demo(args: &[String]) -> Result<(), Box<dyn Error>> {
    let command = match args {
        [command] if command == "seed" => DemoCommand::Seed,
        [command] if command == "list" => DemoCommand::List,
        [command, learner_id, outcome, date] if command == "record" => DemoCommand::Record {
            learner_id,
            outcome: Outcome::parse(outcome)?,
            date: NaiveDate::parse_from_str(date, "%Y-%m-%d")?,
        },
        _ => return Err(USAGE.into()),
    };
    let pool = connect().await?;

    match command {
        DemoCommand::Seed => {
            seed(&pool).await?;
            println!("Demo learners are ready.");
        }
        DemoCommand::List => {
            println!("{}", serde_json::to_string_pretty(&list(&pool).await?)?);
        }
        DemoCommand::Record {
            learner_id,
            outcome,
            date,
        } => {
            record(&pool, learner_id, outcome, date).await?;
            println!("Saved the readiness outcome for {learner_id}.");
        }
    }
    Ok(())
}

enum DemoCommand<'a> {
    Seed,
    List,
    Record {
        learner_id: &'a str,
        outcome: Outcome,
        date: NaiveDate,
    },
}
