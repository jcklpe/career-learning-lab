use std::{env, error::Error, io};

use chrono::NaiveDate;
use serde::Serialize;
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

async fn list(pool: &PgPool) -> Result<Vec<ReadinessRecord>, sqlx::Error> {
    sqlx::query_as(
        "SELECT learner_id, display_name, hired_on, COALESCE(outcome, 'pending') AS outcome,
                reviewed_on,
                CASE WHEN outcome = 'ready' THEN reviewed_on END AS passed_on,
                CASE WHEN outcome = 'ready' THEN reviewed_on - hired_on END AS days_to_readiness
         FROM learner_readiness
         ORDER BY learner_id",
    )
    .fetch_all(pool)
    .await
}

async fn record(
    pool: &PgPool,
    learner_id: &str,
    outcome: Outcome,
    reviewed_on: NaiveDate,
) -> Result<(), Box<dyn Error>> {
    let updated = sqlx::query(
        "UPDATE learner_readiness
         SET outcome = $2, reviewed_on = $3
         WHERE learner_id = $1",
    )
    .bind(learner_id)
    .bind(outcome.as_str())
    .bind(reviewed_on)
    .execute(pool)
    .await
    .map_err(|error| match error.as_database_error() {
        Some(error) if error.constraint() == Some("review_on_or_after_hire") => io::Error::new(
            io::ErrorKind::InvalidInput,
            "Review date cannot precede hire date",
        )
        .into(),
        _ => Box::new(error) as Box<dyn Error>,
    })?;

    if updated.rows_affected() == 0 {
        return Err(io::Error::new(io::ErrorKind::NotFound, "Demo learner was not found").into());
    }
    Ok(())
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
