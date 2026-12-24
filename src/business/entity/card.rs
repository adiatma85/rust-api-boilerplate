use schemars::JsonSchema;
use sea_orm::{Condition, IntoActiveModel, Order, entity::prelude::*};
use serde::{Deserialize, Serialize};

use crate::business::entity::{
    Filterable, Sortable, Updatable, card,
    util::{Paginatable, PaginationParams},
};

// --- Model for the Database ---

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "card")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub title: String,
    #[sea_orm(column_type = "Text", nullable)] // Maps to SQL TEXT and Option<String>
    pub description: Option<String>,
    pub card_status: String, // Storing "todo", "in-progress", "done" as simple strings
    pub user_id: i32,
    pub created_at: DateTimeUtc,
    pub updated_at: DateTimeUtc,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    // We will define the relationship to User later if we need to do Join queries.
    // For now, leaving this empty is perfectly fine for basic CRUD.
    #[sea_orm(
        belongs_to = "super::user::Entity",
        from = "Column::UserId",
        to = "super::user::Column::Id"
    )]
    User,
}

// Optional: If you want to use the relation in queries
impl Related<super::user::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::User.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}

// --- Structs that used in Domain ---

#[derive(Debug, PartialEq)]
pub struct CreateCardDomParam {
    pub title: String,
    pub description: Option<String>,
    pub user_id: i32,
}

#[derive(Default, Debug, PartialEq)]
pub struct CardDomParam {
    pub id: Option<i32>,
    pub ids: Option<Vec<i32>>,
    pub user_id: Option<i32>,
    // --- Other attributes is not added in here for now
    pub sort_by: Vec<CardSort>,
    pub pagination: PaginationParams,
}

#[derive(Default, Debug, PartialEq)]
pub struct CardDomUpdateParam {
    pub title: Option<String>,
    pub description: Option<String>,
    pub card_status: Option<String>,
}

// --- Structs that used in Usecase ---
#[derive(Default, Debug)]
pub struct CreateCardUseParam {
    pub title: String,
    pub description: Option<String>,
    pub user_id: i32,
}

// This will be changed
#[derive(Default, Debug)]
pub struct UpdateCardUseParam {
    pub status: String,
}

// --- Public structs for the Request and Response (DTO) ---

#[derive(Deserialize, JsonSchema)]
pub struct CreateCardRequest {
    #[schemars(length(min = 1, max = 255))]
    pub title: String,
    #[schemars(length(max = 255))]
    pub description: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
pub struct UpdateCardStatusRequest {
    pub status: CardStatus,
}

#[derive(Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum CardStatus {
    Todo,
    InProgress,
    Done,
}

impl CardStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Todo => "todo",
            Self::InProgress => "in-progress",
            Self::Done => "done",
        }
    }
}

#[derive(Deserialize, JsonSchema)]
pub struct CardPath {
    /// Card ID
    pub id: i32,
}

#[derive(Deserialize, JsonSchema)]
pub struct ListCardsQuery {
    /// Only the card with this ID
    pub id: Option<i32>,
    /// Only cards with these IDs
    pub ids: Option<Vec<i32>>,
    /// Sort order, most important first. `-` means descending. Sorted by ID if not set.
    pub sort_by: Option<Vec<CardSort>>,
    #[serde(flatten)]
    pub pagination: PaginationParams,
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize, JsonSchema)]
pub enum CardSort {
    #[serde(rename = "id")]
    IdAsc,
    #[serde(rename = "-id")]
    IdDesc,
    #[serde(rename = "title")]
    TitleAsc,
    #[serde(rename = "-title")]
    TitleDesc,
    #[serde(rename = "created_at")]
    CreatedAtAsc,
    #[serde(rename = "-created_at")]
    CreatedAtDesc,
    #[serde(rename = "updated_at")]
    UpdatedAtAsc,
    #[serde(rename = "-updated_at")]
    UpdatedAtDesc,
}

#[derive(Serialize, JsonSchema)]
pub struct CardResponse {
    pub id: i32,
    pub title: String,
    pub description: Option<String>,
    /// `todo`, `in-progress` or `done`
    pub status: String,
    pub created_at: DateTimeUtc,
    pub updated_at: DateTimeUtc,
}

impl From<Model> for CardResponse {
    fn from(card: Model) -> Self {
        Self {
            id: card.id,
            title: card.title,
            description: card.description,
            status: card.card_status,
            created_at: card.created_at,
            updated_at: card.updated_at,
        }
    }
}

// --- Helper implementation is in below ---

// Map the Param to the DB ActiveModel
// This is boilerplate, but you write it once and it guarantees type safety.
impl IntoActiveModel<ActiveModel> for CreateCardDomParam {
    fn into_active_model(self) -> ActiveModel {
        ActiveModel {
            title: sea_orm::Set(self.title),
            description: sea_orm::Set(self.description),
            user_id: sea_orm::Set(self.user_id),
            // The column has no default, and Model can't decode a NULL status
            card_status: sea_orm::Set(CardStatus::Todo.as_str().to_string()),
            // Don't set ID here, the DB handles auto-increment
            ..Default::default()
        }
    }
}

// Implement the Trait
impl Paginatable for CardDomParam {
    fn get_page(&self) -> u64 {
        // Default to page 0 or 1 depending on your preference (SeaOrm uses 0-index usually)
        self.pagination.page.unwrap_or(0)
    }

    fn get_limit(&self) -> u64 {
        // Default to 10 if not specified
        self.pagination.limit.unwrap_or(10)
    }

    fn is_limit_disabled(&self) -> bool {
        self.pagination.disable_limit
    }
}

impl Filterable for CardDomParam {
    fn to_condition(&self) -> sea_orm::Condition {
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

        // 3. User ID Match
        if let Some(user_id) = self.user_id {
            condition = condition.add(Column::UserId.eq(user_id));
        }

        condition
    }
}

impl Sortable for CardDomParam {
    type Column = Column;

    fn sort_by(&self) -> Vec<(Column, Order)> {
        self.sort_by
            .iter()
            .map(|sort| match sort {
                CardSort::IdAsc => (Column::Id, Order::Asc),
                CardSort::IdDesc => (Column::Id, Order::Desc),
                CardSort::TitleAsc => (Column::Title, Order::Asc),
                CardSort::TitleDesc => (Column::Title, Order::Desc),
                CardSort::CreatedAtAsc => (Column::CreatedAt, Order::Asc),
                CardSort::CreatedAtDesc => (Column::CreatedAt, Order::Desc),
                CardSort::UpdatedAtAsc => (Column::UpdatedAt, Order::Asc),
                CardSort::UpdatedAtDesc => (Column::UpdatedAt, Order::Desc),
            })
            .collect()
    }
}

// Implement the to make the card updatable
impl Updatable<card::ActiveModel> for CardDomUpdateParam {
    fn apply_to(self, mut active_model: card::ActiveModel) -> card::ActiveModel {
        if let Some(title) = self.title {
            active_model.title = sea_orm::Set(title);
        }

        if let Some(description) = self.description {
            active_model.description = sea_orm::Set(Some(description));
        }

        if let Some(card_status) = self.card_status {
            active_model.card_status = sea_orm::Set(card_status);
        }

        active_model
    }
}

// Implement this to make the card also updateable BUT in many case
impl IntoActiveModel<card::ActiveModel> for CardDomUpdateParam {
    fn into_active_model(self) -> card::ActiveModel {
        let mut am: card::ActiveModel = Default::default();

        if let Some(title) = self.title {
            am.title = sea_orm::Set(title);
        }
        if let Some(description) = self.description {
            am.description = sea_orm::Set(Some(description));
        }
        if let Some(card_status) = self.card_status {
            am.card_status = sea_orm::Set(card_status);
        }

        am
    }
}

#[cfg(test)]
mod tests {
    use sea_orm::ActiveValue::Set;

    use super::*;

    fn status_update() -> CardDomUpdateParam {
        CardDomUpdateParam {
            card_status: Some("done".to_string()),
            ..Default::default()
        }
    }

    #[test]
    fn new_card_keeps_owner_and_starts_as_todo() {
        let am: ActiveModel = IntoActiveModel::into_active_model(CreateCardDomParam {
            title: "t".to_string(),
            description: None,
            user_id: 7,
        });
        assert_eq!(am.user_id, Set(7));
        assert_eq!(am.card_status, Set("todo".to_string()));
    }

    #[test]
    fn every_sort_uses_the_column_it_is_named_after() {
        let names = [
            "id",
            "-id",
            "title",
            "-title",
            "created_at",
            "-created_at",
            "updated_at",
            "-updated_at",
        ];
        let param = CardDomParam {
            sort_by: serde_json::from_value(serde_json::json!(names)).unwrap(),
            ..Default::default()
        };
        let sorted: Vec<_> = Sortable::sort_by(&param)
            .into_iter()
            .map(|(column, order)| {
                let sign = if order == Order::Desc { "-" } else { "" };
                format!("{sign}{}", column.as_str())
            })
            .collect();
        assert_eq!(sorted, names);
    }

    #[test]
    fn apply_to_sets_card_status() {
        let am = Updatable::apply_to(status_update(), <ActiveModel as Default>::default());
        assert_eq!(am.card_status, Set("done".to_string()));
    }

    #[test]
    fn into_active_model_sets_card_status() {
        let am: ActiveModel = IntoActiveModel::into_active_model(status_update());
        assert_eq!(am.card_status, Set("done".to_string()));
    }
}
