create table news_chunks
(
    id          serial primary key,
    news_id     integer not null references news (id) on delete cascade,
    chunk_index integer not null,
    chunk_text  text not null,
    chunk_v     vector(1024) not null
);

create index news_chunks_news_id_idx on news_chunks (news_id);

create table embedding_jobs
(
    news_id      integer primary key references news (id) on delete cascade,
    attempts     integer     not null default 0,
    last_error   text,
    run_after    timestamptz not null default now(),
    locked_until timestamptz
);

create index embedding_jobs_run_after_idx on embedding_jobs (run_after);
