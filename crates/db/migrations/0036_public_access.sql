-- Public access: items published on the Home of a tenant are visible to everybody, also to people who are not
-- signed in (an anonymous context: a tenant and no user), read only. The Tenant Manager turns the whole thing
-- on and off with the tenant setting `public_access_enabled` (off by default): off, the items stay marked
-- but nobody outside the tenant sees them, and neither do its members.

create table core.public_items (
    resource_id   uuid primary key references core.resources(id) on delete cascade,
    tenant_id     uuid not null references core.tenants(id) on delete cascade,
    published_by  uuid references core.users(id) on delete set null,
    published_at  timestamptz not null default now()
);
create index on core.public_items (tenant_id);

-- The tenant lets anonymous people in: active and `public_access_enabled` set.
create function core.public_on(p_tenant uuid) returns boolean
language sql stable security definer set search_path = core, pg_temp as $$
    select coalesce((select t.settings ->> 'public_access_enabled' = 'true'
                     from core.tenants t where t.id = p_tenant and t.status = 'active' and not t.is_system), false)
$$;
revoke all on function core.public_on(uuid) from public;

-- Level of a person on a resource: 0 in the trash, otherwise the highest of ownership, shares and, when the
-- tenant allows it, the publication on the Home (read only: 1) of the item or of an ancestor. A person that is
-- not a member, or nobody (`p_user` null: the anonymous context), gets only the publication.
create or replace function core.level_for(p_user uuid, p_tenant uuid, p_rid uuid, p_ancestors uuid[]) returns int
language plpgsql stable security definer set search_path = core, pg_temp as $$
declare
    v_chain uuid[] := p_ancestors || p_rid;
    v_pub int := 0;
    v_user int := 0;
begin
    if exists (select 1 from core.resources where id = any(v_chain) and deleted_at is not null) then
        return 0;
    end if;
    if core.public_on(p_tenant)
       and exists (select 1 from core.public_items where resource_id = any(v_chain) and tenant_id = p_tenant) then
        v_pub := 1;
    end if;
    if p_user is null or not core.is_member(p_user, p_tenant) then
        return v_pub;
    end if;
    if exists (select 1 from core.resources where id = any(v_chain) and owner_id = p_user) then
        return 3;
    end if;
    v_user := coalesce((
        select max(g.level) from core.grants g
        where g.resource_id = any(v_chain)
          and ((g.principal_type = 'user' and g.principal_id = p_user)
            or (g.principal_type = 'group' and g.principal_id in (
                    select gm.group_id from core.group_members gm
                    join core.groups gr on gr.id = gm.group_id
                    where gm.user_id = p_user and gr.tenant_id = p_tenant)))
    ), 0);
    return greatest(v_user, v_pub);
end $$;

-- What a person sees in a tenant as a set (0015): the old function, for the members, becomes
-- `levels_for_members`; `levels_for` adds the items published on the Home (and their descendants), read only.
alter function core.levels_for(uuid, uuid) rename to levels_for_members;
create function core.levels_for(p_user uuid, p_tenant uuid) returns table (id uuid, level int)
language sql stable security definer set search_path = core, pg_temp as $$
    select x.id, max(x.level)::int
    from (
        select m.id, m.level from core.levels_for_members(p_user, p_tenant) m
        union all
        select r.id, 1
        from core.public_items pi
        join core.resources r on r.id = pi.resource_id or r.ancestors @> array[pi.resource_id]
        where core.public_on(p_tenant)
          and pi.tenant_id = p_tenant
          and r.tenant_id = p_tenant
          and r.deleted_at is null
          and (cardinality(r.ancestors) = 0
               or not exists (select 1 from core.resources a where a.id = any(r.ancestors) and a.deleted_at is not null))
    ) x
    group by x.id
$$;
revoke all on function core.levels_for(uuid, uuid) from public;
revoke all on function core.levels_for_members(uuid, uuid) from public;
