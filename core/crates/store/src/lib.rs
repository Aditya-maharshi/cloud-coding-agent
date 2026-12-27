use sqlx::PgPool;
use thiserror::Error;

pub use domain::{Store, StoreError};

#[derive(Debug, Error)]
pub enum MigrationError {
    #[error("database migration failed: {0}")]
    Migrate(#[from] sqlx::migrate::MigrateError),
}

/// Runs all SQLx migrations from the workspace `migrations/` directory.
pub async fn run_migrations(pool: &PgPool) -> Result<(), MigrationError> {
    tracing::info!("running database migrations");
    sqlx::migrate!("../../../migrations").run(pool).await?;
    tracing::info!("database migrations applied");
    Ok(())
}

/// PostgreSQL-backed implementation of [`domain::Store`].
#[derive(Clone)]
pub struct PgStore {
    pool: PgPool,
}

impl PgStore {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub fn pool(&self) -> &PgPool {
        &self.pool
    }
}
