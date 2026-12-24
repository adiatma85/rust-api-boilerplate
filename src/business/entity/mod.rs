pub mod auth;
pub mod card;
pub mod error;
pub mod response;
pub mod user;
pub mod util;

use sea_orm::{ColumnTrait, Condition, Order};

pub trait Filterable {
    fn to_condition(&self) -> Condition;
}

pub trait Sortable {
    type Column: ColumnTrait;

    /// The first column matters most. Empty means the default order.
    fn sort_by(&self) -> Vec<(Self::Column, Order)>;
}

pub trait Updatable<A> {
    fn apply_to(self, active_model: A) -> A;
}
