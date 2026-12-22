-- Metadata sheet of an item and the values a plugin wrote itself (see migrations/0040_metadata_sheet.sql for PostgreSQL).
alter table core_resource_attrs add column external integer not null default 0;

create table core_resource_metadata (
    resource_id  text primary key references core_resources(id) on delete cascade,
    data         text not null default '{}',
    updated_at   text not null default (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_by   text references core_users(id) on delete set null
);

create table core_resource_metadata_published (
    resource_id   text primary key references core_resources(id) on delete cascade,
    version       integer not null,
    data          text not null,
    published_at  text not null default (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
);
