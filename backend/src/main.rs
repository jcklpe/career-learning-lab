use std::{env, error::Error, io, net::SocketAddr, path::PathBuf};

use axum::{Json, Router, extract::DefaultBodyLimit, routing::post};
use serde::{Deserialize, Serialize};
use tailless_store::{Graph, validate};
use tokio::net::TcpListener;
use tower_http::services::ServeDir;

mod readiness;

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
enum Choice {
    SendDirectory,
    MatchNeed,
    ReferImmediately,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Submission {
    choice: Choice,
}

#[derive(Serialize)]
struct Feedback {
    correct: bool,
    explanation: &'static str,
}

async fn grade(Json(Submission { choice }): Json<Submission>) -> Json<Feedback> {
    let (correct, explanation) = match choice {
        Choice::SendDirectory => (
            false,
            "A directory can help, but it leaves Jordan to figure out which service meets their deadline. Ask what they need help with, then check which option is available in time.",
        ),
        Choice::MatchNeed => (
            true,
            "Jordan needs feedback before a deadline. Clarifying what they need, checking availability, and sharing one concrete next step makes the referral useful.",
        ),
        Choice::ReferImmediately => (
            false,
            "Booking immediately assumes an appointment can happen before the deadline. Check timing and fit first, then suggest the option Jordan can actually use.",
        ),
    };

    Json(Feedback {
        correct,
        explanation,
    })
}

fn validate_reading() -> Result<(), Box<dyn Error>> {
    let source = include_str!("../../content/enterprise-resources.json");
    let graph: Graph = serde_json::from_str(source)?;
    let problems = validate(&graph);
    if !problems.is_empty() {
        return Err(io::Error::new(io::ErrorKind::InvalidData, problems.join("\n")).into());
    }
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    validate_reading()?;
    let demo_reviewer = match env::args().nth(1).as_deref() {
        Some("--validate-content") => {
            println!("Validated the Enterprise Resources Tailless reading.");
            return Ok(());
        }
        Some("--demo-db") => {
            return readiness::run_demo(&env::args().skip(2).collect::<Vec<_>>()).await;
        }
        Some("--demo-reviewer") => true,
        Some(_) => {
            return Err(
                "usage: career-learning-lab [--validate-content | --demo-db ... | --demo-reviewer]"
                    .into(),
            );
        }
        None => false,
    };

    let address = env::var("CLL_BIND").unwrap_or_else(|_| "127.0.0.1:8080".into());
    if demo_reviewer
        && !address
            .parse::<SocketAddr>()
            .is_ok_and(|address| address.ip().is_loopback())
    {
        return Err(
            "The demo reviewer requires an explicit loopback address, such as 127.0.0.1:8080"
                .into(),
        );
    }

    let mut api = Router::new().route("/lessons/enterprise-resources/check", post(grade));
    if demo_reviewer {
        api = api.merge(readiness::demo_routes().await?);
    }
    let api = api.layer(DefaultBodyLimit::max(1024));

    let dist = PathBuf::from(env::var_os("CLL_DIST_DIR").unwrap_or_else(|| "dist".into()));
    let app = Router::new()
        .nest("/api", api)
        .fallback_service(ServeDir::new(dist));
    let listener = TcpListener::bind(address).await?;
    println!(
        "Career Learning Lab is listening at http://{}",
        listener.local_addr()?
    );
    axum::serve(listener, app).await?;
    Ok(())
}
