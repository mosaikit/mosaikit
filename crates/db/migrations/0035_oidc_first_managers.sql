-- The first Tenant Managers of a tenant whose roles are managed in Mosaikit (docs/architecture.md, OIDC).
--
-- A tenant created with a provider has no local Tenant Manager. With `roles_source = 'mosaikit'`, the
-- person whose username (claim `claim_username`) is in `first_manager_users`, or who is in a group
-- (claim `claim_groups`) listed in `first_manager_groups`, becomes Tenant Manager when the account is
-- created at the first sign-in. After that the Tenant Managers give the roles.

alter table core.tenant_oidc add column first_manager_users jsonb not null default '[]';
alter table core.tenant_oidc add column first_manager_groups jsonb not null default '[]';
