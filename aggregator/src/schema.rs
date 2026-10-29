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
    summaries (item_id) {
        item_id -> Integer,
        content -> Text,
        created_at -> Timestamp,
    }
}

diesel::table! {
    translations (item_id) {
        item_id -> Integer,
        title -> Text,
        content -> Text,
        created_at -> Timestamp,
        lang -> Text,
    }
}

diesel::joinable!(items -> channels (channel_id));
diesel::joinable!(summaries -> items (item_id));
diesel::joinable!(translations -> items (item_id));

diesel::allow_tables_to_appear_in_same_query!(channels, items, summaries, translations,);
