-- References from an item to a thing a provider app lists (docs/architecture.md, "Resource providers"): the index of "where is it used".
create table core.resource_refs (
    tenant_id uuid not null references core.tenants(id) on delete cascade,
    holder_id uuid not null references core.resources(id) on delete cascade,
    provider  text not null,
    kind      text not null,
    ref_id    text not null,
    primary key (holder_id, provider, kind, ref_id)
);
create index on core.resource_refs (tenant_id, provider, kind, ref_id);
