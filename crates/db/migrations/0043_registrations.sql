-- Self registration (docs/architecture.md, "Registration"): somebody asks for an account in a tenant, confirms the email
-- address, and (when a Tenant Manager decides) waits for approval.
create table core.registrations (
    id           uuid primary key,
    tenant_id    uuid not null references core.tenants(id) on delete cascade,
    username     text not null,
    display_name text not null default '',
    email        text not null,
    token_hash   text not null unique,
    state        text not null default 'pending_email' check (state in ('pending_email', 'pending_approval')),
    created_at   timestamptz not null default now(),
    expires_at   timestamptz not null
);
create index on core.registrations (tenant_id, state);
