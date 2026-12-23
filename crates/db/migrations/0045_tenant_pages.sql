-- Pages a tenant composes with blocks (docs/architecture.md, "Pages of the tenant"): the sign-in page and the Home, per language,
-- with a draft that is previewed and a published version that visitors see.
create table core.tenant_pages (
    tenant_id    uuid not null references core.tenants(id) on delete cascade,
    page         text not null check (page in ('login', 'home')),
    lang         text not null default '',
    draft        jsonb,
    published    jsonb,
    updated_by   uuid references core.users(id) on delete set null,
    updated_at   timestamptz not null default now(),
    published_at timestamptz,
    primary key (tenant_id, page, lang)
);
