mod auth;
mod handlers;
mod qr;
mod quota;
mod rls;

use axum::{routing::{get, post}, Router};
use tower_http::cors::CorsLayer;

#[derive(Clone)]
pub struct AppState {
    pub admin_pool: sqlx::PgPool,
    pub app_pool: sqlx::PgPool,
    pub jwt_secret: std::sync::Arc<String>,
    pub qr_master_key: std::sync::Arc<Vec<u8>>,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt().json().init();

    let admin_url = std::env::var("DATABASE_ADMIN_URL").expect("DATABASE_ADMIN_URL");
    let app_url = std::env::var("DATABASE_APP_URL").expect("DATABASE_APP_URL");

    let admin_pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(5).connect(&admin_url).await.expect("admin pool");
    let app_pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(20).connect(&app_url).await.expect("app pool");

    sqlx::migrate!("./migrations").run(&admin_pool).await.expect("migrations");

    let state = AppState {
        admin_pool, app_pool,
        jwt_secret: std::sync::Arc::new(
            std::env::var("JWT_SECRET").unwrap_or_else(|_| "dev".into())),
        qr_master_key: std::sync::Arc::new(
            std::env::var("QR_MASTER_KEY").unwrap_or_else(|_| "dev-qr".into()).into_bytes()),
    };

    let app: Router = Router::new()
        .route("/api/auth/login", post(handlers::auth::login))
        .route("/api/admin/distribution-rules",
               get(handlers::admin::get_rules).post(handlers::admin::set_rules))
        .route("/api/admin/distribution/run", post(handlers::admin::run_distribution))
        .route("/api/admin/containers", get(handlers::admin::containers))
        .route("/api/curator/streams", get(handlers::curator::streams))
        .route("/api/curator/runs", get(handlers::curator::runs))
        .layer(axum::middleware::from_fn_with_state(state.clone(), auth::tag_guard))
        .layer(CorsLayer::permissive())
        .layer(tower_http::trace::TraceLayer::new_for_http())
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    tracing::info!("listening on 0.0.0.0:3000");
    axum::serve(listener, app).await.unwrap();
}
