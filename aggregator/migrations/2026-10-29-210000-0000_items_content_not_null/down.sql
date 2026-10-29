create table items_old
(
    id             integer primary key not null,
    channel_id     integer not null,
    guid           text unique not null,
    title          text not null,
    link           text not null,
    tags           text_json,
    pub_date       timestamp not null,
    published_id   integer,
    content        text,
    transformed_at timestamp,
    foreign key (channel_id) references channels (id) on delete cascade
);

insert into items_old
select id, channel_id, guid, title, link, tags, pub_date, published_id, content, transformed_at
from items;

drop table items;
alter table items_old rename to items;
