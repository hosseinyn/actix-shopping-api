use serde::{Deserialize , Serialize};
use crate::schema::users;
use diesel::prelude::*;

#[derive(Queryable , Serialize , Deserialize)]
pub struct User {
    pub name: String,
    pub age: i32,
}

#[derive(Deserialize, Serialize , Insertable)]
#[diesel(table_name = users)]
pub struct NewUser {
    pub name: String,
    pub age: i32,
}

#[derive(Deserialize, AsChangeset)]
#[diesel(table_name = users)]
pub struct UpdateUser {
    pub name: String,
    pub age: Option<i32>,
}

#[derive(Deserialize)]
pub struct DeleteUser {
    pub name: String,
}
