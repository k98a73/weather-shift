use std::error::Error;
use std::io::IsTerminal;

use tokio::net::TcpListener;
use tokio::signal::unix::{SignalKind, signal};
use weather_shift::{app, config::Config};

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    tracing_subscriber::fmt()
        .with_ansi(std::io::stdout().is_terminal())
        .init();

    let config = Config::from_env()?;
    let router = app::build(&config.database_url, &config.jwt_secret, config.demo_mode).await?;
    let listener = TcpListener::bind(config.bind_address).await?;
    tracing::info!(address = %listener.local_addr()?, "listening");

    // ECS と docker compose は SIGTERM で停止を伝える。
    let mut terminate = signal(SignalKind::terminate())?;
    axum::serve(listener, router)
        .with_graceful_shutdown(async move {
            terminate.recv().await;
        })
        .await?;
    Ok(())
}
