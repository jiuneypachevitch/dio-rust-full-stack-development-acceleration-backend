pub mod api;
pub mod database;
pub mod dto;
pub mod model;
pub mod repository;
pub mod schema;
pub mod types;

use database::Db;
use rocket::launch;
use rocket_db_pools::Database;

#[launch]
fn rocket() -> _ {
    rocket::build()
        .attach(Db::init())
        .attach(crate::api::component::stage())
        .attach(crate::api::rig::stage())
        .attach(crate::api::hello_world::stage())
}
