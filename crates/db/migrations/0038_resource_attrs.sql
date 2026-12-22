-- The values a plugin lets the Home filter on: the fields of a resource declared with `filter = true`,
-- kept apart from the plugin's own table so that the catalog of the Home reads them in one query.
create table core.resource_attrs (
    resource_id  uuid not null references core.resources(id) on delete cascade,
    key          text not null,
    value        text not null,
    primary key (resource_id, key)
);
