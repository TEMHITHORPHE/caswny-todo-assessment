use serde::{Deserialize, Serialize};



#[derive(Serialize, Deserialize, Default)]
pub struct CreateUser {
    pub username: String,
    pub password: String,
}