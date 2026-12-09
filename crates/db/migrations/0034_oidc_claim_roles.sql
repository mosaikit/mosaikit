-- A claim of its own for the roles of the identity provider (docs/architecture.md, OIDC).
--
-- `claim_roles` names the claim that holds the values compared with `manager_groups` and `user_groups`. A
-- name with dots walks into nested objects (`resource_access.my-client.roles`). Empty: the roles are read
-- from `claim_groups`, as before.

alter table core.tenant_oidc add column claim_roles text not null default '';
