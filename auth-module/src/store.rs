// use crate::auth::{AuthStore, Permission, Role, RolePermission, User, UserRole};
// use anyhow::{Result, anyhow};
// use async_trait::async_trait;
// use std::collections::HashMap;
// use tokio::sync::Mutex;
// use uuid::Uuid;

// #[derive(Default)]
// pub struct InMemoryAuthStore {
//     users: Mutex<HashMap<String, User>>,
//     usernames: Mutex<HashMap<String, String>>,
//     roles: Mutex<HashMap<String, Role>>,
//     role_names: Mutex<HashMap<String, String>>,
//     permissions: Mutex<HashMap<String, Permission>>,
//     permission_names: Mutex<HashMap<String, String>>,
//     user_roles: Mutex<HashMap<String, Vec<UserRole>>>,
//     role_permissions: Mutex<HashMap<String, Vec<RolePermission>>>,
// }

// #[async_trait]
// impl AuthStore for InMemoryAuthStore {
//     // Methods for User, Role, and Permission creation and retrieval
//     async fn create_user(&self, user: User) -> Result<User> {
//         let mut users = self.users.lock().await;
//         let mut usernames = self.usernames.lock().await;
//         if usernames.contains_key(&user.username) {
//             return Err(anyhow!("Username already exists"));
//         }
//         usernames.insert(user.username.clone(), user.id.clone());
//         users.insert(user.id.clone(), user.clone());
//         Ok(user)
//     }

//     async fn find_user_by_username(&self, username: &str) -> Result<Option<User>> {
//         let usernames = self.usernames.lock().await;
//         let users = self.users.lock().await;
//         if let Some(id) = usernames.get(username) {
//             Ok(users.get(id).cloned())
//         } else {
//             Ok(None)
//         }
//     }

//     async fn find_user_by_id(&self, user_id: Uuid) -> Result<Option<User>> {
//         let users = self.users.lock().await;
//         Ok(users.get(&user_id).cloned())
//     }

//     async fn create_role(&self, role: Role) -> Result<Role> {
//         let mut roles = self.roles.lock().await;
//         let mut role_names = self.role_names.lock().await;
//         if role_names.contains_key(&role.name) {
//             return Err(anyhow!("Role name already exists"));
//         }
//         role_names.insert(role.name.clone(), role.id.clone());
//         roles.insert(role.id.clone(), role.clone());
//         Ok(role)
//     }

//     async fn find_role_by_name(&self, name: &str) -> Result<Option<Role>> {
//         let role_names = self.role_names.lock().await;
//         let roles = self.roles.lock().await;
//         if let Some(id) = role_names.get(name) {
//             Ok(roles.get(id).cloned())
//         } else {
//             Ok(None)
//         }
//     }

//     async fn find_role_by_id(&self, role_id: String) -> Result<Option<Role>> {
//         let roles = self.roles.lock().await;
//         Ok(roles.get(&role_id).cloned())
//     }

//     async fn create_permission(&self, permission: Permission) -> Result<Permission> {
//         let mut permissions = self.permissions.lock().await;
//         let mut permission_names = self.permission_names.lock().await;
//         if permission_names.contains_key(&permission.name) {
//             return Err(anyhow!("Permission name already exists"));
//         }
//         permission_names.insert(permission.name.clone(), permission.id.clone());
//         permissions.insert(permission.id.clone(), permission.clone());
//         Ok(permission)
//     }

//     async fn find_permission_by_name(&self, name: &str) -> Result<Option<Permission>> {
//         let permission_names = self.permission_names.lock().await;
//         let permissions = self.permissions.lock().await;
//         if let Some(id) = permission_names.get(name) {
//             Ok(permissions.get(id).cloned())
//         } else {
//             Ok(None)
//         }
//     }

//     async fn find_permission_by_id(&self, permission_id: String) -> Result<Option<Permission>> {
//         let permissions = self.permissions.lock().await;
//         Ok(permissions.get(&permission_id).cloned())
//     }

//     // Methods for relations
//     async fn assign_role_to_user(&self, user_id: String, role_id: String) -> Result<()> {
//         let mut user_roles = self.user_roles.lock().await;
//         user_roles
//             .entry(user_id.clone())
//             .or_insert_with(Vec::new)
//             .push(UserRole { user_id, role_id });
//         Ok(())
//     }

//     async fn revoke_role_from_user(&self, user_id: String, role_id: String) -> Result<()> {
//         let mut user_roles = self.user_roles.lock().await;
//         if let Some(roles) = user_roles.get_mut(&user_id) {
//             roles.retain(|r| r.role_id != role_id);
//         }
//         Ok(())
//     }

//     async fn get_roles_for_user(&self, user_id: String) -> Result<Vec<Role>> {
//         let user_roles = self.user_roles.lock().await;
//         let roles_lock = self.roles.lock().await;
//         let mut user_roles_vec = Vec::new();
//         if let Some(role_links) = user_roles.get(&user_id) {
//             for link in role_links {
//                 if let Some(role) = roles_lock.get(&link.role_id) {
//                     user_roles_vec.push(role.clone());
//                 }
//             }
//         }
//         Ok(user_roles_vec)
//     }

//     async fn assign_permission_to_role(
//         &self,
//         role_id: String,
//         permission_id: String,
//         granted: bool,
//     ) -> Result<()> {
//         let mut role_permissions = self.role_permissions.lock().await;
//         role_permissions
//             .entry(role_id.clone())
//             .or_insert_with(Vec::new)
//             .push(RolePermission {
//                 role_id,
//                 permission_id,
//                 granted,
//             });
//         Ok(())
//     }

//     async fn revoke_permission_from_role(
//         &self,
//         role_id: String,
//         permission_id: String,
//     ) -> Result<()> {
//         let mut role_permissions = self.role_permissions.lock().await;
//         if let Some(permissions) = role_permissions.get_mut(&role_id) {
//             permissions.retain(|p| p.permission_id != permission_id);
//         }
//         Ok(())
//     }

//     async fn get_permissions_for_role(&self, role_id: String) -> Result<Vec<(Permission, bool)>> {
//         let role_permissions = self.role_permissions.lock().await;
//         let permissions_lock = self.permissions.lock().await;
//         let mut role_perms_vec = Vec::new();
//         if let Some(perm_links) = role_permissions.get(&role_id) {
//             for link in perm_links {
//                 if let Some(perm) = permissions_lock.get(&link.permission_id) {
//                     role_perms_vec.push((perm.clone(), link.granted));
//                 }
//             }
//         }
//         Ok(role_perms_vec)
//     }

//     async fn get_all_user_permissions(&self, user_id: String) -> Result<Vec<(Permission, bool)>> {
//         let user_roles_lock = self.user_roles.lock().await;
//         let role_permissions_lock = self.role_permissions.lock().await;
//         let permissions_lock = self.permissions.lock().await;

//         let mut all_perms: Vec<(Permission, bool)> = Vec::new();
//         if let Some(roles) = user_roles_lock.get(&user_id) {
//             for user_role in roles {
//                 if let Some(role_perms) = role_permissions_lock.get(&user_role.role_id) {
//                     for role_perm in role_perms {
//                         if let Some(perm) = permissions_lock.get(&role_perm.permission_id) {
//                             all_perms.push((perm.clone(), role_perm.granted));
//                         }
//                     }
//                 }
//             }
//         }
//         Ok(all_perms)
//     }
// }

use crate::auth::{
    AuthStore, HierarchicalPermission, Permission, Role, RolePermission, User, UserRole,
};
use anyhow::{Result, anyhow};
use async_trait::async_trait;
use std::collections::HashMap;
use tokio::sync::Mutex;

#[derive(Default)]
pub struct InMemoryAuthStore {
    users: Mutex<HashMap<String, User>>,
    usernames: Mutex<HashMap<String, String>>,
    roles: Mutex<HashMap<String, Role>>,
    role_names: Mutex<HashMap<String, String>>,
    permissions: Mutex<HashMap<String, Permission>>,
    permission_names: Mutex<HashMap<String, String>>,
    user_roles: Mutex<HashMap<String, Vec<UserRole>>>,
    role_permissions: Mutex<HashMap<String, Vec<RolePermission>>>,
    hierarchical_permissions: Mutex<HashMap<String, Vec<HierarchicalPermission>>>,
}

#[async_trait]
impl AuthStore for InMemoryAuthStore {
    // Methods for User, Role, and Permission creation and retrieval
    async fn create_user(&self, user: User) -> Result<User> {
        let mut users = self.users.lock().await;
        let mut usernames = self.usernames.lock().await;
        if usernames.contains_key(&user.username) {
            return Err(anyhow!("Username already exists"));
        }
        usernames.insert(user.username.clone(), user.id.clone());
        users.insert(user.id.clone(), user.clone());
        Ok(user)
    }

    async fn find_user_by_username(&self, username: &str) -> Result<Option<User>> {
        let usernames = self.usernames.lock().await;
        let users = self.users.lock().await;
        if let Some(id) = usernames.get(username) {
            Ok(users.get(id).cloned())
        } else {
            Ok(None)
        }
    }

    async fn find_user_by_id(&self, user_id: String) -> Result<Option<User>> {
        let users = self.users.lock().await;
        Ok(users.get(&user_id).cloned())
    }

    async fn create_role(&self, role: Role) -> Result<Role> {
        let mut roles = self.roles.lock().await;
        let mut role_names = self.role_names.lock().await;
        if role_names.contains_key(&role.name) {
            return Err(anyhow!("Role name already exists"));
        }
        role_names.insert(role.name.clone(), role.id.clone());
        roles.insert(role.id.clone(), role.clone());
        Ok(role)
    }

    async fn find_role_by_name(&self, name: &str) -> Result<Option<Role>> {
        let role_names = self.role_names.lock().await;
        let roles = self.roles.lock().await;
        if let Some(id) = role_names.get(name) {
            Ok(roles.get(id).cloned())
        } else {
            Ok(None)
        }
    }

    async fn find_role_by_id(&self, role_id: String) -> Result<Option<Role>> {
        let roles = self.roles.lock().await;
        Ok(roles.get(&role_id).cloned())
    }

    async fn create_permission(&self, permission: Permission) -> Result<Permission> {
        let mut permissions = self.permissions.lock().await;
        let mut permission_names = self.permission_names.lock().await;
        if permission_names.contains_key(&permission.name) {
            return Err(anyhow!("Permission name already exists"));
        }
        permission_names.insert(permission.name.clone(), permission.id.clone());
        permissions.insert(permission.id.clone(), permission.clone());
        Ok(permission)
    }

    async fn find_permission_by_name(&self, name: &str) -> Result<Option<Permission>> {
        let permission_names = self.permission_names.lock().await;
        let permissions = self.permissions.lock().await;
        if let Some(id) = permission_names.get(name) {
            Ok(permissions.get(id).cloned())
        } else {
            Ok(None)
        }
    }

    async fn find_permission_by_id(&self, permission_id: String) -> Result<Option<Permission>> {
        let permissions = self.permissions.lock().await;
        Ok(permissions.get(&permission_id).cloned())
    }

    // Methods for relations
    async fn assign_role_to_user(&self, user_id: String, role_id: String) -> Result<()> {
        let mut user_roles = self.user_roles.lock().await;
        user_roles
            .entry(user_id.clone())
            .or_insert_with(Vec::new)
            .push(UserRole { user_id, role_id });
        Ok(())
    }

    async fn revoke_role_from_user(&self, user_id: String, role_id: String) -> Result<()> {
        let mut user_roles = self.user_roles.lock().await;
        if let Some(roles) = user_roles.get_mut(&user_id) {
            roles.retain(|r| r.role_id != role_id);
        }
        Ok(())
    }

    async fn get_roles_for_user(&self, user_id: String) -> Result<Vec<Role>> {
        let user_roles = self.user_roles.lock().await;
        let roles_lock = self.roles.lock().await;
        let mut user_roles_vec = Vec::new();
        if let Some(role_links) = user_roles.get(&user_id) {
            for link in role_links {
                if let Some(role) = roles_lock.get(&link.role_id) {
                    user_roles_vec.push(role.clone());
                }
            }
        }
        Ok(user_roles_vec)
    }

    async fn assign_permission_to_role(
        &self,
        role_id: String,
        permission_id: String,
        granted: bool,
    ) -> Result<()> {
        let mut role_permissions = self.role_permissions.lock().await;
        role_permissions
            .entry(role_id.clone())
            .or_insert_with(Vec::new)
            .push(RolePermission {
                role_id,
                permission_id,
                granted,
            });
        Ok(())
    }

    async fn revoke_permission_from_role(
        &self,
        role_id: String,
        permission_id: String,
    ) -> Result<()> {
        let mut role_permissions = self.role_permissions.lock().await;
        if let Some(permissions) = role_permissions.get_mut(&role_id) {
            permissions.retain(|p| p.permission_id != permission_id);
        }
        Ok(())
    }

    async fn get_permissions_for_role(&self, role_id: String) -> Result<Vec<(Permission, bool)>> {
        let role_permissions = self.role_permissions.lock().await;
        let permissions_lock = self.permissions.lock().await;
        let mut role_perms_vec = Vec::new();
        if let Some(perm_links) = role_permissions.get(&role_id) {
            for link in perm_links {
                if let Some(perm) = permissions_lock.get(&link.permission_id) {
                    role_perms_vec.push((perm.clone(), link.granted));
                }
            }
        }
        Ok(role_perms_vec)
    }

    async fn get_all_user_permissions(&self, user_id: String) -> Result<Vec<(Permission, bool)>> {
        let user_roles_lock = self.user_roles.lock().await;
        let role_permissions_lock = self.role_permissions.lock().await;
        let permissions_lock = self.permissions.lock().await;

        let mut all_perms: Vec<(Permission, bool)> = Vec::new();
        if let Some(roles) = user_roles_lock.get(&user_id) {
            for user_role in roles {
                if let Some(role_perms) = role_permissions_lock.get(&user_role.role_id) {
                    for role_perm in role_perms {
                        if let Some(perm) = permissions_lock.get(&role_perm.permission_id) {
                            all_perms.push((perm.clone(), role_perm.granted));
                        }
                    }
                }
            }
        }
        Ok(all_perms)
    }

    // New: Inserts a hierarchical permission for a specific role.
    async fn create_hierarchical_permission(
        &self,
        permission: HierarchicalPermission,
        role_id: String,
    ) -> Result<()> {
        let mut hierarchical_permissions = self.hierarchical_permissions.lock().await;
        hierarchical_permissions
            .entry(role_id)
            .or_insert_with(Vec::new)
            .push(permission);
        Ok(())
    }

    // New: Retrieves all hierarchical permissions for a user across all their roles.
    async fn get_hierarchical_permissions(
        &self,
        user_id: String,
    ) -> Result<Vec<HierarchicalPermission>> {
        let user_roles_lock = self.user_roles.lock().await;
        let hierarchical_permissions_lock = self.hierarchical_permissions.lock().await;

        let mut all_hierarchical_perms: Vec<HierarchicalPermission> = Vec::new();
        if let Some(roles) = user_roles_lock.get(&user_id) {
            for user_role in roles {
                if let Some(role_perms) = hierarchical_permissions_lock.get(&user_role.role_id) {
                    for perm in role_perms {
                        all_hierarchical_perms.push(perm.clone());
                    }
                }
            }
        }
        Ok(all_hierarchical_perms)
    }
}
