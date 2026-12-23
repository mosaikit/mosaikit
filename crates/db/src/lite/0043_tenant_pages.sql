-- Pages a tenant composes with blocks (see migrations/0045 for PostgreSQL).
create table core_tenant_pages (
    tenant_id    text not null references core_tenants(id) on delete cascade,
    page         text not null check (page in ('login', 'home')),
    lang         text not null default '',
    draft        text,
    published    text,
    updated_by   text references core_users(id) on delete set null,
    updated_at   text not null default (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    published_at text,
    primary key (tenant_id, page, lang)
);
