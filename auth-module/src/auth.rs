// use anyhow::{Result, anyhow};
// use argon2::{
//     Argon2, PasswordVerifier,
//     password_hash::{PasswordHasher, SaltString, rand_core::OsRng},
// };
// use async_trait::async_trait;
// use serde::{Deserialize, Serialize};
// use std::sync::Arc;
// use uuid::Uuid;

// // The core data structures remain the same
// #[derive(Debug, Serialize, Deserialize, Clone)]
// pub struct User {
//     pub id: String,
//     pub username: String,
//     pub password_hash: String,
//     pub is_active: bool,
// }

// #[derive(Debug, Serialize, Deserialize, Clone)]
// pub struct Role {
//     pub id: String,
//     pub name: String,
// }

// #[derive(Debug, Serialize, Deserialize, Clone)]
// pub struct Permission {
//     pub id: String,
//     pub name: String,
//     pub description: Option<String>,
// }

// #[derive(Debug, Serialize, Deserialize, Clone)]
// pub struct UserRole {
//     pub user_id: String,
//     pub role_id: String,
// }

// #[derive(Debug, Serialize, Deserialize, Clone)]
// pub struct RolePermission {
//     pub role_id: String,
//     pub permission_id: String,
//     pub granted: bool, // True for granted, false for explicit denial
// }

// /// The core trait for any database backend.
// /// All database-specific implementations must adhere to this contract.
// #[async_trait]
// pub trait AuthStore: Send + Sync {
//     async fn create_user(&self, user: User) -> Result<User>;
//     async fn find_user_by_username(&self, username: &str) -> Result<Option<User>>;
//     async fn find_user_by_id(&self, user_id: String) -> Result<Option<User>>;

//     async fn create_role(&self, role: Role) -> Result<Role>;
//     async fn find_role_by_name(&self, name: &str) -> Result<Option<Role>>;
//     async fn find_role_by_id(&self, role_id: String) -> Result<Option<Role>>;

//     async fn create_permission(&self, permission: Permission) -> Result<Permission>;
//     async fn find_permission_by_name(&self, name: &str) -> Result<Option<Permission>>;
//     async fn find_permission_by_id(&self, permission_id: String) -> Result<Option<Permission>>;

//     async fn assign_role_to_user(&self, user_id: String, role_id: String) -> Result<()>;
//     async fn revoke_role_from_user(&self, user_id: String, role_id: String) -> Result<()>;
//     async fn get_roles_for_user(&self, user_id: String) -> Result<Vec<Role>>;

//     async fn assign_permission_to_role(
//         &self,
//         role_id: String,
//         permission_id: String,
//         granted: bool,
//     ) -> Result<()>;
//     async fn revoke_permission_from_role(
//         &self,
//         role_id: String,
//         permission_id: String,
//     ) -> Result<()>;
//     async fn get_permissions_for_role(&self, role_id: String) -> Result<Vec<(Permission, bool)>>;

//     async fn get_all_user_permissions(&self, user_id: String) -> Result<Vec<(Permission, bool)>>;
// }

// /// The main entry point for the authentication service.
// /// This struct can be used as a standalone library.
// pub struct AuthService<T: AuthStore> {
//     store: Arc<T>,
// }

// impl<T: AuthStore> AuthService<T> {
//     pub fn new(store: T) -> Self {
//         Self {
//             store: Arc::new(store),
//         }
//     }

//     // New: A getter for the underlying store. Useful for other library consumers.
//     pub fn get_store(&self) -> Arc<T> {
//         self.store.clone()
//     }

//     /// Hashes a password using Argon2.
//     pub fn hash_password(&self, password: &str) -> Result<String> {
//         let salt = SaltString::generate(&mut OsRng);
//         let argon2 = Argon2::default();
//         let password_hash = argon2
//             .hash_password(password.as_bytes(), &salt)?
//             .to_string();
//         Ok(password_hash)
//     }

//     /// Verifies a password against a stored hash.
//     pub fn verify_password(&self, password: &str, hash: &str) -> Result<()> {
//         let password_hash = argon2::password_hash::PasswordHash::new(hash)?;
//         Argon2::default()
//             .verify_password(password.as_bytes(), &password_hash)
//             .map_err(|e| anyhow!("Password verification failed: {}", e))
//     }

//     /// Creates a new user in the store.
//     pub async fn create_user(&self, username: &str, password: &str) -> Result<User> {
//         let password_hash = self.hash_password(password)?;
//         let new_user = User {
//             id: Uuid::new_v4().to_string(),
//             username: username.to_string(),
//             password_hash,
//             is_active: true,
//         };
//         self.store.create_user(new_user).await
//     }

//     /// Authenticates a user with their username and password.
//     pub async fn authenticate_user(&self, username: &str, password: &str) -> Result<User> {
//         let user_option = self.store.find_user_by_username(username).await?;
//         match user_option {
//             Some(user) => {
//                 if !user.is_active {
//                     return Err(anyhow!("User is not active"));
//                 }
//                 self.verify_password(password, &user.password_hash)?;
//                 Ok(user)
//             }
//             None => Err(anyhow!("User not found")),
//         }
//     }

//     /// Checks if a user has a specific permission.
//     /// This function handles the complex logic of checking roles and explicit denials.
//     pub async fn check_permission(&self, user_id: String, permission_name: &str) -> Result<bool> {
//         let all_permissions = self.store.get_all_user_permissions(user_id).await?;

//         let required_permission_id =
//             if let Some(p) = self.store.find_permission_by_name(permission_name).await? {
//                 p.id
//             } else {
//                 return Ok(false);
//             };

//         // Check for explicit denial first
//         if all_permissions
//             .iter()
//             .any(|(p, granted)| p.id == required_permission_id && !granted)
//         {
//             return Ok(false);
//         }

//         // Check for granted permission
//         if all_permissions
//             .iter()
//             .any(|(p, granted)| p.id == required_permission_id && *granted)
//         {
//             return Ok(true);
//         }

//         Ok(false)
//     }

//     // Expose underlying store methods
//     pub async fn find_user_by_id(&self, user_id: String) -> Result<Option<User>> {
//         self.store.find_user_by_id(user_id).await
//     }
//     pub async fn create_role(&self, role: Role) -> Result<Role> {
//         self.store.create_role(role).await
//     }
//     pub async fn find_role_by_id(&self, role_id: String) -> Result<Option<Role>> {
//         self.store.find_role_by_id(role_id).await
//     }
//     pub async fn create_permission(&self, permission: Permission) -> Result<Permission> {
//         self.store.create_permission(permission).await
//     }
//     pub async fn find_permission_by_name(&self, name: &str) -> Result<Option<Permission>> {
//         self.store.find_permission_by_name(name).await
//     }
//     pub async fn get_all_user_permissions(
//         &self,
//         user_id: String,
//     ) -> Result<Vec<(Permission, bool)>> {
//         self.store.get_all_user_permissions(user_id).await
//     }
//     pub async fn assign_role_to_user(&self, user_id: String, role_id: String) -> Result<()> {
//         self.store.assign_role_to_user(user_id, role_id).await
//     }
//     pub async fn assign_permission_to_role(
//         &self,
//         role_id: String,
//         permission_id: String,
//         granted: bool,
//     ) -> Result<()> {
//         self.store
//             .assign_permission_to_role(role_id, permission_id, granted)
//             .await
//     }
// }

use anyhow::{Result, anyhow};
use argon2::{
    Argon2, PasswordVerifier,
    password_hash::{PasswordHasher, SaltString, rand_core::OsRng},
};
use async_trait::async_trait;
use chrono::{Duration, Utc};
use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use uuid::Uuid;

// The core data structures remain the same
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct User {
    pub id: String,
    pub username: String,
    pub password_hash: String,
    pub is_active: bool,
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

/// New: Represents a dynamic, hierarchical permission.
/// This will be used to grant access to a path and all its children.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct HierarchicalPermission {
    pub id: String,
    pub path: String,
    pub action: String,
    pub granted: bool, // True for granted, false for explicit denial
    pub role_id: String,
    pub scope: String,
    pub resource: String,
}

/// The JWT claims, or payload.
/// This data is embedded in the token and sent to the client.
#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String, // Subject (user ID)
    pub username: String,
    pub exp: usize, // Expiration time
    pub iat: usize, // Issued at time
}

/// The core trait for any database backend.
/// All database-specific implementations must adhere to this contract.
#[async_trait]
pub trait AuthStore: Send + Sync {
    async fn create_user(&self, user: User) -> Result<User>;
    async fn find_user_by_username(&self, username: &str) -> Result<Option<User>>;
    async fn find_user_by_id(&self, user_id: String) -> Result<Option<User>>;

    async fn create_role(&self, role: Role) -> Result<Role>;
    async fn find_role_by_name(&self, name: &str) -> Result<Option<Role>>;
    async fn find_role_by_id(&self, role_id: String) -> Result<Option<Role>>;

    async fn create_permission(&self, permission: Permission) -> Result<Permission>;
    async fn find_permission_by_name(&self, name: &str) -> Result<Option<Permission>>;
    async fn find_permission_by_id(&self, permission_id: String) -> Result<Option<Permission>>;

    async fn assign_role_to_user(&self, user_id: String, role_id: String) -> Result<()>;
    async fn revoke_role_from_user(&self, user_id: String, role_id: String) -> Result<()>;
    async fn get_roles_for_user(&self, user_id: String) -> Result<Vec<Role>>;

    async fn assign_permission_to_role(
        &self,
        role_id: String,
        permission_id: String,
        granted: bool,
    ) -> Result<()>;
    async fn revoke_permission_from_role(
        &self,
        role_id: String,
        permission_id: String,
    ) -> Result<()>;
    async fn get_permissions_for_role(&self, role_id: String) -> Result<Vec<(Permission, bool)>>;
    async fn get_all_user_permissions(&self, user_id: String) -> Result<Vec<(Permission, bool)>>;

    // New: Functions to handle hierarchical permissions
    async fn create_hierarchical_permission(
        &self,
        permission: HierarchicalPermission,
        role_id: String,
    ) -> Result<()>;
    async fn get_hierarchical_permissions(
        &self,
        user_id: String,
    ) -> Result<Vec<HierarchicalPermission>>;
}

/// The main entry point for the authentication service.
/// This struct can be used as a standalone library.
pub struct AuthService<T: AuthStore> {
    store: Arc<T>,
    jwt_secret: String,
}

impl<T: AuthStore> AuthService<T> {
    pub fn new(store: T, jwt_secret: String) -> Self {
        Self {
            store: Arc::new(store),
            jwt_secret,
        }
    }

    /// A getter for the underlying store.
    pub fn get_store(&self) -> Arc<T> {
        self.store.clone()
    }

    /// Hashes a password using Argon2.
    pub fn hash_password(&self, password: &str) -> Result<String> {
        let salt = SaltString::generate(&mut OsRng);
        let argon2 = Argon2::default();
        let password_hash = argon2
            .hash_password(password.as_bytes(), &salt)?
            .to_string();
        Ok(password_hash)
    }

    /// Verifies a password against a stored hash.
    pub fn verify_password(&self, password: &str, hash: &str) -> Result<()> {
        let password_hash = argon2::password_hash::PasswordHash::new(hash)?;
        Argon2::default()
            .verify_password(password.as_bytes(), &password_hash)
            .map_err(|e| anyhow!("Password verification failed: {}", e))
    }

    /// Creates a new user in the store.
    pub async fn create_user(&self, username: &str, password: &str) -> Result<User> {
        let password_hash = self.hash_password(password)?;
        let new_user = User {
            id: Uuid::new_v4().to_string(),
            username: username.to_string(),
            password_hash,
            is_active: true,
        };
        self.store.create_user(new_user).await
    }

    /// Authenticates a user with their username and password.
    pub async fn authenticate_user(&self, username: &str, password: &str) -> Result<User> {
        let user_option = self.store.find_user_by_username(username).await?;
        match user_option {
            Some(user) => {
                if !user.is_active {
                    return Err(anyhow!("User is not active"));
                }
                self.verify_password(password, &user.password_hash)?;
                Ok(user)
            }
            None => Err(anyhow!("User not found")),
        }
    }

    /// Checks if a user has a specific permission.
    /// This function handles the complex logic of checking roles and explicit denials.
    pub async fn check_permission(&self, user_id: String, permission_name: &str) -> Result<bool> {
        let all_permissions = self.store.get_all_user_permissions(user_id).await?;

        let required_permission_id =
            if let Some(p) = self.store.find_permission_by_name(permission_name).await? {
                p.id
            } else {
                return Ok(false);
            };

        // Check for explicit denial first
        if all_permissions
            .iter()
            .any(|(p, granted)| p.id == required_permission_id && !granted)
        {
            return Ok(false);
        }

        // Check for granted permission
        if all_permissions
            .iter()
            .any(|(p, granted)| p.id == required_permission_id && *granted)
        {
            return Ok(true);
        }

        Ok(false)
    }

    /// Creates a JWT for a given user.
    pub fn create_jwt(&self, user: &User) -> Result<String> {
        let now = Utc::now();
        let expiration = now + Duration::hours(24);

        let claims = Claims {
            sub: user.id.to_string(),
            username: user.username.clone(),
            exp: expiration.timestamp() as usize,
            iat: now.timestamp() as usize,
        };

        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(self.jwt_secret.as_bytes()),
        )
        .map_err(|e| anyhow!("Failed to create JWT: {}", e))
    }

    /// Validates a JWT and returns the claims if valid.
    pub fn validate_jwt(&self, token: &str) -> Result<Claims> {
        decode::<Claims>(
            token,
            &DecodingKey::from_secret(self.jwt_secret.as_bytes()),
            &Validation::default(),
        )
        .map(|data| data.claims)
        .map_err(|e| anyhow!("Invalid JWT: {}", e))
    }

    /// New: Dynamic policy engine for hierarchical permissions.
    /// This is the seamless, high-level method a developer will use.
    pub async fn check_access(
        &self,
        user_id: String,
        resource_path: &str,
        action: &str,
    ) -> Result<bool> {
        let user_permissions = self.store.get_hierarchical_permissions(user_id).await?;

        // Find the most specific granted permission
        let mut best_match_granted: Option<HierarchicalPermission> = None;
        let mut best_match_denied: Option<HierarchicalPermission> = None;

        for perm in user_permissions {
            // Check if the permission path is a prefix of the requested resource path
            if resource_path.starts_with(&perm.path) {
                // Check if the permission applies to the requested action
                if perm.action == action {
                    let path_len = perm.path.len();
                    if perm.granted {
                        if best_match_granted.is_none()
                            || path_len > best_match_granted.clone().unwrap().path.len()
                        {
                            best_match_granted = Some(perm.clone());
                        }
                    } else {
                        if best_match_denied.is_none()
                            || path_len > best_match_denied.clone().unwrap().path.len()
                        {
                            best_match_denied = Some(perm.clone());
                        }
                    }
                }
            }
        }

        // Policy evaluation:
        // 1. If an explicit denial is more specific than the best granted permission, deny.
        if let Some(denied) = best_match_denied {
            if let Some(granted) = &best_match_granted {
                if denied.path.len() > granted.path.len() {
                    return Ok(false);
                }
            } else {
                return Ok(false); // There's a denial and no grants, so deny.
            }
        }

        // 2. Otherwise, access is granted if a matching permission exists.
        Ok(best_match_granted.is_some())
    }

    // Expose underlying store methods
    pub async fn find_user_by_id(&self, user_id: String) -> Result<Option<User>> {
        self.store.find_user_by_id(user_id).await
    }
    pub async fn create_role(&self, role: Role) -> Result<Role> {
        self.store.create_role(role).await
    }
    pub async fn find_role_by_id(&self, role_id: String) -> Result<Option<Role>> {
        self.store.find_role_by_id(role_id).await
    }
    pub async fn create_permission(&self, permission: Permission) -> Result<Permission> {
        self.store.create_permission(permission).await
    }
    pub async fn find_permission_by_name(&self, name: &str) -> Result<Option<Permission>> {
        self.store.find_permission_by_name(name).await
    }
    pub async fn assign_role_to_user(&self, user_id: String, role_id: String) -> Result<()> {
        self.store.assign_role_to_user(user_id, role_id).await
    }
    pub async fn assign_permission_to_role(
        &self,
        role_id: String,
        permission_id: String,
        granted: bool,
    ) -> Result<()> {
        self.store
            .assign_permission_to_role(role_id, permission_id, granted)
            .await
    }
}
