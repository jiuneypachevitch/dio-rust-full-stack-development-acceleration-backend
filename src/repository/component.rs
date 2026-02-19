use crate::{database::Db, model::component::Component, schema::components};
use rocket_db_pools::{
    diesel::{prelude::RunQueryDsl, query_dsl::methods::FilterDsl, ExpressionMethods, QueryResult},
    Connection,
};

pub async fn list_components(db: &mut Connection<Db>) -> QueryResult<Vec<Component>> {
    Ok(components::table.load::<Component>(db).await?)
}

pub async fn insert_component(
    component: Component,
    db: &mut Connection<Db>,
) -> QueryResult<Component> {
    Ok(diesel::insert_into(components::table)
        .values(component)
        .get_result::<Component>(db)
        .await?)
}

pub async fn list_components_by_ids(
    ids: &[uuid::Uuid],
    db: &mut Connection<Db>,
) -> QueryResult<Vec<Component>> {
    Ok(components::table
        .filter(components::id.eq_any(ids))
        .load::<Component>(db)
        .await?)
}
