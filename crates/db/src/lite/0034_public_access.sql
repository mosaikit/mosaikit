-- Public access: items published on the Home of a tenant, visible to everybody, also to people who are not
-- signed in (see migrations/0036_public_access.sql for PostgreSQL). The access rule itself is the SQL template
-- of the guard (`level_for`), which reads this table when the tenant setting `public_access_enabled` is on.

create table core_public_items (
    resource_id   uuid primary key references core_resources(id) on delete cascade,
    tenant_id     uuid not null references core_tenants(id) on delete cascade,
    published_by  uuid references core_users(id) on delete set null,
    published_at  timestamptz not null default (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
);
create index core_public_items_tenant on core_public_items (tenant_id);
