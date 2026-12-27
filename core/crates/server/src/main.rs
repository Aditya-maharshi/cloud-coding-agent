use std::time::Duration;

use anyhow::{bail, Context, Result};
use clap::{Parser, Subcommand};
use sqlx::postgres::PgPoolOptions;
use tracing_subscriber::EnvFilter;

#[derive(Debug, Parser)]
#[command(name = "server", about = "Durable cloud coding agent control plane")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Apply SQLx database migrations against DATABASE_URL
    Migrate,
    /// Run the HTTP + SSE API server
    Api,
    /// Run the durable execution worker
    Worker,
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let cli = Cli::parse();

    match cli.command {
        Command::Migrate => run_migrate().await,
        Command::Api => {
            tracing::info!("api subcommand invoked");
            bail!("api server is not implemented yet (scheduled for M4)")
        }
        Command::Worker => {
            engine::failpoint!("after_claim");
            tracing::info!("worker subcommand invoked");
            bail!("worker loop is not implemented yet (scheduled for M1)")
        }
    }
}

async fn run_migrate() -> Result<()> {
    let database_url =
        std::env::var("DATABASE_URL").context("DATABASE_URL environment variable must be set")?;

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(Duration::from_secs(10))
        .connect(&database_url)
        .await
        .context("failed to connect to PostgreSQL")?;

    store::run_migrations(&pool)
        .await
        .context("failed to apply database migrations")?;

    Ok(())
}
