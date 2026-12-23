-- Self registration (see migrations/0043 for PostgreSQL).
create table core_registrations (
    id           text primary key,
    tenant_id    text not null references core_tenants(id) on delete cascade,
    username     text not null,
    display_name text not null default '',
    email        text not null,
    token_hash   text not null unique,
    state        text not null default 'pending_email' check (state in ('pending_email', 'pending_approval')),
    created_at   text not null default (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    expires_at   text not null
);
create index core_registrations_tenant on core_registrations (tenant_id, state);
