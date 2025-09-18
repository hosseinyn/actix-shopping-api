use serde::{Deserialize , Serialize};
use crate::schema::shopping;
use diesel::prelude::*;

#[derive(Queryable , Serialize , Deserialize)]
pub struct Shopping {
    pub id: i32,
    pub product: String,
    pub price: i32,
    pub user_name: String,
}

#[derive(Deserialize, Serialize , Insertable)]
#[diesel(table_name = shopping)]
pub struct NewShopping {
    pub product: String,
    pub price: i32,
    pub user_name: String,
}

#[derive(Deserialize, AsChangeset)]
#[diesel(table_name = shopping)]
pub struct UpdateShopping {
    pub id: i32,
    pub product: Option<String>,
    pub price: Option<i32>,
    pub user_name: Option<String>,
}

#[derive(Deserialize)]
pub struct DeleteShopping {
    pub id: i32,
}
