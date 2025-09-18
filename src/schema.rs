// @generated automatically by Diesel CLI.

diesel::table! {
    shopping (id) {
        id -> Integer,
        product -> Text,
        price -> Integer,
        user_name -> Text,
    }
}

diesel::table! {
    users (name) {
        name -> Text,
        age -> Integer,
    }
}

diesel::joinable!(shopping -> users (user_name));

diesel::allow_tables_to_appear_in_same_query!(shopping, users,);
