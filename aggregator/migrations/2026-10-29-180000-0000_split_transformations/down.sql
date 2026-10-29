-- This file should undo anything in `up.sql`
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

insert into transformations (item_id, kind, title, content, created_at)
select item_id, 'translation', title, content, created_at from translations;

-- summaries do not store a title, take it from the translation or the item
insert into transformations (item_id, kind, title, content, created_at)
select s.item_id, 'summarization', coalesce(t.title, i.title), s.content, s.created_at
from summaries s
join items i on i.id = s.item_id
left join translations t on t.item_id = s.item_id;

drop table summaries;
drop table translations;
