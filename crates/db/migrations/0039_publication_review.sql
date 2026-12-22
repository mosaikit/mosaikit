-- Review of publications on the Home (generic kernel workflow). A request asks to publish an item (or, when a
-- published item changes, to confirm the change); a reviewer approves or refuses it. `core.public_items` stays
-- the source of "what is public"; this table is the history of the requests and decisions.
--
-- States: requested -> approved | refused | withdrawn.

create table core.publication_requests (
    id            uuid primary key,
    tenant_id     uuid not null references core.tenants(id) on delete cascade,
    resource_id   uuid not null references core.resources(id) on delete cascade,
    plugin_id     text not null,
    kind          text not null,
    title         text not null,
    requested_by  uuid references core.users(id) on delete set null,
    -- publish: the first publication; change: a published item was changed and waits for a new decision
    request_type  text not null default 'publish' check (request_type in ('publish', 'change')),
    state         text not null default 'requested' check (state in ('requested', 'approved', 'refused', 'withdrawn')),
    reason        text not null default '',
    decided_by    uuid references core.users(id) on delete set null,
    decided_at    timestamptz,
    created_at    timestamptz not null default now()
);
create index on core.publication_requests (tenant_id, state, created_at desc);
create index on core.publication_requests (resource_id, created_at desc);
-- one open request per item
create unique index publication_requests_open on core.publication_requests (resource_id) where state = 'requested';

-- Who holds the permission `review_publications` (besides the Tenant Managers, who always do).
create table core.publication_reviewers (
    tenant_id      uuid not null references core.tenants(id) on delete cascade,
    principal_type text not null check (principal_type in ('user', 'group')),
    principal_id   uuid not null,
    primary key (tenant_id, principal_type, principal_id)
);

-- Who reviews publications in a tenant: its Tenant Managers and the people and groups of `publication_reviewers`.
create function core.is_reviewer(p_user uuid, p_tenant uuid) returns boolean
language sql stable security definer set search_path = core, pg_temp as $$
    select p_user is not null and (
        exists (select 1 from core.memberships m
                where m.tenant_id = p_tenant and m.user_id = p_user and m.role = 'tenant_manager')
        or exists (select 1 from core.publication_reviewers r
                   where r.tenant_id = p_tenant
                     and ((r.principal_type = 'user' and r.principal_id = p_user)
                       or (r.principal_type = 'group' and r.principal_id in (
                              select gm.group_id from core.group_members gm where gm.user_id = p_user)))))
$$;
revoke all on function core.is_reviewer(uuid, uuid) from public;

-- Level of a person on a resource, as in 0036, plus: a reviewer reads (level 1) the item of an open request.
create or replace function core.level_for(p_user uuid, p_tenant uuid, p_rid uuid, p_ancestors uuid[]) returns int
language plpgsql stable security definer set search_path = core, pg_temp as $$
declare
    v_chain uuid[] := p_ancestors || p_rid;
    v_pub int := 0;
    v_user int := 0;
    v_rev int := 0;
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
    -- a reviewer reads (only) an item that waits for a decision, and what is inside it
    if exists (select 1 from core.publication_requests q
               where q.tenant_id = p_tenant and q.state = 'requested' and q.resource_id = any(v_chain))
       and core.is_reviewer(p_user, p_tenant) then
        v_rev := 1;
    end if;
    return greatest(v_user, v_pub, v_rev);
end $$;

-- Same for the set of what a person sees (the old function of 0036 plus the items waiting for a decision).
create or replace function core.levels_for(p_user uuid, p_tenant uuid) returns table (id uuid, level int)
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
