-- The first Tenant Managers of a tenant with a provider (see migrations/0035_oidc_first_managers.sql for PostgreSQL).

alter table core_tenant_oidc add column first_manager_users jsonb not null default '[]';
alter table core_tenant_oidc add column first_manager_groups jsonb not null default '[]';
