use actix_web::{web , HttpResponse , Responder};
use diesel::prelude::*;
use crate::shopping_models::{Shopping, NewShopping , UpdateShopping , DeleteShopping};
use crate::db::establish_connection;
use crate::schema::shopping;
use serde::Serialize;

#[derive(Serialize)]
pub struct Message {
    pub message: String,
}

#[derive(Serialize)]
pub struct ShoppingMessage {
    pub id : String ,
    pub product : String,
    pub price : String,
    pub user_name : String,
}

// shopping handlers
pub async fn create_shopping(new_shopping: web::Json<NewShopping>) -> impl Responder {

    let mut conn = establish_connection();

    let new_shopping = new_shopping.into_inner();


    diesel::insert_into(shopping::table)
        .values(&new_shopping)
        .execute(&mut conn)
        .expect("Error saving new shopping");

    HttpResponse::Created().json(Message { message: "shopping successfully created".to_string() })

}

pub async fn update_shopping(update_shopping: web::Json<UpdateShopping>) -> impl Responder {

    let mut conn = establish_connection();
    let update_shopping = update_shopping.into_inner();


    diesel::update(shopping::table.filter(shopping::id.eq(update_shopping.id.clone())))
        .set(&update_shopping)
        .execute(&mut conn)
        .expect("Error saving new shopping");


    HttpResponse::Ok().json(Message { message: "shopping successfully updated".to_string() })

}

pub async fn delete_shopping(delete_shopping: web::Json<DeleteShopping>) -> impl Responder {

    let mut conn = establish_connection();


    diesel::delete(shopping::table.filter(shopping::id.eq(delete_shopping.id.clone())))
        .execute(&mut conn)
        .expect("Error saving new shopping");


    HttpResponse::Ok().json(Message { message: "shopping successfully deleted".to_string() })
}


pub async fn all_shoppings() -> impl Responder {
    let mut conn = establish_connection();

    let message : Vec<ShoppingMessage> = shopping::table.load::<Shopping>(&mut conn)
        .expect("Error loading shoppings")
        .into_iter()
        .map(|shopping| ShoppingMessage {
            id: shopping.id.to_string(),
            product: shopping.product.clone(),
            price: shopping.price.to_string(),
            user_name: shopping.user_name.clone(),
        })
        .collect();


    HttpResponse::Ok().json(message)

}