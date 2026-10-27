-- Your SQL goes here
create table transformations
(
    id         integer primary key not null,
    item_id    integer not null,
    kind       text not null,
    title      text not null,
    content    text not null,
    created_at timestamp not null default current_timestamp,
    unique (item_id, kind),
    foreign key (item_id) references items (id) on delete cascade
);
