alter table items add column duplicate_of integer references items (id);
