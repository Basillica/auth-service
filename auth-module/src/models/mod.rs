use serde::{Deserialize, Serialize};
use validator::Validate;

pub mod rbac;
// The core data structures remain the same
#[derive(Debug, Serialize, Deserialize, Validate, Clone)]
pub struct User {
    pub id: String,
    pub username: String,
    pub password_hash: String,
    pub is_active: bool,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Claims {
    pub custom_claim: User,
    pub iss: String,
    pub sub: String,
    pub aud: String,
    pub exp: u64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Role {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Permission {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct UserRole {
    pub user_id: String,
    pub role_id: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct RolePermission {
    pub role_id: String,
    pub permission_id: String,
    pub granted: bool, // True for granted, false for explicit denial
}
