use schemars::JsonSchema;
use sea_orm::{Condition, IntoActiveModel, entity::prelude::*};
use serde::{Deserialize, Serialize};

use crate::business::entity::Filterable;

// --- Model for the Database ---

// 1. Define the Table Name
#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "user")]
pub struct Model {
    #[sea_orm(primary_key)] // Tells SeaORM this is the PK
    pub id: i32, // Rust's i32 maps to SQL INT
    pub email: String,
    pub name: String,
    pub hashed_password: String,
    pub status: i32,
    pub created_at: DateTimeUtc,
    pub updated_at: DateTimeUtc,
}

// 2. Define Relationships (We have none yet, so it's empty)
#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

// 3. Define ActiveModel
// This trait enables the "Active Record" behavior (save, delete, etc.)
impl ActiveModelBehavior for ActiveModel {}

// --- Structs that used in domain ---

pub struct CreateUserDomParam {
    pub name: String,
    pub email: String,
    pub hashed_password: String,
}

#[derive(Default, Debug)]
pub struct UserDomParam {
    pub id: Option<i32>,
    pub ids: Option<Vec<i32>>,
    pub email_eq: Option<String>,
}

// --- Structs that used in the usecase ---

pub struct CreateUserUseParam {
    pub name: String,
    pub email: String,
    pub password: String,
}

#[derive(Serialize, JsonSchema, Debug)]
pub struct UserUseResponse {
    pub id: i32,
    pub email: String,
    pub name: String,
}

impl From<Model> for UserUseResponse {
    fn from(user: Model) -> Self {
        Self {
            id: user.id,
            email: user.email,
            name: user.name,
        }
    }
}

// --- Public structs for the Request and Response (DTO) ---

#[derive(Deserialize, JsonSchema)]
pub struct RegisterRequest {
    #[schemars(length(min = 1, max = 255))]
    pub name: String,
    #[schemars(email, length(max = 255))]
    pub email: String,
    #[schemars(length(min = 8))]
    pub password: String,
}

#[derive(Deserialize, JsonSchema)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Serialize, JsonSchema)]
pub struct LoginResponse {
    pub token: String,
}

// --- Helper Functions if needed ---

impl Filterable for UserDomParam {
    // This function replaces your 'qb.Build' logic
    fn to_condition(&self) -> Condition {
        // Condition::all() is equivalent to "WHERE 1=1" (AND logic)
        // Condition::any() is equivalent to OR logic
        let mut condition = Condition::all();

        // 1. Exact Match (Equivalent to your standard tag handling)
        if let Some(id) = self.id {
            condition = condition.add(Column::Id.eq(id));
        }

        // 2. Exact Match (Equivalent to your standard tag handling)
        if let Some(ids) = &self.ids {
            condition = condition.add(Column::Id.is_in(ids.iter().copied()));
        }

        // 3 Exact match for the email
        if let Some(email) = &self.email_eq {
            condition = condition.add(Column::Email.eq(email.as_str()));
        }

        condition
    }
}

// Map the Param to the DB ActiveModel
// This is boilerplate, but you write it once and it guarantees type safety.
impl IntoActiveModel<ActiveModel> for CreateUserDomParam {
    fn into_active_model(self) -> ActiveModel {
        ActiveModel {
            email: sea_orm::Set(self.email),
            name: sea_orm::Set(self.name),
            hashed_password: sea_orm::Set(self.hashed_password),
            status: sea_orm::Set(1),
            // Don't set ID here, the DB handles auto-increment
            ..Default::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use sea_orm::ActiveValue::{NotSet, Set};

    use super::*;

    #[test]
    fn new_user_keeps_every_field_and_starts_active() {
        let am: ActiveModel = IntoActiveModel::into_active_model(CreateUserDomParam {
            name: "n".to_string(),
            email: "e@example.com".to_string(),
            hashed_password: "hash".to_string(),
        });
        assert_eq!(am.id, NotSet);
        assert_eq!(am.name, Set("n".to_string()));
        assert_eq!(am.email, Set("e@example.com".to_string()));
        assert_eq!(am.hashed_password, Set("hash".to_string()));
        assert_eq!(am.status, Set(1));
    }
}
