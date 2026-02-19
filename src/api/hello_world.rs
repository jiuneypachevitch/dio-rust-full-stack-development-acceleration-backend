use rocket::{fairing::AdHoc, get, routes};

pub fn stage() -> AdHoc {
    AdHoc::on_ignite("Hello World Routes", |rocket| async {
        rocket.mount("/", routes![hello_world])
    })
}

#[get("/")]
pub async fn hello_world() -> &'static str {
    "hello, world!"
}
