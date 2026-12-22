-- A published folder covers what is inside it in one of two ways: `tree` (the folders below it too, default) or `level`
-- (only the items directly in it). What is added to it later is covered all the same.
alter table core.public_items add column scope text not null default 'tree' check (scope in ('tree', 'level'));

-- Level of a person on a resource (as in 0039), the publication read with the scope.
create or replace function core.level_for(p_user uuid, p_tenant uuid, p_rid uuid, p_ancestors uuid[]) returns int
language plpgsql stable security definer set search_path = core, pg_temp as $$
declare
    v_chain uuid[] := p_ancestors || p_rid;
    v_parent uuid := case when cardinality(p_ancestors) > 0 then p_ancestors[cardinality(p_ancestors)] end;
    v_pub int := 0;
    v_user int := 0;
    v_rev int := 0;
begin
    if exists (select 1 from core.resources where id = any(v_chain) and deleted_at is not null) then
        return 0;
    end if;
    if core.public_on(p_tenant)
       and exists (select 1 from core.public_items pi
                   where pi.tenant_id = p_tenant
                     and (pi.resource_id = p_rid
                          or (pi.scope = 'tree' and pi.resource_id = any(p_ancestors))
                          or (pi.scope = 'level' and pi.resource_id = v_parent))) then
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
    if exists (select 1 from core.publication_requests q
               where q.tenant_id = p_tenant and q.state = 'requested' and q.resource_id = any(v_chain))
       and core.is_reviewer(p_user, p_tenant) then
        v_rev := 1;
    end if;
    return greatest(v_user, v_pub, v_rev);
end $$;

create or replace function core.levels_for(p_user uuid, p_tenant uuid) returns table (id uuid, level int)
language sql stable security definer set search_path = core, pg_temp as $$
    select x.id, max(x.level)::int
    from (
        select m.id, m.level from core.levels_for_members(p_user, p_tenant) m
        union all
        select r.id, 1
        from core.public_items pi
        join core.resources r on r.id = pi.resource_id
                              or (pi.scope = 'tree' and r.ancestors @> array[pi.resource_id])
                              or (pi.scope = 'level' and r.parent_id = pi.resource_id)
        where core.public_on(p_tenant)
          and pi.tenant_id = p_tenant
          and r.tenant_id = p_tenant
          and r.deleted_at is null
          and (cardinality(r.ancestors) = 0
               or not exists (select 1 from core.resources a where a.id = any(r.ancestors) and a.deleted_at is not null))
        union all
        select r.id, 1
        from core.publication_requests q
        join core.resources r on r.id = q.resource_id or r.ancestors @> array[q.resource_id]
        where q.tenant_id = p_tenant
          and q.state = 'requested'
          and r.tenant_id = p_tenant
          and r.deleted_at is null
          and core.is_reviewer(p_user, p_tenant)
    ) x
    group by x.id
$$;

-- A request to publish keeps the scope the owner chose.
alter table core.publication_requests add column scope text not null default 'tree' check (scope in ('tree', 'level'));
