// @generated automatically by Diesel CLI.

diesel::table! {
    channels (id) {
        id -> Integer,
        title -> Text,
        link -> Text,
        language -> Text,
        last_build_date -> Nullable<Timestamp>,
    }
}

diesel::table! {
    items (id) {
        id -> Integer,
        channel_id -> Integer,
        guid -> Text,
        title -> Text,
        link -> Text,
        tags -> Nullable<Text>,
        pub_date -> Timestamp,
        published_id -> Nullable<Integer>,
        content -> Nullable<Text>,
        transformed_at -> Nullable<Timestamp>,
    }
}

diesel::table! {
    transformations (id) {
        id -> Integer,
        item_id -> Integer,
        kind -> Text,
        title -> Text,
        content -> Text,
        created_at -> Timestamp,
    }
}

diesel::joinable!(items -> channels (channel_id));
diesel::joinable!(transformations -> items (item_id));

diesel::allow_tables_to_appear_in_same_query!(channels, items, transformations,);
