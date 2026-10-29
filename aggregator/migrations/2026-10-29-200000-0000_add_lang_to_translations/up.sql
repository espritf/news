-- the translator model only translates to English
alter table translations add column lang text not null default 'en';
