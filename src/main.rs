// use actix_web::{App, HttpResponse, HttpServer, Responder, http::StatusCode, web};
// use anyhow::Result;
// use auth_module::auth::{AuthService, AuthStore, Permission, Role};
// use auth_module::store::InMemoryAuthStore;
// use serde::{Deserialize, Serialize};
// use std::sync::Arc;
// use uuid::Uuid;

// #[derive(Serialize)]
// struct AuthResponse {
//     message: String,
//     data: Option<serde_json::Value>,
// }

// #[derive(Deserialize)]
// struct CreateUserRequest {
//     username: String,
//     password: String,
// }

// #[derive(Deserialize)]
// struct AuthenticateUserRequest {
//     username: String,
//     password: String,
// }

// #[derive(Deserialize)]
// struct CheckPermissionRequest {
//     user_id: String,
//     permission_name: String,
// }

// #[derive(Deserialize)]
// struct CreateRoleRequest {
//     name: String,
// }

// #[derive(Deserialize)]
// struct CreatePermissionRequest {
//     name: String,
//     description: Option<String>,
// }

// #[derive(Deserialize)]
// struct AssignRoleRequest {
//     user_id: String,
// }

// #[derive(Deserialize)]
// struct AssignPermissionRequest {
//     permission_name: String,
//     granted: bool,
// }

// /// Helper function to create a successful JSON response.
// fn success_response<T: Serialize>(data: T) -> HttpResponse {
//     HttpResponse::Ok().json(data)
// }

// /// Helper function to create an error JSON response with a specific status code.
// fn error_response(message: &str, status: StatusCode) -> HttpResponse {
//     HttpResponse::build(status).json(AuthResponse {
//         message: message.to_string(),
//         data: None,
//     })
// }

// // Endpoint Handlers
// async fn create_user_handler(
//     req: web::Json<CreateUserRequest>,
//     service: web::Data<AuthService<InMemoryAuthStore>>,
// ) -> impl Responder {
//     match service.create_user(&req.username, &req.password).await {
//         Ok(user) => success_response(user),
//         Err(e) => error_response(&e.to_string(), StatusCode::BAD_REQUEST),
//     }
// }

// async fn authenticate_user_handler(
//     req: web::Json<AuthenticateUserRequest>,
//     service: web::Data<AuthService<InMemoryAuthStore>>,
// ) -> impl Responder {
//     match service
//         .authenticate_user(&req.username, &req.password)
//         .await
//     {
//         Ok(user) => success_response(user),
//         Err(e) => error_response(&e.to_string(), StatusCode::UNAUTHORIZED),
//     }
// }

// async fn check_permission_handler(
//     req: web::Json<CheckPermissionRequest>,
//     service: web::Data<AuthService<InMemoryAuthStore>>,
// ) -> impl Responder {
//     match service
//         .check_permission(req.user_id.clone(), &req.permission_name)
//         .await
//     {
//         Ok(has_permission) => {
//             success_response(serde_json::json!({ "has_permission": has_permission }))
//         }
//         Err(e) => error_response(&e.to_string(), StatusCode::INTERNAL_SERVER_ERROR),
//     }
// }

// async fn create_role_handler(
//     req: web::Json<CreateRoleRequest>,
//     service: web::Data<AuthService<InMemoryAuthStore>>,
// ) -> impl Responder {
//     let new_role = Role {
//         id: Uuid::new_v4().to_string(),
//         name: req.name.clone(),
//     };
//     match service.get_store().create_role(new_role).await {
//         Ok(role) => success_response(role),
//         Err(e) => error_response(&e.to_string(), StatusCode::BAD_REQUEST),
//     }
// }

// async fn assign_role_handler(
//     path: web::Path<String>,
//     req: web::Json<AssignRoleRequest>,
//     service: web::Data<AuthService<InMemoryAuthStore>>,
// ) -> impl Responder {
//     let user_id = path.into_inner();
//     match service
//         .assign_role_to_user(user_id.to_string(), req.user_id.clone())
//         .await
//     {
//         Ok(_) => success_response(AuthResponse {
//             message: "Role assigned".to_string(),
//             data: None,
//         }),
//         Err(e) => error_response(&e.to_string(), StatusCode::BAD_REQUEST),
//     }
// }

// async fn create_permission_handler(
//     req: web::Json<CreatePermissionRequest>,
//     service: web::Data<AuthService<InMemoryAuthStore>>,
// ) -> impl Responder {
//     let new_perm = Permission {
//         id: Uuid::new_v4().to_string(),
//         name: req.name.clone(),
//         description: req.description.clone(),
//     };
//     match service.get_store().create_permission(new_perm).await {
//         Ok(permission) => success_response(permission),
//         Err(e) => error_response(&e.to_string(), StatusCode::BAD_REQUEST),
//     }
// }

// async fn assign_permission_handler(
//     path: web::Path<String>,
//     req: web::Json<AssignPermissionRequest>,
//     service: web::Data<AuthService<InMemoryAuthStore>>,
// ) -> impl Responder {
//     let role_id = path.into_inner();
//     let store = service.get_store();
//     match store.find_permission_by_name(&req.permission_name).await {
//         Ok(Some(perm)) => {
//             match store
//                 .assign_permission_to_role(role_id.to_string(), perm.id, req.granted)
//                 .await
//             {
//                 Ok(_) => success_response(AuthResponse {
//                     message: "Permission assigned".to_string(),
//                     data: None,
//                 }),
//                 Err(e) => error_response(&e.to_string(), StatusCode::BAD_REQUEST),
//             }
//         }
//         Ok(None) => error_response("Permission not found", StatusCode::NOT_FOUND),
//         Err(e) => error_response(&e.to_string(), StatusCode::INTERNAL_SERVER_ERROR),
//     }
// }

// #[actix_web::main]
// async fn main() -> Result<(), std::io::Error> {
//     // Initialize the in-memory store and the auth service
//     let store = InMemoryAuthStore::default();
//     let auth_service = Arc::new(AuthService::new(store));

//     println!("Starting auth service on http://127.0.0.1:8000...");

//     HttpServer::new(move || {
//         App::new()
//             .app_data(web::Data::from(auth_service.clone())) // Pass the shared service to the handlers
//             .service(
//                 web::scope("/api/v1") // Use a scope for versioning
//                     .route("/users", web::post().to(create_user_handler))
//                     .route("/authenticate", web::post().to(authenticate_user_handler))
//                     .route(
//                         "/check-permission",
//                         web::post().to(check_permission_handler),
//                     )
//                     .route("/roles", web::post().to(create_role_handler))
//                     .route(
//                         "/users/{user_id}/roles",
//                         web::post().to(assign_role_handler),
//                     )
//                     .route("/permissions", web::post().to(create_permission_handler))
//                     .route(
//                         "/roles/{role_id}/permissions",
//                         web::post().to(assign_permission_handler),
//                     ),
//             )
//     })
//     .bind("0.0.0.0:8000")?
//     .run()
//     .await
// }
use actix_web::Error;
use actix_web::{
    App, HttpMessage, HttpRequest, HttpResponse, HttpServer, Responder, http::StatusCode,
    middleware as default_middleware, web,
};
use anyhow::Result;
use auth_module::auth::AuthStore;
use auth_module::auth::{AuthService, Permission, Role};
use auth_module::database::postgres::PostgresAuthStore;
use auth_module::middleware::{auth::TokenAuth, cors::cors_middleware, rate_limiter::RateLimiter};
use auth_module::models::Claims;
use dotenvy::dotenv;
use metrics::{counter, gauge, histogram};
use metrics_exporter_prometheus::{PrometheusBuilder, PrometheusHandle};
use serde::{Deserialize, Serialize};
use sqlx::postgres::PgPoolOptions;
use std::{env, sync::Arc, time::Duration};
use tracing::{error, info, instrument, warn};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use uuid::Uuid;

#[derive(Serialize)]
struct AuthResponse {
    message: String,
    data: Option<serde_json::Value>,
}

#[derive(Deserialize, Debug)]
struct CreateUserRequest {
    username: String,
    password: String,
}

#[derive(Deserialize, Debug)]
struct AuthenticateUserRequest {
    username: String,
    password: String,
}

#[derive(Deserialize, Debug)]
struct CheckPermissionRequest {
    user_id: String,
    permission_name: String,
}

#[derive(Deserialize, Debug)]
struct CreateRoleRequest {
    name: String,
}

#[derive(Deserialize, Debug)]
struct CreatePermissionRequest {
    name: String,
    description: Option<String>,
}

#[derive(Deserialize, Debug)]
struct AssignRoleRequest {
    user_id: String,
}

#[derive(Deserialize, Debug)]
struct AssignPermissionRequest {
    permission_name: String,
    granted: bool,
}

/// Helper function to create a successful JSON response.
fn success_response<T: Serialize>(data: T) -> HttpResponse {
    HttpResponse::Ok().json(data)
}

/// Helper function to create an error JSON response with a specific status code.
fn error_response(message: &str, status: StatusCode) -> HttpResponse {
    HttpResponse::build(status).json(AuthResponse {
        message: message.to_string(),
        data: None,
    })
}

// Endpoint Handlers
#[instrument(skip(service), fields(username = %req.username))]
async fn create_user_handler(
    req: web::Json<CreateUserRequest>,
    service: web::Data<AuthService<PostgresAuthStore>>,
) -> impl Responder {
    info!("Attempting to create a new user.");
    match service.create_user(&req.username, &req.password).await {
        Ok(user) => {
            info!("Successfully created new user.");
            counter!("auth.user_creations", "status" => "success").increment(1);
            success_response(user)
        }
        Err(e) => {
            error!(error = ?e, "Failed to create user.");
            counter!("auth.user_creations", "status" => "failure").increment(1);
            error_response(&e.to_string(), StatusCode::BAD_REQUEST)
        }
    }
}

#[instrument(skip(service), fields(username = %req.username))]
async fn authenticate_user_handler(
    req: web::Json<AuthenticateUserRequest>,
    service: web::Data<AuthService<PostgresAuthStore>>,
) -> impl Responder {
    info!("Attempting to authenticate user.");
    match service
        .authenticate_user(&req.username, &req.password)
        .await
    {
        Ok(user) => {
            info!("User authenticated successfully.");
            counter!("auth.login_attempts", "status" => "success").increment(1);
            match service.create_jwt(&user) {
                Ok(token) => success_response(serde_json::json!({ "token": token })),
                Err(e) => {
                    error!(error = ?e, "Failed to create JWT.");
                    error_response(&e.to_string(), StatusCode::INTERNAL_SERVER_ERROR)
                }
            }
        }
        Err(e) => {
            warn!(error = ?e, "Authentication failed.");
            counter!("auth.login_attempts", "status" => "failure").increment(1);
            error_response(&e.to_string(), StatusCode::UNAUTHORIZED)
        }
    }
}

#[instrument(skip(service))]
async fn check_permission_handler(
    req: web::Json<CheckPermissionRequest>,
    service: web::Data<AuthService<PostgresAuthStore>>,
) -> impl Responder {
    info!(user_id = %req.user_id, permission = %req.permission_name, "Checking user permission.");
    match service
        .check_permission(req.0.user_id, &req.0.permission_name)
        .await
    {
        Ok(has_permission) => {
            success_response(serde_json::json!({ "has_permission": has_permission }))
        }
        Err(e) => {
            error!(error = ?e, "Error during permission check.");
            error_response(&e.to_string(), StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

#[instrument(skip(service))]
async fn create_role_handler(
    req: web::Json<CreateRoleRequest>,
    service: web::Data<AuthService<PostgresAuthStore>>,
) -> impl Responder {
    info!(role_name = %req.name, "Attempting to create a new role.");
    let new_role = Role {
        id: Uuid::new_v4().to_string(),
        name: req.name.clone(),
    };
    match service.get_store().create_role(new_role).await {
        Ok(role) => success_response(role),
        Err(e) => {
            error!(error = ?e, "Failed to create role.");
            error_response(&e.to_string(), StatusCode::BAD_REQUEST)
        }
    }
}

#[instrument(skip(service))]
async fn assign_role_handler(
    path: web::Path<String>,
    req: web::Json<AssignRoleRequest>,
    service: web::Data<AuthService<PostgresAuthStore>>,
) -> impl Responder {
    let user_id = path.into_inner();
    info!(user_id = %user_id, role_id = %req.user_id, "Assigning role to user.");
    match service.assign_role_to_user(user_id, req.0.user_id).await {
        Ok(_) => success_response(AuthResponse {
            message: "Role assigned".to_string(),
            data: None,
        }),
        Err(e) => {
            error!(error = ?e, "Failed to assign role.");
            error_response(&e.to_string(), StatusCode::BAD_REQUEST)
        }
    }
}

#[instrument(skip(service))]
async fn create_permission_handler(
    req: web::Json<CreatePermissionRequest>,
    service: web::Data<AuthService<PostgresAuthStore>>,
) -> impl Responder {
    info!(permission_name = %req.name, "Attempting to create a new permission.");
    let new_perm = Permission {
        id: Uuid::new_v4().to_string(),
        name: req.name.clone(),
        description: req.description.clone(),
    };
    match service.get_store().create_permission(new_perm).await {
        Ok(permission) => success_response(permission),
        Err(e) => {
            error!(error = ?e, "Failed to create permission.");
            error_response(&e.to_string(), StatusCode::BAD_REQUEST)
        }
    }
}

#[instrument(skip(service))]
async fn assign_permission_handler(
    path: web::Path<String>,
    req: web::Json<AssignPermissionRequest>,
    service: web::Data<AuthService<PostgresAuthStore>>,
) -> impl Responder {
    let role_id = path.into_inner();
    info!(role_id = %role_id, permission_name = %req.permission_name, "Assigning permission to role.");
    let store = service.get_store();
    match store.find_permission_by_name(&req.permission_name).await {
        Ok(Some(perm)) => {
            match store
                .assign_permission_to_role(role_id, perm.id, req.granted)
                .await
            {
                Ok(_) => success_response(AuthResponse {
                    message: "Permission assigned".to_string(),
                    data: None,
                }),
                Err(e) => {
                    error!(error = ?e, "Failed to assign permission.");
                    error_response(&e.to_string(), StatusCode::BAD_REQUEST)
                }
            }
        }
        Ok(None) => {
            warn!("Permission not found.");
            error_response("Permission not found", StatusCode::NOT_FOUND)
        }
        Err(e) => {
            error!(error = ?e, "Error during permission assignment.");
            error_response(&e.to_string(), StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

#[instrument(skip(req))]
async fn get_me_handler(req: HttpRequest) -> Result<HttpResponse, Error> {
    info!("Accessing protected 'me' endpoint.");
    if let Some(claims) = req.extensions().get::<Claims>() {
        info!(user_id = %claims.sub, username = %claims.custom_claim.username, "Authorized access to 'me' endpoint.");
        Ok(success_response(serde_json::json!({
            "message": "Welcome to your protected profile!",
            "user_id": claims.sub,
            "username": claims.custom_claim.username
        })))
    } else {
        warn!("Unauthorized access attempt to 'me' endpoint.");
        Ok(error_response("Not authorized", StatusCode::UNAUTHORIZED))
    }
}

async fn metrics_handler(metrics_handle: web::Data<PrometheusHandle>) -> impl Responder {
    metrics_handle.render()
}

#[actix_web::main]
async fn main() -> Result<(), std::io::Error> {
    dotenv().ok();

    // Set up tracing with a filter from the RUST_LOG environment variable
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new("info"))
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Set up Prometheus metrics exporter
    let metrics_handle = PrometheusBuilder::new().install_recorder().unwrap();

    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set in .env file");
    let jwt_secret = env::var("JWT_SECRET").expect("JWT_SECRET must be set in .env file");

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Failed to create PostgreSQL connection pool");

    let db_store = PostgresAuthStore::new(pool);
    let auth_service = Arc::new(AuthService::new(db_store, jwt_secret));

    info!("Starting auth service on http://127.0.0.1:8000...");

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::from(auth_service.clone()))
            .app_data(web::Data::new(metrics_handle.clone()))
            .wrap(RateLimiter::new(Duration::from_secs(10), 25))
            .wrap(default_middleware::Logger::default())
            .wrap(
                default_middleware::DefaultHeaders::new()
                    .add(("X-XSS-Protection", "1; mode=block")),
            )
            .wrap(default_middleware::Compress::default())
            .wrap(default_middleware::NormalizePath::trim())
            .wrap(cors_middleware())
            .wrap(TokenAuth::default())
            .service(
                web::scope("/api/v1")
                    .route("/users", web::post().to(create_user_handler))
                    .route("/authenticate", web::post().to(authenticate_user_handler))
                    .route(
                        "/check-permission",
                        web::post().to(check_permission_handler),
                    )
                    .route("/roles", web::post().to(create_role_handler))
                    .route(
                        "/users/{user_id}/roles",
                        web::post().to(assign_role_handler),
                    )
                    .route("/permissions", web::post().to(create_permission_handler))
                    .route(
                        "/roles/{role_id}/permissions",
                        web::post().to(assign_permission_handler),
                    )
                    .route("/me", web::get().to(get_me_handler)),
            )
            .route("/metrics", web::get().to(metrics_handler))
    })
    .bind("0.0.0.0:8000")?
    .run()
    .await
}
