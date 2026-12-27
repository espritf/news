create table channels
(
    id              integer primary key not null,
    title           text not null,
    link            text not null unique,
    language        text not null,
    last_build_date timestamp
);

create table items
(
    id             integer primary key not null,
    channel_id     integer not null,
    guid           text unique not null,
    title          text not null,
    link           text not null,
    tags           text_json,
    pub_date       timestamp not null,
    published_id   integer,
    content        text not null,
    transformed_at timestamp,
    foreign key (channel_id) references channels (id) on delete cascade
);

create table translations
(
    item_id    integer primary key not null,
    title      text not null,
    content    text not null,
    created_at timestamp not null default current_timestamp,
    lang       text not null,
    foreign key (item_id) references items (id) on delete cascade
);

create table summaries
(
    item_id    integer primary key not null,
    title      text not null,
    content    text not null,
    created_at timestamp not null default current_timestamp,
    foreign key (item_id) references items (id) on delete cascade
);
