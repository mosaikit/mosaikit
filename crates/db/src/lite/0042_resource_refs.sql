-- References from an item to a thing a provider app lists (see migrations/0044 for PostgreSQL).
create table core_resource_refs (
    tenant_id text not null references core_tenants(id) on delete cascade,
    holder_id text not null references core_resources(id) on delete cascade,
    provider  text not null,
    kind      text not null,
    ref_id    text not null,
    primary key (holder_id, provider, kind, ref_id)
);
create index core_resource_refs_ref on core_resource_refs (tenant_id, provider, kind, ref_id);
