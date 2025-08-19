// src/handler.rs
use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::Json,
    Extension,
};
use serde_json::{json, Value};
use sqlx::MySqlPool;
use crate::{
    model::*,
    schema::*,
};

// ============================================================================
// HEALTH CHECK API
// ============================================================================

pub async fn health_check_handler() -> Result<Json<Value>, StatusCode> {
    Ok(Json(json!({
        "status": "healthy",
        "service": "Adhikar News API",
        "timestamp": chrono::Utc::now()
    })))
}

// ============================================================================
// AUTHENTICATION APIs
// ============================================================================

// POST /api/auth/signup
pub async fn signup_handler(
    State(db): State<MySqlPool>,
    Json(body): Json<SignupSchema>,
) -> Result<Json<Value>, StatusCode> {
    // 1. Validate input
    // 2. Check if email already exists
    // 3. Hash password
    // 4. Create user in database
    // 5. Generate JWT tokens
    // 6. Return response
    
    // Implementation here...
}

// POST /api/auth/login
pub async fn login_handler(
    State(db): State<MySqlPool>,
    Json(body): Json<LoginSchema>,
) -> Result<Json<Value>, StatusCode> {
    // Implementation here...
}

// POST /api/auth/refresh
pub async fn refresh_token_handler(
    State(db): State<MySqlPool>,
    Json(body): Json<RefreshTokenSchema>,
) -> Result<Json<Value>, StatusCode> {
    // Implementation here...
}

// POST /api/auth/change-password
pub async fn change_password_handler(
    State(db): State<MySqlPool>,
    Extension(user_id): Extension<String>,
    Json(body): Json<ChangePasswordSchema>,
) -> Result<Json<Value>, StatusCode> {
    // Implementation here...
}

// POST /api/auth/forgot-password
pub async fn forgot_password_handler(
    State(db): State<MySqlPool>,
    Json(body): Json<ForgotPasswordSchema>,
) -> Result<Json<Value>, StatusCode> {
    // Implementation here...
}

// POST /api/auth/reset-password
pub async fn reset_password_handler(
    State(db): State<MySqlPool>,
    Json(body): Json<ResetPasswordSchema>,
) -> Result<Json<Value>, StatusCode> {
    // Implementation here...
}

// ============================================================================
// ARTICLE APIs
// ============================================================================

// GET /api/articles (Public - List articles with pagination)
pub async fn get_articles_handler(
    State(db): State<MySqlPool>,
    Query(opts): Query<FilterOptions>,
) -> Result<Json<Value>, StatusCode> {
    // Implementation here...
}

// GET /api/articles/{id} (Public - Get single article)
pub async fn get_article_by_id_handler(
    State(db): State<MySqlPool>,
    Path(id): Path<String>,
) -> Result<Json<Value>, StatusCode> {
    // Implementation here...
}

// POST /api/articles (Admin only - Create article)
pub async fn create_article_handler(
    State(db): State<MySqlPool>,
    Extension(user_id): Extension<String>,
    Extension(user_role): Extension<String>,
    Json(body): Json<CreateArticleSchema>,
) -> Result<Json<Value>, StatusCode> {
    // Implementation here...
}

// PATCH /api/articles/{id} (Admin only - Update article)
pub async fn update_article_handler(
    State(db): State<MySqlPool>,
    Path(id): Path<String>,
    Extension(user_id): Extension<String>,
    Extension(user_role): Extension<String>,
    Json(body): Json<UpdateArticleSchema>,
) -> Result<Json<Value>, StatusCode> {
    // Implementation here...
}

// DELETE /api/articles/{id} (Admin only - Delete article)
pub async fn delete_article_handler(
    State(db): State<MySqlPool>,
    Path(id): Path<String>,
    Extension(user_id): Extension<String>,
    Extension(user_role): Extension<String>,
) -> Result<Json<Value>, StatusCode> {
    // Implementation here...
}

// ============================================================================
// USER PROFILE APIs
// ============================================================================

// GET /api/profile (Get own profile)
pub async fn get_profile_handler(
    State(db): State<MySqlPool>,
    Extension(user_id): Extension<String>,
) -> Result<Json<Value>, StatusCode> {
    // Implementation here...
}

// PATCH /api/profile (Update own profile)
pub async fn update_profile_handler(
    State(db): State<MySqlPool>,
    Extension(user_id): Extension<String>,
    Json(body): Json<UpdateProfileSchema>,
) -> Result<Json<Value>, StatusCode> {
    // Implementation here...
}

// ============================================================================
// NOTIFICATION APIs
// ============================================================================

// GET /api/notifications (Get user notifications)
pub async fn get_notifications_handler(
    State(db): State<MySqlPool>,
    Extension(user_id): Extension<String>,
    Query(opts): Query<PaginationOptions>,
) -> Result<Json<Value>, StatusCode> {
    // Implementation here...
}

// PATCH /api/notifications/{id}/read (Mark notification as read)
pub async fn mark_notification_read_handler(
    State(db): State<MySqlPool>,
    Path(id): Path<String>,
    Extension(user_id): Extension<String>,
) -> Result<Json<Value>, StatusCode> {
    // Implementation here...
}

// ============================================================================
// UTILITY FUNCTIONS (Helper functions used by handlers above)
// ============================================================================

fn user_model_to_response(user: UserModel) -> UserResponse {
    UserResponse {
        id: user.id,
        first_name: user.first_name,
        last_name: user.last_name,
        email: user.email,
        phone_number: user.phone_number,
        role: user.role,
        is_verified: user.is_verified != 0,
        created_at: user.created_at,
    }
}

fn article_model_to_response(article: ArticleModel, author: UserModel) -> ArticleResponse {
    ArticleResponse {
        id: article.id,
        title: article.title,
        content: article.content,
        summary: article.summary,
        author: user_model_to_response(author),
        category: article.category,
        tags: article.tags.and_then(|t| serde_json::from_str(&t).ok()),
        image_url: article.image_url,
        is_published: article.is_published != 0,
        views_count: article.views_count,
        created_at: article.created_at,
        updated_at: article.updated_at,
        published_at: article.published_at,
    }
}