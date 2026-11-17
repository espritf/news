-- the old publish step sent each duplicate and set only duplicate_of;
-- now a sent duplicate has the published_id of its original
update items
set published_id = (select o.published_id from items o where o.id = items.duplicate_of)
where duplicate_of is not null
  and published_id is null;
