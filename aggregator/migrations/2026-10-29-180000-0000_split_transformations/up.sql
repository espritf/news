-- Your SQL goes here
create table translations
(
    item_id    integer primary key not null,
    title      text not null,
    content    text not null,
    created_at timestamp not null default current_timestamp,
    foreign key (item_id) references items (id) on delete cascade
);

create table summaries
(
    item_id    integer primary key not null,
    content    text not null,
    created_at timestamp not null default current_timestamp,
    foreign key (item_id) references items (id) on delete cascade
);

insert into translations (item_id, title, content, created_at)
select item_id, title, content, created_at from transformations where kind = 'translation';

insert into summaries (item_id, content, created_at)
select item_id, content, created_at from transformations where kind = 'summarization';

drop table transformations;
