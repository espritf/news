create table embeddings
(
    item_id    integer primary key not null,
    vector     blob not null,
    created_at timestamp not null default current_timestamp,
    foreign key (item_id) references items (id) on delete cascade
);
