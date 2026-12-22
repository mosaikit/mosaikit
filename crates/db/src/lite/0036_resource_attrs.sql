-- The values a plugin lets the Home filter on (fields declared with `filter = true`).
create table core_resource_attrs (
    resource_id  uuid not null references core_resources(id) on delete cascade,
    key          text not null,
    value        text not null,
    primary key (resource_id, key)
);
