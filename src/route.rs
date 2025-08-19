// src/route.rs
use axum::{
    routing::{delete, get, patch, post},
    Router,
};
use sqlx::MySqlPool;
use tower_http::cors::CorsLayer;

use crate::handler::*;

pub fn create_router(db: MySqlPool) -> Router {
    Router::new()
        // Health check
        .route("/api/health", get(health_check_handler))
        
        // Authentication routes
        .route("/api/auth/signup", post(signup_handler))
        .route("/api/auth/login", post(login_handler))
        .route("/api/auth/refresh", post(refresh_token_handler))
        .route("/api/auth/change-password", post(change_password_handler))
        .route("/api/auth/forgot-password", post(forgot_password_handler))
        .route("/api/auth/reset-password", post(reset_password_handler))
        
        // Article routes (Public)
        .route("/api/articles", get(get_articles_handler))
        .route("/api/articles/:id", get(get_article_by_id_handler))
        
        // Article routes (Admin only - need authentication middleware)
        .route("/api/articles", post(create_article_handler))
        .route("/api/articles/:id", patch(update_article_handler))
        .route("/api/articles/:id", delete(delete_article_handler))
        
        // User profile routes (need authentication middleware)
        .route("/api/profile", get(get_profile_handler))
        .route("/api/profile", patch(update_profile_handler))
        
        // Notification routes (need authentication middleware)
        .route("/api/notifications", get(get_notifications_handler))
        .route("/api/notifications/:id/read", patch(mark_notification_read_handler))
        
        .layer(CorsLayer::permissive())
        .with_state(db)
}