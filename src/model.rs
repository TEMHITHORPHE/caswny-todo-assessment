use serde::{Deserialize, Serialize};

use crate::schema::User;

#[derive(Serialize, Deserialize, Default)]
pub struct UserCreds {
    pub username: String,
    pub password: String,
}

#[derive(Serialize, Deserialize, Default)]
pub struct CreateTodo {
    pub text: String,
    pub done: bool,
}

#[derive(Serialize, Deserialize, Default)]
pub struct UpdateTodo {
    pub text: Option<String>,
    pub done: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct DisplayedUser {
    pub id: i64,
    pub username: String,
}

impl From<User> for DisplayedUser {
    fn from(value: User) -> Self {
        DisplayedUser {
            id: value.id,
            username: value.username,
        }
    }
}
