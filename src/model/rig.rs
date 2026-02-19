use super::component::Component;
use rocket_db_pools::diesel::{
    AsChangeset, Associations, Identifiable, Insertable, QueryId, Queryable, Selectable,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(
    Serialize, Deserialize, QueryId, Queryable, Insertable, AsChangeset, Identifiable, Selectable,
)]
#[diesel(table_name = crate::schema::rigs)]
pub struct Rig {
    pub id: Uuid,
    pub name: String,
}

#[derive(
    Serialize, Deserialize, QueryId, Queryable, Insertable, Identifiable, Associations, Selectable,
)]
#[diesel(table_name = crate::schema::rig_components)]
#[diesel(primary_key(rig_id, component_id))]
#[diesel(belongs_to(Rig))]
#[diesel(belongs_to(Component))]
pub struct RigComponent {
    pub rig_id: Uuid,
    pub component_id: Uuid,
}
