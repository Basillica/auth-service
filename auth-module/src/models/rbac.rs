use std::hash::{Hash, Hasher};

// Represent a single permission (e.g., "/organisation/*")
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Permission(pub String);

impl Permission {
    pub fn new(path: &str) -> Self {
        Permission(path.to_string())
    }
}

impl Hash for Permission {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

pub trait RbacUser {
    fn permissions(&self) -> &Vec<String>; // Return a reference to the Vec<String>
    fn id(&self) -> &str; // Add ID getter
    fn has_permission(&self, permission: &Permission) -> bool;
}

// Trait for any entity that must have an ID and a scope
pub trait ScopedEntity {
    #[allow(dead_code)]
    fn get_id(&self) -> &str;
    fn get_scope(&self) -> &str;
}
