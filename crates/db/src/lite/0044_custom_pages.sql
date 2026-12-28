-- The Home is no longer composed by the tenant; a tenant adds pages of its own (`x-<name>`). What it had composed for the Home
-- becomes the page `x-welcome`, without the place of the catalog (see migrations/0046 for PostgreSQL).
alter table core_tenant_pages rename to core_tenant_pages_old;
create table core_tenant_pages (
    tenant_id    text not null references core_tenants(id) on delete cascade,
    page         text not null check (page in ('login', 'home') or (page like 'x-%' and length(page) between 3 and 42)),
    lang         text not null default '',
    draft        text,
    published    text,
    updated_by   text references core_users(id) on delete set null,
    updated_at   text not null default (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    published_at text,
    primary key (tenant_id, page, lang)
);
insert into core_tenant_pages (tenant_id, page, lang, draft, published, updated_by, updated_at, published_at)
select tenant_id,
       case when page = 'home' then 'x-welcome' else page end,
       lang,
       case when page = 'home' and draft is not null then
           json_set(json_set(draft, '$.blocks', json((select coalesce(json_group_array(json(b.value)), '[]') from json_each(draft, '$.blocks') b where json_extract(b.value, '$.type') <> 'slot'))),
                    '$.options.title', 'Welcome')
            else draft end,
       case when page = 'home' and published is not null then
           json_set(json_set(published, '$.blocks', json((select coalesce(json_group_array(json(b.value)), '[]') from json_each(published, '$.blocks') b where json_extract(b.value, '$.type') <> 'slot'))),
                    '$.options.title', 'Welcome')
            else published end,
       updated_by, updated_at, published_at
from core_tenant_pages_old;
drop table core_tenant_pages_old;
