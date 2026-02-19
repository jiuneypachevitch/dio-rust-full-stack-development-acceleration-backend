use crate::types::Slot;
use rocket_db_pools::diesel::{
    AsChangeset, Identifiable, Insertable, QueryId, Queryable, Selectable,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(
    Serialize, Deserialize, QueryId, Queryable, Insertable, Identifiable, Selectable, AsChangeset,
)]
#[diesel(table_name = crate::schema::components)]
pub struct Component {
    pub id: Uuid,
    pub manufacturer: String,
    pub model: String,
    pub slot: Slot,
    pub price: i32,
}
