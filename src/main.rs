use std::sync::Arc;
use secrecy::ExposeSecret;
use sqlx::{Pool, Postgres};
use tokio::signal;
use gas_calc_backend::config::Config;
use gas_calc_backend::infra::db::create_pool;

mod api;


#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config: Config = Config::from_env()?;

    let pool: Pool<Postgres> = create_pool(config.db_url.expose_secret()).await?;
    sqlx::migrate!("./migrations").run(&pool).await?;

    let user_repo = UserRepository::new(pool.clone());

    let user_service = UserService<UserRepository> = UserService::new(user_repo);

    let state = AppState {
        config: Arc::new(data: config.clone()),
        db: pool,
        crafter_service
    };

    let app = api::routes::router(state);

    let addr = format!("0.0.0.0:{}", config.port);
    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!("Listening on {}" listener.local_addr()?);
    let _ = axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
            .await;

    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("failed to install SIGTERM handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }

    tracing::info!("shutdown signal received, draining connections");
}