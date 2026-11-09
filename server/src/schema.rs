// @generated automatically by Diesel CLI.

diesel::table! {
    use diesel::sql_types::*;

    news (id) {
        id -> Integer,
        sources -> Json,
        title -> Text,
        pub_date -> Timestamp,
        content -> Text,
    }
}
