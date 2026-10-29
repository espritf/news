-- sqlite cannot add "not null" to a column, rebuild the table,
-- items without content are dropped
create table items_new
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

insert into items_new
select id, channel_id, guid, title, link, tags, pub_date, published_id, content, transformed_at
from items
where content is not null;

delete from translations where item_id not in (select id from items_new);
delete from summaries where item_id not in (select id from items_new);

drop table items;
alter table items_new rename to items;
