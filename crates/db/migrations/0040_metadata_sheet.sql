-- Values a plugin wrote itself (`ctx.set_attrs`) stay as written when the item is saved.
alter table core.resource_attrs add column external boolean not null default false;

-- The metadata sheet of an item (description, keywords, licence, contact, dates, language, box, and the fields a plugin
-- adds), and the version of it that is public: a copy taken when the item is published or a change is approved.
create table core.resource_metadata (
    resource_id  uuid primary key references core.resources(id) on delete cascade,
    data         jsonb not null default '{}'::jsonb,
    updated_at   timestamptz not null default now(),
    updated_by   uuid references core.users(id) on delete set null
);

create table core.resource_metadata_published (
    resource_id   uuid primary key references core.resources(id) on delete cascade,
    version       integer not null,
    data          jsonb not null,
    published_at  timestamptz not null default now()
);
