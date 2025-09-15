use crate::auth::{AuthStore, HierarchicalPermission, Permission, Role, User};
use anyhow::Result;
use async_trait::async_trait;
use sqlx::{FromRow, PgPool};

pub struct PostgresAuthStore {
    pool: PgPool,
}

impl PostgresAuthStore {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[derive(FromRow)]
struct UserRow {
    id: String,
    username: String,
    password_hash: String,
    is_active: bool,
}

impl From<UserRow> for User {
    fn from(row: UserRow) -> Self {
        User {
            id: row.id,
            username: row.username,
            password_hash: row.password_hash,
            is_active: row.is_active,
        }
    }
}

#[derive(FromRow)]
struct RoleRow {
    id: String,
    name: String,
}

impl From<RoleRow> for Role {
    fn from(row: RoleRow) -> Self {
        Role {
            id: row.id,
            name: row.name,
        }
    }
}

#[derive(FromRow)]
struct PermissionRow {
    id: String,
    name: String,
    description: Option<String>,
}

impl From<PermissionRow> for Permission {
    fn from(row: PermissionRow) -> Self {
        Permission {
            id: row.id,
            name: row.name,
            description: row.description,
        }
    }
}

// New helper struct to handle the tuple deserialization issue
#[derive(FromRow, Clone)]
struct PermissionWithGrantedStatus {
    id: String,
    name: String,
    description: Option<String>,
    granted: bool,
}

impl From<PermissionWithGrantedStatus> for Permission {
    fn from(row: PermissionWithGrantedStatus) -> Self {
        Permission {
            id: row.id,
            name: row.name,
            description: row.description,
        }
    }
}

#[derive(FromRow, Clone)]
struct HierarchicalPermissionRow {
    id: String,
    role_id: String,
    scope: String,
    action: String,
    resource: String,
    granted: bool,
}

impl From<HierarchicalPermissionRow> for HierarchicalPermission {
    fn from(row: HierarchicalPermissionRow) -> Self {
        HierarchicalPermission {
            id: row.id,
            role_id: row.role_id,
            scope: row.scope.clone(),
            path: row.scope,
            action: row.action,
            resource: row.resource,
            granted: row.granted,
        }
    }
}

#[async_trait]
impl AuthStore for PostgresAuthStore {
    async fn create_user(&self, user: User) -> Result<User> {
        let user_row = sqlx::query_as::<_, UserRow>(
            "INSERT INTO users (id, username, password_hash, is_active) VALUES ($1, $2, $3, $4) RETURNING id, username, password_hash, is_active"
        )
        .bind(user.id)
        .bind(&user.username)
        .bind(&user.password_hash)
        .bind(user.is_active)
        .fetch_one(&self.pool)
        .await?;

        Ok(user_row.into())
    }

    async fn find_user_by_username(&self, username: &str) -> Result<Option<User>> {
        let user_row = sqlx::query_as::<_, UserRow>(
            "SELECT id, username, password_hash, is_active FROM users WHERE username = $1",
        )
        .bind(username)
        .fetch_optional(&self.pool)
        .await?;

        Ok(user_row.map(|row| row.into()))
    }

    async fn find_user_by_id(&self, user_id: String) -> Result<Option<User>> {
        let user_row = sqlx::query_as::<_, UserRow>(
            "SELECT id, username, password_hash, is_active FROM users WHERE id = $1",
        )
        .bind(user_id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(user_row.map(|row| row.into()))
    }

    async fn create_role(&self, role: Role) -> Result<Role> {
        let role_row = sqlx::query_as::<_, RoleRow>(
            "INSERT INTO roles (id, name) VALUES ($1, $2) RETURNING id, name",
        )
        .bind(role.id)
        .bind(&role.name)
        .fetch_one(&self.pool)
        .await?;
        Ok(role_row.into())
    }

    async fn find_role_by_name(&self, name: &str) -> Result<Option<Role>> {
        let role_row = sqlx::query_as::<_, RoleRow>("SELECT id, name FROM roles WHERE name = $1")
            .bind(name)
            .fetch_optional(&self.pool)
            .await?;
        Ok(role_row.map(|row| row.into()))
    }

    async fn find_role_by_id(&self, role_id: String) -> Result<Option<Role>> {
        let role_row = sqlx::query_as::<_, RoleRow>("SELECT id, name FROM roles WHERE id = $1")
            .bind(role_id)
            .fetch_optional(&self.pool)
            .await?;
        Ok(role_row.map(|row| row.into()))
    }

    async fn create_permission(&self, permission: Permission) -> Result<Permission> {
        let permission_row = sqlx::query_as::<_, PermissionRow>(
            "INSERT INTO permissions (id, name, description) VALUES ($1, $2, $3) RETURNING id, name, description"
        )
        .bind(permission.id)
        .bind(&permission.name)
        .bind(&permission.description)
        .fetch_one(&self.pool)
        .await?;
        Ok(permission_row.into())
    }

    async fn find_permission_by_name(&self, name: &str) -> Result<Option<Permission>> {
        let permission_row = sqlx::query_as::<_, PermissionRow>(
            "SELECT id, name, description FROM permissions WHERE name = $1",
        )
        .bind(name)
        .fetch_optional(&self.pool)
        .await?;
        Ok(permission_row.map(|row| row.into()))
    }

    async fn find_permission_by_id(&self, permission_id: String) -> Result<Option<Permission>> {
        let permission_row = sqlx::query_as::<_, PermissionRow>(
            "SELECT id, name, description FROM permissions WHERE id = $1",
        )
        .bind(permission_id)
        .fetch_optional(&self.pool)
        .await?;
        Ok(permission_row.map(|row| row.into()))
    }

    async fn assign_role_to_user(&self, user_id: String, role_id: String) -> Result<()> {
        sqlx::query(
            "INSERT INTO user_roles (user_id, role_id) VALUES ($1, $2) ON CONFLICT DO NOTHING",
        )
        .bind(user_id)
        .bind(role_id)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn revoke_role_from_user(&self, user_id: String, role_id: String) -> Result<()> {
        sqlx::query("DELETE FROM user_roles WHERE user_id = $1 AND role_id = $2")
            .bind(user_id)
            .bind(role_id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    async fn get_roles_for_user(&self, user_id: String) -> Result<Vec<Role>> {
        let role_rows = sqlx::query_as::<_, RoleRow>(
            "SELECT r.id, r.name FROM roles r JOIN user_roles ur ON r.id = ur.role_id WHERE ur.user_id = $1"
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await?;
        Ok(role_rows.into_iter().map(|row| row.into()).collect())
    }

    async fn assign_permission_to_role(
        &self,
        role_id: String,
        permission_id: String,
        granted: bool,
    ) -> Result<()> {
        sqlx::query(
            "INSERT INTO role_permissions (role_id, permission_id, granted) VALUES ($1, $2, $3) ON CONFLICT (role_id, permission_id) DO UPDATE SET granted = $3"
        )
        .bind(role_id)
        .bind(permission_id)
        .bind(granted)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn revoke_permission_from_role(
        &self,
        role_id: String,
        permission_id: String,
    ) -> Result<()> {
        sqlx::query("DELETE FROM role_permissions WHERE role_id = $1 AND permission_id = $2")
            .bind(role_id)
            .bind(permission_id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    async fn get_permissions_for_role(&self, role_id: String) -> Result<Vec<(Permission, bool)>> {
        let rows = sqlx::query_as::<_, PermissionWithGrantedStatus>(
            "SELECT p.id, p.name, p.description, rp.granted FROM permissions p JOIN role_permissions rp ON p.id = rp.permission_id WHERE rp.role_id = $1"
        )
        .bind(role_id)
        .fetch_all(&self.pool)
        .await?;

        let permissions_with_granted_status: Vec<(Permission, bool)> = rows
            .into_iter()
            .map(|p| (p.clone().into(), p.granted))
            .collect();
        Ok(permissions_with_granted_status)
    }

    async fn get_all_user_permissions(&self, user_id: String) -> Result<Vec<(Permission, bool)>> {
        let rows = sqlx::query_as::<_, PermissionWithGrantedStatus>(
            "SELECT DISTINCT p.id, p.name, p.description, rp.granted
             FROM users u
             JOIN user_roles ur ON u.id = ur.user_id
             JOIN role_permissions rp ON ur.role_id = rp.role_id
             JOIN permissions p ON rp.permission_id = p.id
             WHERE u.id = $1;",
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await?;

        let permissions_with_granted_status: Vec<(Permission, bool)> = rows
            .into_iter()
            .map(|p| (p.clone().into(), p.granted))
            .collect();
        Ok(permissions_with_granted_status)
    }

    async fn create_hierarchical_permission(
        &self,
        permission: HierarchicalPermission,
        role_id: String,
    ) -> Result<()> {
        sqlx::query(
            "INSERT INTO hierarchical_permissions (id, role_id, scope, action, resource, granted)
             VALUES ($1, $2, $3, $4, $5, $6) ON CONFLICT (id) DO NOTHING",
        )
        .bind(permission.id)
        .bind(role_id)
        .bind(&permission.scope)
        .bind(&permission.action)
        .bind(&permission.resource)
        .bind(permission.granted)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn get_hierarchical_permissions(
        &self,
        user_id: String,
    ) -> Result<Vec<HierarchicalPermission>> {
        let rows = sqlx::query_as::<_, HierarchicalPermissionRow>(
            "SELECT hp.id, hp.role_id, hp.scope, hp.action, hp.resource, hp.granted
             FROM users u
             JOIN user_roles ur ON u.id = ur.user_id
             JOIN hierarchical_permissions hp ON ur.role_id = hp.role_id
             WHERE u.id = $1",
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await?;

        let hierarchical_permissions: Vec<HierarchicalPermission> =
            rows.into_iter().map(|p| p.into()).collect();
        Ok(hierarchical_permissions)
    }
}
