use actix_web::{web , HttpResponse , Responder};
use diesel::prelude::*;
use crate::user_models::{User, NewUser , UpdateUser , DeleteUser};
use crate::db::establish_connection;
use crate::schema::users;
use serde::Serialize;

#[derive(Serialize)]
pub struct Message {
    pub message: String,
}

#[derive(Serialize)]
pub struct UserMessage {
    pub name : String,
    pub age : String,
}

// User handlers
pub async fn create_user(new_user: web::Json<NewUser>) -> impl Responder {

    let mut conn = establish_connection();

    let new_user = new_user.into_inner();


    diesel::insert_into(users::table)
        .values(&new_user)
        .execute(&mut conn)
        .expect("Error saving new user");

    HttpResponse::Created().json(Message { message: "User successfully created".to_string() })

}

pub async fn update_user(update_user: web::Json<UpdateUser>) -> impl Responder {

    let mut conn = establish_connection();
    let update_user = update_user.into_inner();


    diesel::update(users::table.filter(users::name.eq(update_user.name.clone())))
        .set(&update_user)
        .execute(&mut conn)
        .expect("Error saving new user");


    HttpResponse::Ok().json(Message { message: "User successfully updated".to_string() })

}

pub async fn delete_user(delete_user: web::Json<DeleteUser>) -> impl Responder {

    let mut conn = establish_connection();


    diesel::delete(users::table.filter(users::name.eq(delete_user.name.clone())))
        .execute(&mut conn)
        .expect("Error saving new user");


    HttpResponse::Ok().json(Message { message: "User successfully deleted".to_string() })
}


pub async fn all_users() -> impl Responder {
    let mut conn = establish_connection();

    let message : Vec<UserMessage> = users::table.load::<User>(&mut conn)
        .expect("Error loading users")
        .into_iter()
        .map(|user| UserMessage {
            name: user.name,
            age: user.age.to_string(),
        })
        .collect();


    HttpResponse::Ok().json(message)

}