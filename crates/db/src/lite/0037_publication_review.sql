-- Review of publications on the Home (see migrations/0039_publication_review.sql for PostgreSQL).

create table core_publication_requests (
    id            text primary key,
    tenant_id     text not null references core_tenants(id) on delete cascade,
    resource_id   text not null references core_resources(id) on delete cascade,
    plugin_id     text not null,
    kind          text not null,
    title         text not null,
    requested_by  text references core_users(id) on delete set null,
    request_type  text not null default 'publish' check (request_type in ('publish', 'change')),
    state         text not null default 'requested' check (state in ('requested', 'approved', 'refused', 'withdrawn')),
    reason        text not null default '',
    decided_by    text references core_users(id) on delete set null,
    decided_at    text,
    created_at    text not null default (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
);
create index core_publication_requests_tenant on core_publication_requests (tenant_id, state, created_at);
create index core_publication_requests_resource on core_publication_requests (resource_id, created_at);
create unique index core_publication_requests_open on core_publication_requests (resource_id) where state = 'requested';

create table core_publication_reviewers (
    tenant_id      text not null references core_tenants(id) on delete cascade,
    principal_type text not null check (principal_type in ('user', 'group')),
    principal_id   text not null,
    primary key (tenant_id, principal_type, principal_id)
);
