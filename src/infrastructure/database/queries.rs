//! Database queries implementation

use sqlx::Row;
use uuid::Uuid;

use super::Database;
use crate::domain::entities::*;
use crate::domain::services::password_service::{generate_secure_token, hash_password};
use crate::dto::request::*;

// ============================================
// TENANT QUERIES
// ============================================

impl Database {
    pub async fn list_tenants(&self, limit: i64, offset: i64) -> anyhow::Result<Vec<Tenant>> {
        let tenants = sqlx::query_as::<_, Tenant>(
            r#"
            SELECT * FROM tenants 
            WHERE deleted_at IS NULL 
            ORDER BY created_at DESC 
            LIMIT $1 OFFSET $2
            "#,
        )
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await?;

        Ok(tenants)
    }

    pub async fn count_tenants(&self) -> anyhow::Result<i64> {
        let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM tenants WHERE deleted_at IS NULL")
            .fetch_one(&self.pool)
            .await?;

        Ok(count.0)
    }

    pub async fn get_tenant_by_id(&self, id: Uuid) -> anyhow::Result<Option<Tenant>> {
        let tenant = sqlx::query_as::<_, Tenant>(
            "SELECT * FROM tenants WHERE id = $1 AND deleted_at IS NULL",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(tenant)
    }

    pub async fn get_tenant_by_slug(&self, slug: &str) -> anyhow::Result<Option<Tenant>> {
        let tenant = sqlx::query_as::<_, Tenant>(
            "SELECT * FROM tenants WHERE slug = $1 AND deleted_at IS NULL",
        )
        .bind(slug)
        .fetch_optional(&self.pool)
        .await?;

        Ok(tenant)
    }

    pub async fn create_tenant(&self, request: &CreateTenantRequest) -> anyhow::Result<Tenant> {
        let tenant = sqlx::query_as::<_, Tenant>(
            r#"
            INSERT INTO tenants (
                name, slug, display_name, description, logo_url, primary_color,
                settings, password_policy, mfa_enabled, mfa_required
            ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
            RETURNING *
            "#,
        )
        .bind(&request.name)
        .bind(&request.slug)
        .bind(&request.display_name)
        .bind(&request.description)
        .bind(&request.logo_url)
        .bind(&request.primary_color)
        .bind(request.settings.clone().unwrap_or(serde_json::json!({})))
        .bind(
            request
                .password_policy
                .clone()
                .unwrap_or(serde_json::json!({
                    "min_length": 8,
                    "require_uppercase": true,
                    "require_lowercase": true,
                    "require_number": true,
                    "require_special": false
                })),
        )
        .bind(request.mfa_enabled.unwrap_or(false))
        .bind(request.mfa_required.unwrap_or(false))
        .fetch_one(&self.pool)
        .await?;

        Ok(tenant)
    }

    pub async fn update_tenant(
        &self,
        id: Uuid,
        request: &UpdateTenantRequest,
    ) -> anyhow::Result<Option<Tenant>> {
        let tenant = sqlx::query_as::<_, Tenant>(
            r#"
            UPDATE tenants SET
                name = COALESCE($2, name),
                display_name = COALESCE($3, display_name),
                description = COALESCE($4, description),
                logo_url = COALESCE($5, logo_url),
                primary_color = COALESCE($6, primary_color),
                settings = COALESCE($7, settings),
                access_token_lifetime_seconds = COALESCE($8, access_token_lifetime_seconds),
                refresh_token_lifetime_seconds = COALESCE($9, refresh_token_lifetime_seconds),
                id_token_lifetime_seconds = COALESCE($10, id_token_lifetime_seconds),
                authorization_code_lifetime_seconds = COALESCE($11, authorization_code_lifetime_seconds),
                password_policy = COALESCE($12, password_policy),
                mfa_enabled = COALESCE($13, mfa_enabled),
                mfa_required = COALESCE($14, mfa_required)
            WHERE id = $1 AND deleted_at IS NULL
            RETURNING *
            "#,
        )
        .bind(id)
        .bind(&request.name)
        .bind(&request.display_name)
        .bind(&request.description)
        .bind(&request.logo_url)
        .bind(&request.primary_color)
        .bind(&request.settings)
        .bind(request.access_token_lifetime_seconds)
        .bind(request.refresh_token_lifetime_seconds)
        .bind(request.id_token_lifetime_seconds)
        .bind(request.authorization_code_lifetime_seconds)
        .bind(&request.password_policy)
        .bind(request.mfa_enabled)
        .bind(request.mfa_required)
        .fetch_optional(&self.pool)
        .await?;

        Ok(tenant)
    }

    pub async fn delete_tenant(&self, id: Uuid) -> anyhow::Result<()> {
        sqlx::query("UPDATE tenants SET deleted_at = NOW() WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await?;

        Ok(())
    }
}

// ============================================
// USER QUERIES
// ============================================

impl Database {
    pub async fn list_users(
        &self,
        tenant_id: Uuid,
        limit: i64,
        offset: i64,
    ) -> anyhow::Result<Vec<User>> {
        let users = sqlx::query_as::<_, User>(
            r#"
            SELECT * FROM users 
            WHERE tenant_id = $1 AND deleted_at IS NULL 
            ORDER BY created_at DESC 
            LIMIT $2 OFFSET $3
            "#,
        )
        .bind(tenant_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await?;

        Ok(users)
    }

    pub async fn count_users(&self, tenant_id: Uuid) -> anyhow::Result<i64> {
        let count: (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM users WHERE tenant_id = $1 AND deleted_at IS NULL",
        )
        .bind(tenant_id)
        .fetch_one(&self.pool)
        .await?;

        Ok(count.0)
    }

    /// Count all users across all tenants
    pub async fn count_all_users(&self) -> anyhow::Result<i64> {
        let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users WHERE deleted_at IS NULL")
            .fetch_one(&self.pool)
            .await?;

        Ok(count.0)
    }

    /// Count all active sessions across all tenants
    pub async fn count_active_sessions(&self) -> anyhow::Result<i64> {
        let count: (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM sessions WHERE is_active = true AND expires_at > NOW()",
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(count.0)
    }

    /// Count all OAuth clients across all tenants
    pub async fn count_all_clients(&self) -> anyhow::Result<i64> {
        let count: (i64,) =
            sqlx::query_as("SELECT COUNT(*) FROM oauth_clients WHERE deleted_at IS NULL")
                .fetch_one(&self.pool)
                .await?;

        Ok(count.0)
    }

    pub async fn get_user_by_id(
        &self,
        tenant_id: Uuid,
        user_id: Uuid,
    ) -> anyhow::Result<Option<User>> {
        let user = sqlx::query_as::<_, User>(
            "SELECT * FROM users WHERE id = $1 AND tenant_id = $2 AND deleted_at IS NULL",
        )
        .bind(user_id)
        .bind(tenant_id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(user)
    }

    pub async fn get_user_by_id_global(&self, user_id: Uuid) -> anyhow::Result<Option<User>> {
        let user =
            sqlx::query_as::<_, User>("SELECT * FROM users WHERE id = $1 AND deleted_at IS NULL")
                .bind(user_id)
                .fetch_optional(&self.pool)
                .await?;

        Ok(user)
    }

    pub async fn get_user_by_email(
        &self,
        tenant_id: Uuid,
        email: &str,
    ) -> anyhow::Result<Option<User>> {
        let user = sqlx::query_as::<_, User>(
            "SELECT * FROM users WHERE email = $1 AND tenant_id = $2 AND deleted_at IS NULL",
        )
        .bind(email)
        .bind(tenant_id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(user)
    }

    pub async fn get_user_by_username(
        &self,
        tenant_id: Uuid,
        username: &str,
    ) -> anyhow::Result<Option<User>> {
        let user = sqlx::query_as::<_, User>(
            "SELECT * FROM users WHERE username = $1 AND tenant_id = $2 AND deleted_at IS NULL",
        )
        .bind(username)
        .bind(tenant_id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(user)
    }

    pub async fn create_user(
        &self,
        tenant_id: Uuid,
        request: &CreateUserRequest,
    ) -> anyhow::Result<User> {
        let password_hash = match &request.password {
            Some(password) => Some(hash_password(password)?),
            None => None,
        };

        let status = request.status.as_deref().unwrap_or("pending_verification");

        let user = sqlx::query_as::<_, User>(
            r#"
            INSERT INTO users (
                tenant_id, username, email, password_hash, phone,
                first_name, last_name, display_name, avatar_url,
                locale, timezone, metadata, email_verified, phone_verified, status
            ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15::user_status)
            RETURNING *
            "#,
        )
        .bind(tenant_id)
        .bind(&request.username)
        .bind(&request.email)
        .bind(&password_hash)
        .bind(&request.phone)
        .bind(&request.first_name)
        .bind(&request.last_name)
        .bind(&request.display_name)
        .bind(&request.avatar_url)
        .bind(request.locale.as_deref().unwrap_or("en"))
        .bind(request.timezone.as_deref().unwrap_or("UTC"))
        .bind(request.metadata.clone().unwrap_or(serde_json::json!({})))
        .bind(request.email_verified.unwrap_or(false))
        .bind(request.phone_verified.unwrap_or(false))
        .bind(status)
        .fetch_one(&self.pool)
        .await?;

        Ok(user)
    }

    pub async fn update_user(
        &self,
        tenant_id: Uuid,
        user_id: Uuid,
        request: &UpdateUserRequest,
    ) -> anyhow::Result<Option<User>> {
        let password_hash = match &request.password {
            Some(password) => Some(hash_password(password)?),
            None => None,
        };

        let user = sqlx::query_as::<_, User>(
            r#"
            UPDATE users SET
                username = COALESCE($3, username),
                email = COALESCE($4, email),
                password_hash = COALESCE($5, password_hash),
                phone = COALESCE($6, phone),
                first_name = COALESCE($7, first_name),
                last_name = COALESCE($8, last_name),
                display_name = COALESCE($9, display_name),
                avatar_url = COALESCE($10, avatar_url),
                locale = COALESCE($11, locale),
                timezone = COALESCE($12, timezone),
                metadata = COALESCE($13, metadata),
                email_verified = COALESCE($14, email_verified),
                phone_verified = COALESCE($15, phone_verified),
                password_changed_at = CASE WHEN $5 IS NOT NULL THEN NOW() ELSE password_changed_at END
            WHERE id = $1 AND tenant_id = $2 AND deleted_at IS NULL
            RETURNING *
            "#,
        )
        .bind(user_id)
        .bind(tenant_id)
        .bind(&request.username)
        .bind(&request.email)
        .bind(&password_hash)
        .bind(&request.phone)
        .bind(&request.first_name)
        .bind(&request.last_name)
        .bind(&request.display_name)
        .bind(&request.avatar_url)
        .bind(&request.locale)
        .bind(&request.timezone)
        .bind(&request.metadata)
        .bind(request.email_verified)
        .bind(request.phone_verified)
        .fetch_optional(&self.pool)
        .await?;

        Ok(user)
    }

    pub async fn delete_user(&self, tenant_id: Uuid, user_id: Uuid) -> anyhow::Result<()> {
        sqlx::query("UPDATE users SET deleted_at = NOW() WHERE id = $1 AND tenant_id = $2")
            .bind(user_id)
            .bind(tenant_id)
            .execute(&self.pool)
            .await?;

        Ok(())
    }

    pub async fn authenticate_user(
        &self,
        tenant_id: &Uuid,
        username: &str,
        password: &str,
    ) -> anyhow::Result<Option<User>> {
        // Try to find user by username or email
        let user = sqlx::query_as::<_, User>(
            r#"
            SELECT * FROM users 
            WHERE tenant_id = $1 
            AND (username = $2 OR email = $2) 
            AND deleted_at IS NULL
            "#,
        )
        .bind(tenant_id)
        .bind(username)
        .fetch_optional(&self.pool)
        .await?;

        if let Some(user) = user
            && let Some(hash) = &user.password_hash
        {
            if crate::domain::services::password_service::verify_password(password, hash)? {
                // Update last login
                sqlx::query(
                        "UPDATE users SET last_login_at = NOW(), failed_login_attempts = 0 WHERE id = $1",
                    )
                    .bind(user.id)
                    .execute(&self.pool)
                    .await?;

                return Ok(Some(user));
            } else {
                // Increment failed attempts
                sqlx::query(
                        "UPDATE users SET failed_login_attempts = failed_login_attempts + 1 WHERE id = $1",
                    )
                    .bind(user.id)
                    .execute(&self.pool)
                    .await?;
            }
        }

        Ok(None)
    }

    // User roles
    pub async fn get_user_roles(
        &self,
        tenant_id: Uuid,
        user_id: Uuid,
    ) -> anyhow::Result<Vec<Role>> {
        let roles = sqlx::query_as::<_, Role>(
            r#"
            SELECT r.* FROM roles r
            INNER JOIN user_roles ur ON r.id = ur.role_id
            WHERE ur.user_id = $1 AND r.tenant_id = $2 AND r.deleted_at IS NULL
            "#,
        )
        .bind(user_id)
        .bind(tenant_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(roles)
    }

    pub async fn assign_role_to_user(
        &self,
        _tenant_id: Uuid,
        user_id: Uuid,
        role_id: Uuid,
    ) -> anyhow::Result<()> {
        sqlx::query(
            r#"
            INSERT INTO user_roles (user_id, role_id) 
            VALUES ($1, $2) 
            ON CONFLICT (user_id, role_id) DO NOTHING
            "#,
        )
        .bind(user_id)
        .bind(role_id)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn remove_role_from_user(
        &self,
        _tenant_id: Uuid,
        user_id: Uuid,
        role_id: Uuid,
    ) -> anyhow::Result<()> {
        sqlx::query("DELETE FROM user_roles WHERE user_id = $1 AND role_id = $2")
            .bind(user_id)
            .bind(role_id)
            .execute(&self.pool)
            .await?;

        Ok(())
    }

    // User groups
    pub async fn get_user_groups(
        &self,
        tenant_id: Uuid,
        user_id: Uuid,
    ) -> anyhow::Result<Vec<Group>> {
        let groups = sqlx::query_as::<_, Group>(
            r#"
            SELECT g.* FROM groups g
            INNER JOIN user_groups ug ON g.id = ug.group_id
            WHERE ug.user_id = $1 AND g.tenant_id = $2 AND g.deleted_at IS NULL
            "#,
        )
        .bind(user_id)
        .bind(tenant_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(groups)
    }

    pub async fn assign_group_to_user(
        &self,
        _tenant_id: Uuid,
        user_id: Uuid,
        group_id: Uuid,
    ) -> anyhow::Result<()> {
        sqlx::query(
            r#"
            INSERT INTO user_groups (user_id, group_id) 
            VALUES ($1, $2) 
            ON CONFLICT (user_id, group_id) DO NOTHING
            "#,
        )
        .bind(user_id)
        .bind(group_id)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn remove_group_from_user(
        &self,
        _tenant_id: Uuid,
        user_id: Uuid,
        group_id: Uuid,
    ) -> anyhow::Result<()> {
        sqlx::query("DELETE FROM user_groups WHERE user_id = $1 AND group_id = $2")
            .bind(user_id)
            .bind(group_id)
            .execute(&self.pool)
            .await?;

        Ok(())
    }
}

// ============================================
// ROLE QUERIES
// ============================================

impl Database {
    pub async fn list_roles(
        &self,
        tenant_id: Uuid,
        limit: i64,
        offset: i64,
    ) -> anyhow::Result<Vec<Role>> {
        let roles = sqlx::query_as::<_, Role>(
            r#"
            SELECT * FROM roles 
            WHERE tenant_id = $1 AND deleted_at IS NULL 
            ORDER BY name ASC 
            LIMIT $2 OFFSET $3
            "#,
        )
        .bind(tenant_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await?;

        Ok(roles)
    }

    pub async fn count_roles(&self, tenant_id: Uuid) -> anyhow::Result<i64> {
        let count: (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM roles WHERE tenant_id = $1 AND deleted_at IS NULL",
        )
        .bind(tenant_id)
        .fetch_one(&self.pool)
        .await?;

        Ok(count.0)
    }

    pub async fn get_role_by_id(
        &self,
        tenant_id: Uuid,
        role_id: Uuid,
    ) -> anyhow::Result<Option<Role>> {
        let role = sqlx::query_as::<_, Role>(
            "SELECT * FROM roles WHERE id = $1 AND tenant_id = $2 AND deleted_at IS NULL",
        )
        .bind(role_id)
        .bind(tenant_id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(role)
    }

    pub async fn create_role(
        &self,
        tenant_id: Uuid,
        request: &CreateRoleRequest,
    ) -> anyhow::Result<Role> {
        let role = sqlx::query_as::<_, Role>(
            r#"
            INSERT INTO roles (tenant_id, name, display_name, description, is_composite, metadata)
            VALUES ($1, $2, $3, $4, $5, $6)
            RETURNING *
            "#,
        )
        .bind(tenant_id)
        .bind(&request.name)
        .bind(&request.display_name)
        .bind(&request.description)
        .bind(request.is_composite.unwrap_or(false))
        .bind(request.metadata.clone().unwrap_or(serde_json::json!({})))
        .fetch_one(&self.pool)
        .await?;

        Ok(role)
    }

    pub async fn update_role(
        &self,
        tenant_id: Uuid,
        role_id: Uuid,
        request: &UpdateRoleRequest,
    ) -> anyhow::Result<Option<Role>> {
        let role = sqlx::query_as::<_, Role>(
            r#"
            UPDATE roles SET
                name = COALESCE($3, name),
                display_name = COALESCE($4, display_name),
                description = COALESCE($5, description),
                is_composite = COALESCE($6, is_composite),
                metadata = COALESCE($7, metadata)
            WHERE id = $1 AND tenant_id = $2 AND deleted_at IS NULL AND is_system = false
            RETURNING *
            "#,
        )
        .bind(role_id)
        .bind(tenant_id)
        .bind(&request.name)
        .bind(&request.display_name)
        .bind(&request.description)
        .bind(request.is_composite)
        .bind(&request.metadata)
        .fetch_optional(&self.pool)
        .await?;

        Ok(role)
    }

    pub async fn delete_role(&self, tenant_id: Uuid, role_id: Uuid) -> anyhow::Result<()> {
        sqlx::query(
            "UPDATE roles SET deleted_at = NOW() WHERE id = $1 AND tenant_id = $2 AND is_system = false",
        )
        .bind(role_id)
        .bind(tenant_id)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    // Role permissions
    pub async fn get_role_permissions(
        &self,
        tenant_id: Uuid,
        role_id: Uuid,
    ) -> anyhow::Result<Vec<Permission>> {
        let permissions = sqlx::query_as::<_, Permission>(
            r#"
            SELECT p.* FROM permissions p
            INNER JOIN role_permissions rp ON p.id = rp.permission_id
            WHERE rp.role_id = $1 AND p.tenant_id = $2 AND p.deleted_at IS NULL
            "#,
        )
        .bind(role_id)
        .bind(tenant_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(permissions)
    }

    pub async fn assign_permission_to_role(
        &self,
        _tenant_id: Uuid,
        role_id: Uuid,
        permission_id: Uuid,
    ) -> anyhow::Result<()> {
        sqlx::query(
            r#"
            INSERT INTO role_permissions (role_id, permission_id) 
            VALUES ($1, $2) 
            ON CONFLICT (role_id, permission_id) DO NOTHING
            "#,
        )
        .bind(role_id)
        .bind(permission_id)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn remove_permission_from_role(
        &self,
        _tenant_id: Uuid,
        role_id: Uuid,
        permission_id: Uuid,
    ) -> anyhow::Result<()> {
        sqlx::query("DELETE FROM role_permissions WHERE role_id = $1 AND permission_id = $2")
            .bind(role_id)
            .bind(permission_id)
            .execute(&self.pool)
            .await?;

        Ok(())
    }
}

// ============================================
// PERMISSION QUERIES
// ============================================

impl Database {
    pub async fn list_permissions(
        &self,
        tenant_id: Uuid,
        limit: i64,
        offset: i64,
    ) -> anyhow::Result<Vec<Permission>> {
        let permissions = sqlx::query_as::<_, Permission>(
            r#"
            SELECT * FROM permissions 
            WHERE tenant_id = $1 AND deleted_at IS NULL 
            ORDER BY resource, action ASC 
            LIMIT $2 OFFSET $3
            "#,
        )
        .bind(tenant_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await?;

        Ok(permissions)
    }

    pub async fn count_permissions(&self, tenant_id: Uuid) -> anyhow::Result<i64> {
        let count: (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM permissions WHERE tenant_id = $1 AND deleted_at IS NULL",
        )
        .bind(tenant_id)
        .fetch_one(&self.pool)
        .await?;

        Ok(count.0)
    }

    pub async fn get_permission_by_id(
        &self,
        tenant_id: Uuid,
        permission_id: Uuid,
    ) -> anyhow::Result<Option<Permission>> {
        let permission = sqlx::query_as::<_, Permission>(
            "SELECT * FROM permissions WHERE id = $1 AND tenant_id = $2 AND deleted_at IS NULL",
        )
        .bind(permission_id)
        .bind(tenant_id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(permission)
    }

    pub async fn create_permission(
        &self,
        tenant_id: Uuid,
        request: &CreatePermissionRequest,
    ) -> anyhow::Result<Permission> {
        let permission = sqlx::query_as::<_, Permission>(
            r#"
            INSERT INTO permissions (tenant_id, name, display_name, description, resource, action, conditions)
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            RETURNING *
            "#,
        )
        .bind(tenant_id)
        .bind(&request.name)
        .bind(&request.display_name)
        .bind(&request.description)
        .bind(&request.resource)
        .bind(&request.action)
        .bind(request.conditions.clone().unwrap_or(serde_json::json!({})))
        .fetch_one(&self.pool)
        .await?;

        Ok(permission)
    }

    pub async fn update_permission(
        &self,
        tenant_id: Uuid,
        permission_id: Uuid,
        request: &UpdatePermissionRequest,
    ) -> anyhow::Result<Option<Permission>> {
        let permission = sqlx::query_as::<_, Permission>(
            r#"
            UPDATE permissions SET
                name = COALESCE($3, name),
                display_name = COALESCE($4, display_name),
                description = COALESCE($5, description),
                resource = COALESCE($6, resource),
                action = COALESCE($7, action),
                conditions = COALESCE($8, conditions)
            WHERE id = $1 AND tenant_id = $2 AND deleted_at IS NULL
            RETURNING *
            "#,
        )
        .bind(permission_id)
        .bind(tenant_id)
        .bind(&request.name)
        .bind(&request.display_name)
        .bind(&request.description)
        .bind(&request.resource)
        .bind(&request.action)
        .bind(&request.conditions)
        .fetch_optional(&self.pool)
        .await?;

        Ok(permission)
    }

    pub async fn delete_permission(
        &self,
        tenant_id: Uuid,
        permission_id: Uuid,
    ) -> anyhow::Result<()> {
        sqlx::query("UPDATE permissions SET deleted_at = NOW() WHERE id = $1 AND tenant_id = $2")
            .bind(permission_id)
            .bind(tenant_id)
            .execute(&self.pool)
            .await?;

        Ok(())
    }
}

// ============================================
// GROUP QUERIES
// ============================================

impl Database {
    pub async fn list_groups(
        &self,
        tenant_id: Uuid,
        limit: i64,
        offset: i64,
    ) -> anyhow::Result<Vec<Group>> {
        let groups = sqlx::query_as::<_, Group>(
            r#"
            SELECT * FROM groups 
            WHERE tenant_id = $1 AND deleted_at IS NULL 
            ORDER BY path ASC 
            LIMIT $2 OFFSET $3
            "#,
        )
        .bind(tenant_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await?;

        Ok(groups)
    }

    pub async fn count_groups(&self, tenant_id: Uuid) -> anyhow::Result<i64> {
        let count: (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM groups WHERE tenant_id = $1 AND deleted_at IS NULL",
        )
        .bind(tenant_id)
        .fetch_one(&self.pool)
        .await?;

        Ok(count.0)
    }

    pub async fn get_group_by_id(
        &self,
        tenant_id: Uuid,
        group_id: Uuid,
    ) -> anyhow::Result<Option<Group>> {
        let group = sqlx::query_as::<_, Group>(
            "SELECT * FROM groups WHERE id = $1 AND tenant_id = $2 AND deleted_at IS NULL",
        )
        .bind(group_id)
        .bind(tenant_id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(group)
    }

    pub async fn create_group(
        &self,
        tenant_id: Uuid,
        request: &CreateGroupRequest,
    ) -> anyhow::Result<Group> {
        // Calculate path based on parent
        let path = if let Some(parent_id) = request.parent_id {
            let parent = self.get_group_by_id(tenant_id, parent_id).await?;
            match parent {
                Some(p) => format!("{}/{}", p.path, request.name),
                None => format!("/{}", request.name),
            }
        } else {
            format!("/{}", request.name)
        };

        let group = sqlx::query_as::<_, Group>(
            r#"
            INSERT INTO groups (tenant_id, parent_id, name, display_name, description, path, metadata)
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            RETURNING *
            "#,
        )
        .bind(tenant_id)
        .bind(request.parent_id)
        .bind(&request.name)
        .bind(&request.display_name)
        .bind(&request.description)
        .bind(&path)
        .bind(request.metadata.clone().unwrap_or(serde_json::json!({})))
        .fetch_one(&self.pool)
        .await?;

        Ok(group)
    }

    pub async fn update_group(
        &self,
        tenant_id: Uuid,
        group_id: Uuid,
        request: &UpdateGroupRequest,
    ) -> anyhow::Result<Option<Group>> {
        let group = sqlx::query_as::<_, Group>(
            r#"
            UPDATE groups SET
                name = COALESCE($3, name),
                display_name = COALESCE($4, display_name),
                description = COALESCE($5, description),
                metadata = COALESCE($6, metadata)
            WHERE id = $1 AND tenant_id = $2 AND deleted_at IS NULL
            RETURNING *
            "#,
        )
        .bind(group_id)
        .bind(tenant_id)
        .bind(&request.name)
        .bind(&request.display_name)
        .bind(&request.description)
        .bind(&request.metadata)
        .fetch_optional(&self.pool)
        .await?;

        Ok(group)
    }

    pub async fn delete_group(&self, tenant_id: Uuid, group_id: Uuid) -> anyhow::Result<()> {
        sqlx::query("UPDATE groups SET deleted_at = NOW() WHERE id = $1 AND tenant_id = $2")
            .bind(group_id)
            .bind(tenant_id)
            .execute(&self.pool)
            .await?;

        Ok(())
    }

    pub async fn get_group_members(
        &self,
        tenant_id: Uuid,
        group_id: Uuid,
        limit: i64,
        offset: i64,
    ) -> anyhow::Result<Vec<User>> {
        let users = sqlx::query_as::<_, User>(
            r#"
            SELECT u.* FROM users u
            INNER JOIN user_groups ug ON u.id = ug.user_id
            WHERE ug.group_id = $1 AND u.tenant_id = $2 AND u.deleted_at IS NULL
            ORDER BY u.username ASC
            LIMIT $3 OFFSET $4
            "#,
        )
        .bind(group_id)
        .bind(tenant_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await?;

        Ok(users)
    }

    pub async fn count_group_members(
        &self,
        tenant_id: Uuid,
        group_id: Uuid,
    ) -> anyhow::Result<i64> {
        let count: (i64,) = sqlx::query_as(
            r#"
            SELECT COUNT(*) FROM users u
            INNER JOIN user_groups ug ON u.id = ug.user_id
            WHERE ug.group_id = $1 AND u.tenant_id = $2 AND u.deleted_at IS NULL
            "#,
        )
        .bind(group_id)
        .bind(tenant_id)
        .fetch_one(&self.pool)
        .await?;

        Ok(count.0)
    }

    // Group roles
    pub async fn get_group_roles(
        &self,
        tenant_id: Uuid,
        group_id: Uuid,
    ) -> anyhow::Result<Vec<Role>> {
        let roles = sqlx::query_as::<_, Role>(
            r#"
            SELECT r.* FROM roles r
            INNER JOIN group_roles gr ON r.id = gr.role_id
            WHERE gr.group_id = $1 AND r.tenant_id = $2 AND r.deleted_at IS NULL
            "#,
        )
        .bind(group_id)
        .bind(tenant_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(roles)
    }

    pub async fn assign_role_to_group(
        &self,
        _tenant_id: Uuid,
        group_id: Uuid,
        role_id: Uuid,
    ) -> anyhow::Result<()> {
        sqlx::query(
            r#"
            INSERT INTO group_roles (group_id, role_id) 
            VALUES ($1, $2) 
            ON CONFLICT (group_id, role_id) DO NOTHING
            "#,
        )
        .bind(group_id)
        .bind(role_id)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn remove_role_from_group(
        &self,
        _tenant_id: Uuid,
        group_id: Uuid,
        role_id: Uuid,
    ) -> anyhow::Result<()> {
        sqlx::query("DELETE FROM group_roles WHERE group_id = $1 AND role_id = $2")
            .bind(group_id)
            .bind(role_id)
            .execute(&self.pool)
            .await?;

        Ok(())
    }
}

// ============================================
// OAUTH CLIENT QUERIES
// ============================================

impl Database {
    pub async fn list_oauth_clients(
        &self,
        tenant_id: Uuid,
        limit: i64,
        offset: i64,
    ) -> anyhow::Result<Vec<OAuthClient>> {
        let clients = sqlx::query_as::<_, OAuthClient>(
            r#"
            SELECT * FROM oauth_clients 
            WHERE tenant_id = $1 AND deleted_at IS NULL 
            ORDER BY name ASC 
            LIMIT $2 OFFSET $3
            "#,
        )
        .bind(tenant_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await?;

        Ok(clients)
    }

    /// Alias for list_oauth_clients for web UI consistency
    pub async fn list_clients(
        &self,
        tenant_id: Uuid,
        limit: i64,
        offset: i64,
    ) -> anyhow::Result<Vec<OAuthClient>> {
        self.list_oauth_clients(tenant_id, limit, offset).await
    }

    pub async fn count_oauth_clients(&self, tenant_id: Uuid) -> anyhow::Result<i64> {
        let count: (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM oauth_clients WHERE tenant_id = $1 AND deleted_at IS NULL",
        )
        .bind(tenant_id)
        .fetch_one(&self.pool)
        .await?;

        Ok(count.0)
    }

    pub async fn get_oauth_client_by_id(
        &self,
        tenant_id: Uuid,
        client_id: Uuid,
    ) -> anyhow::Result<Option<OAuthClient>> {
        let client = sqlx::query_as::<_, OAuthClient>(
            "SELECT * FROM oauth_clients WHERE id = $1 AND tenant_id = $2 AND deleted_at IS NULL",
        )
        .bind(client_id)
        .bind(tenant_id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(client)
    }

    pub async fn get_oauth_client_by_client_id(
        &self,
        client_id: &str,
    ) -> anyhow::Result<Option<OAuthClient>> {
        let client = sqlx::query_as::<_, OAuthClient>(
            "SELECT * FROM oauth_clients WHERE client_id = $1 AND deleted_at IS NULL",
        )
        .bind(client_id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(client)
    }

    pub async fn create_oauth_client(
        &self,
        tenant_id: Uuid,
        request: &CreateOAuthClientRequest,
    ) -> anyhow::Result<(OAuthClient, String)> {
        let client_secret = generate_secure_token(32);
        let secret_hash = if request.is_public.unwrap_or(false) {
            None
        } else {
            Some(hash_password(&client_secret)?)
        };

        let client = sqlx::query_as::<_, OAuthClient>(
            r#"
            INSERT INTO oauth_clients (
                tenant_id, client_id, client_secret_hash, name, description, logo_url,
                is_public, redirect_uris, allowed_scopes, default_scopes,
                require_pkce, access_token_lifetime_seconds, refresh_token_lifetime_seconds,
                require_consent, homepage_url, terms_url, privacy_url, metadata
            ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18)
            RETURNING *
            "#,
        )
        .bind(tenant_id)
        .bind(&request.client_id)
        .bind(&secret_hash)
        .bind(&request.name)
        .bind(&request.description)
        .bind(&request.logo_url)
        .bind(request.is_public.unwrap_or(false))
        .bind(&request.redirect_uris)
        .bind(request.allowed_scopes.clone().unwrap_or_else(|| vec!["openid".to_string(), "profile".to_string(), "email".to_string()]))
        .bind(request.default_scopes.clone().unwrap_or_else(|| vec!["openid".to_string()]))
        .bind(request.require_pkce.unwrap_or(true))
        .bind(request.access_token_lifetime_seconds)
        .bind(request.refresh_token_lifetime_seconds)
        .bind(request.require_consent.unwrap_or(true))
        .bind(&request.homepage_url)
        .bind(&request.terms_url)
        .bind(&request.privacy_url)
        .bind(request.metadata.clone().unwrap_or(serde_json::json!({})))
        .fetch_one(&self.pool)
        .await?;

        Ok((client, client_secret))
    }

    pub async fn update_oauth_client(
        &self,
        tenant_id: Uuid,
        client_id: Uuid,
        request: &UpdateOAuthClientRequest,
    ) -> anyhow::Result<Option<OAuthClient>> {
        let client = sqlx::query_as::<_, OAuthClient>(
            r#"
            UPDATE oauth_clients SET
                name = COALESCE($3, name),
                description = COALESCE($4, description),
                logo_url = COALESCE($5, logo_url),
                is_public = COALESCE($6, is_public),
                is_enabled = COALESCE($7, is_enabled),
                redirect_uris = COALESCE($8, redirect_uris),
                allowed_scopes = COALESCE($9, allowed_scopes),
                default_scopes = COALESCE($10, default_scopes),
                require_pkce = COALESCE($11, require_pkce),
                access_token_lifetime_seconds = COALESCE($12, access_token_lifetime_seconds),
                refresh_token_lifetime_seconds = COALESCE($13, refresh_token_lifetime_seconds),
                require_consent = COALESCE($14, require_consent),
                homepage_url = COALESCE($15, homepage_url),
                terms_url = COALESCE($16, terms_url),
                privacy_url = COALESCE($17, privacy_url),
                metadata = COALESCE($18, metadata)
            WHERE id = $1 AND tenant_id = $2 AND deleted_at IS NULL
            RETURNING *
            "#,
        )
        .bind(client_id)
        .bind(tenant_id)
        .bind(&request.name)
        .bind(&request.description)
        .bind(&request.logo_url)
        .bind(request.is_public)
        .bind(request.is_enabled)
        .bind(&request.redirect_uris)
        .bind(&request.allowed_scopes)
        .bind(&request.default_scopes)
        .bind(request.require_pkce)
        .bind(request.access_token_lifetime_seconds)
        .bind(request.refresh_token_lifetime_seconds)
        .bind(request.require_consent)
        .bind(&request.homepage_url)
        .bind(&request.terms_url)
        .bind(&request.privacy_url)
        .bind(&request.metadata)
        .fetch_optional(&self.pool)
        .await?;

        Ok(client)
    }

    pub async fn delete_oauth_client(
        &self,
        tenant_id: Uuid,
        client_id: Uuid,
    ) -> anyhow::Result<()> {
        sqlx::query("UPDATE oauth_clients SET deleted_at = NOW() WHERE id = $1 AND tenant_id = $2")
            .bind(client_id)
            .bind(tenant_id)
            .execute(&self.pool)
            .await?;

        Ok(())
    }

    pub async fn regenerate_oauth_client_secret(
        &self,
        tenant_id: Uuid,
        client_id: Uuid,
    ) -> anyhow::Result<Option<(OAuthClient, String)>> {
        let new_secret = generate_secure_token(32);
        let secret_hash = hash_password(&new_secret)?;

        let client = sqlx::query_as::<_, OAuthClient>(
            r#"
            UPDATE oauth_clients SET client_secret_hash = $3
            WHERE id = $1 AND tenant_id = $2 AND deleted_at IS NULL
            RETURNING *
            "#,
        )
        .bind(client_id)
        .bind(tenant_id)
        .bind(&secret_hash)
        .fetch_optional(&self.pool)
        .await?;

        Ok(client.map(|c| (c, new_secret)))
    }
}

// ============================================
// SESSION QUERIES
// ============================================

impl Database {
    pub async fn list_sessions(
        &self,
        tenant_id: Uuid,
        limit: i64,
        offset: i64,
    ) -> anyhow::Result<Vec<Session>> {
        let sessions = sqlx::query_as::<_, Session>(
            r#"
            SELECT * FROM sessions 
            WHERE tenant_id = $1 AND is_active = true AND expires_at > NOW()
            ORDER BY created_at DESC 
            LIMIT $2 OFFSET $3
            "#,
        )
        .bind(tenant_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await?;

        Ok(sessions)
    }

    pub async fn count_sessions(&self, tenant_id: Uuid) -> anyhow::Result<i64> {
        let count: (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM sessions WHERE tenant_id = $1 AND is_active = true AND expires_at > NOW()",
        )
        .bind(tenant_id)
        .fetch_one(&self.pool)
        .await?;

        Ok(count.0)
    }

    pub async fn get_user_sessions(
        &self,
        tenant_id: Uuid,
        user_id: Uuid,
        limit: i64,
        offset: i64,
    ) -> anyhow::Result<Vec<Session>> {
        let sessions = sqlx::query_as::<_, Session>(
            r#"
            SELECT * FROM sessions 
            WHERE tenant_id = $1 AND user_id = $2 AND is_active = true AND expires_at > NOW()
            ORDER BY created_at DESC 
            LIMIT $3 OFFSET $4
            "#,
        )
        .bind(tenant_id)
        .bind(user_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await?;

        Ok(sessions)
    }

    pub async fn count_user_sessions(&self, tenant_id: Uuid, user_id: Uuid) -> anyhow::Result<i64> {
        let count: (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM sessions WHERE tenant_id = $1 AND user_id = $2 AND is_active = true AND expires_at > NOW()",
        )
        .bind(tenant_id)
        .bind(user_id)
        .fetch_one(&self.pool)
        .await?;

        Ok(count.0)
    }

    pub async fn revoke_session(&self, tenant_id: Uuid, session_id: Uuid) -> anyhow::Result<()> {
        sqlx::query(
            "UPDATE sessions SET is_active = false, ended_at = NOW() WHERE id = $1 AND tenant_id = $2",
        )
        .bind(session_id)
        .bind(tenant_id)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn revoke_user_sessions(&self, tenant_id: Uuid, user_id: Uuid) -> anyhow::Result<()> {
        sqlx::query(
            "UPDATE sessions SET is_active = false, ended_at = NOW() WHERE user_id = $1 AND tenant_id = $2",
        )
        .bind(user_id)
        .bind(tenant_id)
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}

// ============================================
// AUDIT LOG QUERIES
// ============================================

impl Database {
    pub async fn list_audit_logs(
        &self,
        tenant_id: Uuid,
        action: Option<&str>,
        resource_type: Option<&str>,
        actor_id: Option<Uuid>,
        limit: i64,
        offset: i64,
    ) -> anyhow::Result<Vec<AuditLog>> {
        let logs = sqlx::query_as::<_, AuditLog>(
            r#"
            SELECT * FROM audit_logs 
            WHERE tenant_id = $1
            AND ($2::text IS NULL OR action::text = $2)
            AND ($3::text IS NULL OR resource_type = $3)
            AND ($4::uuid IS NULL OR actor_id = $4)
            ORDER BY created_at DESC 
            LIMIT $5 OFFSET $6
            "#,
        )
        .bind(tenant_id)
        .bind(action)
        .bind(resource_type)
        .bind(actor_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await?;

        Ok(logs)
    }

    pub async fn count_audit_logs(
        &self,
        tenant_id: Uuid,
        action: Option<&str>,
        resource_type: Option<&str>,
        actor_id: Option<Uuid>,
    ) -> anyhow::Result<i64> {
        let count: (i64,) = sqlx::query_as(
            r#"
            SELECT COUNT(*) FROM audit_logs 
            WHERE tenant_id = $1
            AND ($2::text IS NULL OR action::text = $2)
            AND ($3::text IS NULL OR resource_type = $3)
            AND ($4::uuid IS NULL OR actor_id = $4)
            "#,
        )
        .bind(tenant_id)
        .bind(action)
        .bind(resource_type)
        .bind(actor_id)
        .fetch_one(&self.pool)
        .await?;

        Ok(count.0)
    }

    pub async fn get_audit_log(
        &self,
        tenant_id: Uuid,
        log_id: Uuid,
    ) -> anyhow::Result<Option<AuditLog>> {
        let log = sqlx::query_as::<_, AuditLog>(
            "SELECT * FROM audit_logs WHERE id = $1 AND tenant_id = $2",
        )
        .bind(log_id)
        .bind(tenant_id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(log)
    }
}

// ============================================
// JWT KEY QUERIES
// ============================================

impl Database {
    pub async fn list_jwt_keys(&self, tenant_id: Uuid) -> anyhow::Result<Vec<JwtKey>> {
        let keys = sqlx::query_as::<_, JwtKey>(
            r#"
            SELECT * FROM jwt_keys 
            WHERE tenant_id = $1 AND is_active = true
            ORDER BY created_at DESC
            "#,
        )
        .bind(tenant_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(keys)
    }

    pub async fn rotate_jwt_keys(&self, tenant_id: Uuid) -> anyhow::Result<JwtKey> {
        // Mark current key as not current
        sqlx::query(
            "UPDATE jwt_keys SET is_current = false WHERE tenant_id = $1 AND is_current = true",
        )
        .bind(tenant_id)
        .execute(&self.pool)
        .await?;

        // Generate new key pair
        let kid = format!("key-{}", Uuid::new_v4());

        // Generate a secure random key for HS256 signing
        // Note: For production with RS256, use proper RSA key generation with openssl or ring crate
        use rand::RngCore;
        let mut key_bytes = [0u8; 64];
        rand::rng().fill_bytes(&mut key_bytes);
        let secret_key =
            base64::Engine::encode(&base64::engine::general_purpose::URL_SAFE_NO_PAD, key_bytes);

        let key = sqlx::query_as::<_, JwtKey>(
            r#"
            INSERT INTO jwt_keys (tenant_id, kid, algorithm, private_key, public_key, is_active, is_current)
            VALUES ($1, $2, 'HS256', $3, $3, true, true)
            RETURNING *
            "#,
        )
        .bind(tenant_id)
        .bind(&kid)
        .bind(&secret_key)
        .fetch_one(&self.pool)
        .await?;

        Ok(key)
    }
}

// ============================================
// AUTHORIZATION CODE QUERIES
// ============================================

/// Authorization code data
pub struct AuthorizationCodeData {
    pub user_id: Uuid,
    pub tenant_id: Uuid,
    pub client_id: Uuid,
    pub scopes: Vec<String>,
    pub code_challenge: Option<String>,
    pub code_challenge_method: Option<String>,
    pub nonce: Option<String>,
}

/// Refresh token data
pub struct RefreshTokenData {
    pub user_id: Uuid,
    pub tenant_id: Uuid,
    pub client_id: Uuid,
    pub scopes: Vec<String>,
}

impl Database {
    pub async fn validate_authorization_code(
        &self,
        code: &str,
        redirect_uri: &str,
    ) -> anyhow::Result<Option<AuthorizationCodeData>> {
        use sha2::{Digest, Sha256};
        let code_hash = hex::encode(Sha256::digest(code.as_bytes()));

        let row = sqlx::query(
            r#"
            SELECT user_id, tenant_id, client_id, scopes, code_challenge, code_challenge_method, nonce
            FROM authorization_codes
            WHERE code_hash = $1 AND redirect_uri = $2 AND expires_at > NOW() AND used_at IS NULL
            "#,
        )
        .bind(&code_hash)
        .bind(redirect_uri)
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(|r| AuthorizationCodeData {
            user_id: r.get("user_id"),
            tenant_id: r.get("tenant_id"),
            client_id: r.get("client_id"),
            scopes: r.get("scopes"),
            code_challenge: r.get("code_challenge"),
            code_challenge_method: r.get("code_challenge_method"),
            nonce: r.get("nonce"),
        }))
    }

    pub async fn mark_authorization_code_used(&self, code: &str) -> anyhow::Result<()> {
        use sha2::{Digest, Sha256};
        let code_hash = hex::encode(Sha256::digest(code.as_bytes()));

        sqlx::query("UPDATE authorization_codes SET used_at = NOW() WHERE code_hash = $1")
            .bind(&code_hash)
            .execute(&self.pool)
            .await?;

        Ok(())
    }

    pub async fn validate_refresh_token(
        &self,
        token: &str,
    ) -> anyhow::Result<Option<RefreshTokenData>> {
        use sha2::{Digest, Sha256};
        let token_hash = hex::encode(Sha256::digest(token.as_bytes()));

        let row = sqlx::query(
            r#"
            SELECT user_id, tenant_id, client_id, scopes
            FROM refresh_tokens
            WHERE token_hash = $1 AND expires_at > NOW() AND revoked_at IS NULL
            "#,
        )
        .bind(&token_hash)
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(|r| RefreshTokenData {
            user_id: r.get("user_id"),
            tenant_id: r.get("tenant_id"),
            client_id: r.get("client_id"),
            scopes: r.get("scopes"),
        }))
    }

    pub async fn store_refresh_token(
        &self,
        user_id: &Uuid,
        tenant_id: &Uuid,
        client_id: &str,
        token: &str,
        scopes: &str,
    ) -> anyhow::Result<()> {
        use sha2::{Digest, Sha256};
        let token_hash = hex::encode(Sha256::digest(token.as_bytes()));
        let family_id = Uuid::new_v4();
        let scopes_vec: Vec<&str> = scopes.split_whitespace().collect();

        // Get client UUID
        let client = self.get_oauth_client_by_client_id(client_id).await?;
        let client_uuid = client.map(|c| c.id).unwrap_or(Uuid::nil());

        sqlx::query(
            r#"
            INSERT INTO refresh_tokens (token_hash, user_id, tenant_id, client_id, scopes, family_id, expires_at)
            VALUES ($1, $2, $3, $4, $5, $6, NOW() + INTERVAL '1 day')
            "#,
        )
        .bind(&token_hash)
        .bind(user_id)
        .bind(tenant_id)
        .bind(client_uuid)
        .bind(&scopes_vec)
        .bind(family_id)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn revoke_token(&self, token: &str) -> anyhow::Result<()> {
        use sha2::{Digest, Sha256};
        let token_hash = hex::encode(Sha256::digest(token.as_bytes()));

        sqlx::query("UPDATE refresh_tokens SET revoked_at = NOW() WHERE token_hash = $1")
            .bind(&token_hash)
            .execute(&self.pool)
            .await?;

        Ok(())
    }
}

// ============================================
// LICENSE QUERIES
// ============================================

impl Database {
    pub async fn get_license_by_tenant(&self, tenant_id: Uuid) -> anyhow::Result<Option<License>> {
        let license = sqlx::query_as::<_, License>("SELECT * FROM licenses WHERE tenant_id = $1")
            .bind(tenant_id)
            .fetch_optional(&self.pool)
            .await?;

        Ok(license)
    }

    pub async fn create_license(
        &self,
        tenant_id: Uuid,
        license_key: &str,
        tier: LicenseTier,
        max_users: i32,
        max_groups: i32,
        max_oauth_clients: i32,
        max_identity_providers: i32,
        features: serde_json::Value,
        valid_until: Option<chrono::DateTime<chrono::Utc>>,
        is_founder: bool,
        founder_secret_hash: Option<&str>,
    ) -> anyhow::Result<License> {
        let license = sqlx::query_as::<_, License>(
            r#"
            INSERT INTO licenses (
                tenant_id, license_key, tier, max_users, max_groups,
                max_oauth_clients, max_identity_providers, features,
                valid_until, is_founder, founder_secret_hash
            ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
            ON CONFLICT (tenant_id) DO UPDATE SET
                license_key = EXCLUDED.license_key,
                tier = EXCLUDED.tier,
                max_users = EXCLUDED.max_users,
                max_groups = EXCLUDED.max_groups,
                max_oauth_clients = EXCLUDED.max_oauth_clients,
                max_identity_providers = EXCLUDED.max_identity_providers,
                features = EXCLUDED.features,
                valid_until = EXCLUDED.valid_until,
                is_founder = EXCLUDED.is_founder,
                founder_secret_hash = EXCLUDED.founder_secret_hash,
                updated_at = NOW()
            RETURNING *
            "#,
        )
        .bind(tenant_id)
        .bind(license_key)
        .bind(tier)
        .bind(max_users)
        .bind(max_groups)
        .bind(max_oauth_clients)
        .bind(max_identity_providers)
        .bind(features)
        .bind(valid_until)
        .bind(is_founder)
        .bind(founder_secret_hash)
        .fetch_one(&self.pool)
        .await?;

        Ok(license)
    }

    pub async fn update_license_status(
        &self,
        license_id: Uuid,
        status: LicenseStatus,
    ) -> anyhow::Result<()> {
        sqlx::query("UPDATE licenses SET status = $2, updated_at = NOW() WHERE id = $1")
            .bind(license_id)
            .bind(status)
            .execute(&self.pool)
            .await?;

        Ok(())
    }
}

// ============================================
// IDENTITY PROVIDER QUERIES
// ============================================

impl Database {
    pub async fn get_identity_providers(
        &self,
        tenant_id: Uuid,
        status: Option<IdpStatus>,
    ) -> anyhow::Result<Vec<IdentityProvider>> {
        let providers = sqlx::query_as::<_, IdentityProvider>(
            r#"
            SELECT * FROM identity_providers 
            WHERE tenant_id = $1 
            AND deleted_at IS NULL
            AND ($2::idp_status IS NULL OR status = $2)
            ORDER BY priority DESC, name ASC
            "#,
        )
        .bind(tenant_id)
        .bind(status)
        .fetch_all(&self.pool)
        .await?;

        Ok(providers)
    }

    /// Alias for web UI consistency - list all identity providers for a tenant
    pub async fn list_identity_providers(
        &self,
        tenant_id: Uuid,
    ) -> anyhow::Result<Vec<IdentityProvider>> {
        self.get_identity_providers(tenant_id, None).await
    }

    pub async fn get_identity_provider_by_id(
        &self,
        provider_id: Uuid,
    ) -> anyhow::Result<Option<IdentityProvider>> {
        let provider = sqlx::query_as::<_, IdentityProvider>(
            "SELECT * FROM identity_providers WHERE id = $1 AND deleted_at IS NULL",
        )
        .bind(provider_id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(provider)
    }

    pub async fn create_identity_provider(
        &self,
        tenant_id: Uuid,
        request: &CreateIdentityProviderRequest,
    ) -> anyhow::Result<IdentityProvider> {
        let provider = sqlx::query_as::<_, IdentityProvider>(
            r#"
            INSERT INTO identity_providers (
                tenant_id, name, display_name, description, provider_type, status,
                provider_id, logo_url, client_id, client_secret_encrypted,
                authorization_url, token_url, userinfo_url, jwks_url, scopes,
                saml_entity_id, saml_sso_url, saml_slo_url, saml_certificate,
                saml_signing_certificate, saml_name_id_format, attribute_mapping,
                auto_create_users, update_user_on_login, sync_groups, default_roles, priority
            ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18, $19, $20, $21, $22, $23, $24, $25, $26, $27)
            RETURNING *
            "#,
        )
        .bind(tenant_id)
        .bind(&request.name)
        .bind(&request.display_name)
        .bind(&request.description)
        .bind(&request.provider_type)
        .bind(IdpStatus::Inactive) // Start inactive
        .bind(&request.provider_id)
        .bind(&request.logo_url)
        .bind(&request.client_id)
        .bind(&request.client_secret_encrypted)
        .bind(&request.authorization_url)
        .bind(&request.token_url)
        .bind(&request.userinfo_url)
        .bind(&request.jwks_url)
        .bind(&request.scopes)
        .bind(&request.saml_entity_id)
        .bind(&request.saml_sso_url)
        .bind(&request.saml_slo_url)
        .bind(&request.saml_certificate)
        .bind(&request.saml_signing_certificate)
        .bind(&request.saml_name_id_format)
        .bind(request.attribute_mapping.clone().unwrap_or(serde_json::json!({})))
        .bind(request.auto_create_users.unwrap_or(true))
        .bind(request.update_user_on_login.unwrap_or(true))
        .bind(request.sync_groups.unwrap_or(false))
        .bind(&request.default_roles)
        .bind(request.priority.unwrap_or(0))
        .fetch_one(&self.pool)
        .await?;

        Ok(provider)
    }

    pub async fn get_group_login_restrictions(
        &self,
        group_id: Uuid,
    ) -> anyhow::Result<Option<GroupLoginRestriction>> {
        let restriction = sqlx::query_as::<_, GroupLoginRestriction>(
            "SELECT * FROM group_login_restrictions WHERE group_id = $1",
        )
        .bind(group_id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(restriction)
    }

    pub async fn get_federated_identity(
        &self,
        tenant_id: Uuid,
        provider_id: Uuid,
        external_id: &str,
    ) -> anyhow::Result<Option<FederatedIdentity>> {
        let identity = sqlx::query_as::<_, FederatedIdentity>(
            r#"
            SELECT * FROM federated_identities 
            WHERE tenant_id = $1 AND identity_provider_id = $2 AND external_id = $3
            "#,
        )
        .bind(tenant_id)
        .bind(provider_id)
        .bind(external_id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(identity)
    }

    pub async fn create_federated_identity(
        &self,
        user_id: Uuid,
        tenant_id: Uuid,
        provider_id: Uuid,
        external_id: &str,
        external_username: Option<&str>,
        external_email: Option<&str>,
        profile_data: serde_json::Value,
    ) -> anyhow::Result<FederatedIdentity> {
        let identity = sqlx::query_as::<_, FederatedIdentity>(
            r#"
            INSERT INTO federated_identities (
                user_id, tenant_id, identity_provider_id, external_id,
                external_username, external_email, profile_data
            ) VALUES ($1, $2, $3, $4, $5, $6, $7)
            RETURNING *
            "#,
        )
        .bind(user_id)
        .bind(tenant_id)
        .bind(provider_id)
        .bind(external_id)
        .bind(external_username)
        .bind(external_email)
        .bind(profile_data)
        .fetch_one(&self.pool)
        .await?;

        Ok(identity)
    }

    pub async fn update_federated_identity_login(&self, id: Uuid) -> anyhow::Result<()> {
        sqlx::query("UPDATE federated_identities SET last_login_at = NOW() WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await?;

        Ok(())
    }

    pub async fn get_role_by_name(
        &self,
        tenant_id: Uuid,
        name: &str,
    ) -> anyhow::Result<Option<Role>> {
        let role = sqlx::query_as::<_, Role>(
            "SELECT * FROM roles WHERE tenant_id = $1 AND name = $2 AND deleted_at IS NULL",
        )
        .bind(tenant_id)
        .bind(name)
        .fetch_optional(&self.pool)
        .await?;

        Ok(role)
    }
}

// ============================================
// GLOBAL SESSION QUERIES
// ============================================

impl Database {
    pub async fn create_global_session(
        &self,
        user_id: Uuid,
        tenant_id: Uuid,
        session_token: &str,
        origin_domain: &str,
        allowed_domains: Vec<String>,
        user_agent: Option<&str>,
        ip_address: Option<&str>,
        lifetime_hours: i32,
    ) -> anyhow::Result<GlobalSession> {
        use sha2::{Digest, Sha256};
        let token_hash = hex::encode(Sha256::digest(session_token.as_bytes()));

        let session = sqlx::query_as::<_, GlobalSession>(
            r#"
            INSERT INTO global_sessions (
                session_token_hash, user_id, tenant_id, user_agent, ip_address,
                allowed_domains, origin_domain, expires_at
            ) VALUES ($1, $2, $3, $4, $5::inet, $6, $7, NOW() + ($8 || ' hours')::interval)
            RETURNING *
            "#,
        )
        .bind(&token_hash)
        .bind(user_id)
        .bind(tenant_id)
        .bind(user_agent)
        .bind(ip_address)
        .bind(&allowed_domains)
        .bind(origin_domain)
        .bind(lifetime_hours.to_string())
        .fetch_one(&self.pool)
        .await?;

        Ok(session)
    }

    pub async fn get_global_session_by_token(
        &self,
        token: &str,
    ) -> anyhow::Result<Option<GlobalSession>> {
        use sha2::{Digest, Sha256};
        let token_hash = hex::encode(Sha256::digest(token.as_bytes()));

        let session = sqlx::query_as::<_, GlobalSession>(
            r#"
            SELECT * FROM global_sessions 
            WHERE session_token_hash = $1 AND is_active = true AND expires_at > NOW()
            "#,
        )
        .bind(&token_hash)
        .fetch_optional(&self.pool)
        .await?;

        Ok(session)
    }

    pub async fn get_global_session_by_id(
        &self,
        id: Uuid,
    ) -> anyhow::Result<Option<GlobalSession>> {
        let session =
            sqlx::query_as::<_, GlobalSession>("SELECT * FROM global_sessions WHERE id = $1")
                .bind(id)
                .fetch_optional(&self.pool)
                .await?;

        Ok(session)
    }

    pub async fn update_session_activity(&self, session_id: Uuid) -> anyhow::Result<()> {
        sqlx::query("UPDATE global_sessions SET last_activity_at = NOW() WHERE id = $1")
            .bind(session_id)
            .execute(&self.pool)
            .await?;

        Ok(())
    }

    pub async fn update_session_mfa(
        &self,
        session_id: Uuid,
        mfa_method: MfaType,
    ) -> anyhow::Result<()> {
        sqlx::query(
            "UPDATE global_sessions SET mfa_verified = true, mfa_verified_at = NOW(), mfa_method = $2 WHERE id = $1"
        )
        .bind(session_id)
        .bind(mfa_method)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn end_global_session(&self, token: &str) -> anyhow::Result<()> {
        use sha2::{Digest, Sha256};
        let token_hash = hex::encode(Sha256::digest(token.as_bytes()));

        sqlx::query("UPDATE global_sessions SET is_active = false, ended_at = NOW() WHERE session_token_hash = $1")
            .bind(&token_hash)
            .execute(&self.pool)
            .await?;

        Ok(())
    }

    pub async fn end_user_global_sessions(&self, user_id: Uuid) -> anyhow::Result<()> {
        sqlx::query("UPDATE global_sessions SET is_active = false, ended_at = NOW() WHERE user_id = $1 AND is_active = true")
            .bind(user_id)
            .execute(&self.pool)
            .await?;

        Ok(())
    }

    pub async fn get_user_global_sessions(
        &self,
        user_id: Uuid,
    ) -> anyhow::Result<Vec<GlobalSession>> {
        let sessions = sqlx::query_as::<_, GlobalSession>(
            r#"
            SELECT * FROM global_sessions 
            WHERE user_id = $1 AND is_active = true AND expires_at > NOW()
            ORDER BY created_at DESC
            "#,
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(sessions)
    }

    pub async fn create_domain_session_token(
        &self,
        global_session_id: Uuid,
        token: &str,
        target_domain: &str,
        validity_seconds: i32,
    ) -> anyhow::Result<DomainSessionToken> {
        use sha2::{Digest, Sha256};
        let token_hash = hex::encode(Sha256::digest(token.as_bytes()));

        let domain_token = sqlx::query_as::<_, DomainSessionToken>(
            r#"
            INSERT INTO domain_session_tokens (global_session_id, token_hash, target_domain, expires_at)
            VALUES ($1, $2, $3, NOW() + ($4 || ' seconds')::interval)
            RETURNING *
            "#
        )
        .bind(global_session_id)
        .bind(&token_hash)
        .bind(target_domain)
        .bind(validity_seconds.to_string())
        .fetch_one(&self.pool)
        .await?;

        Ok(domain_token)
    }

    pub async fn get_domain_session_token(
        &self,
        token: &str,
    ) -> anyhow::Result<Option<DomainSessionToken>> {
        use sha2::{Digest, Sha256};
        let token_hash = hex::encode(Sha256::digest(token.as_bytes()));

        let domain_token = sqlx::query_as::<_, DomainSessionToken>(
            "SELECT * FROM domain_session_tokens WHERE token_hash = $1",
        )
        .bind(&token_hash)
        .fetch_optional(&self.pool)
        .await?;

        Ok(domain_token)
    }

    pub async fn mark_domain_token_used(&self, id: Uuid) -> anyhow::Result<()> {
        sqlx::query("UPDATE domain_session_tokens SET used_at = NOW() WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await?;

        Ok(())
    }
}

// ============================================
// TOTP QUERIES
// ============================================

impl Database {
    pub async fn get_totp_secret(&self, user_id: Uuid) -> anyhow::Result<Option<TotpSecret>> {
        let secret = sqlx::query_as::<_, TotpSecret>(
            "SELECT * FROM totp_secrets WHERE user_id = $1 AND is_active = true",
        )
        .bind(user_id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(secret)
    }

    pub async fn create_totp_secret(
        &self,
        user_id: Uuid,
        tenant_id: Uuid,
        secret_encrypted: &str,
        backup_codes_hashed: Vec<String>,
    ) -> anyhow::Result<TotpSecret> {
        let secret = sqlx::query_as::<_, TotpSecret>(
            r#"
            INSERT INTO totp_secrets (user_id, tenant_id, secret_encrypted, backup_codes_hashed)
            VALUES ($1, $2, $3, $4)
            ON CONFLICT (user_id) DO UPDATE SET
                secret_encrypted = EXCLUDED.secret_encrypted,
                backup_codes_hashed = EXCLUDED.backup_codes_hashed,
                is_verified = false,
                verified_at = NULL,
                backup_codes_used = 0,
                updated_at = NOW()
            RETURNING *
            "#,
        )
        .bind(user_id)
        .bind(tenant_id)
        .bind(secret_encrypted)
        .bind(&backup_codes_hashed)
        .fetch_one(&self.pool)
        .await?;

        Ok(secret)
    }

    pub async fn verify_totp_secret(&self, user_id: Uuid) -> anyhow::Result<()> {
        sqlx::query(
            "UPDATE totp_secrets SET is_verified = true, verified_at = NOW() WHERE user_id = $1",
        )
        .bind(user_id)
        .execute(&self.pool)
        .await?;

        // Also update user's mfa_enabled flag
        sqlx::query("UPDATE users SET mfa_enabled = true, mfa_type = 'totp' WHERE id = $1")
            .bind(user_id)
            .execute(&self.pool)
            .await?;

        Ok(())
    }

    pub async fn increment_backup_codes_used(&self, user_id: Uuid) -> anyhow::Result<()> {
        sqlx::query(
            "UPDATE totp_secrets SET backup_codes_used = backup_codes_used + 1 WHERE user_id = $1",
        )
        .bind(user_id)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn delete_totp_secret(&self, user_id: Uuid) -> anyhow::Result<()> {
        sqlx::query("UPDATE totp_secrets SET is_active = false WHERE user_id = $1")
            .bind(user_id)
            .execute(&self.pool)
            .await?;

        sqlx::query("UPDATE users SET mfa_enabled = false, mfa_type = NULL WHERE id = $1")
            .bind(user_id)
            .execute(&self.pool)
            .await?;

        Ok(())
    }
}

// ============================================
// ABAC POLICY QUERIES
// ============================================

impl Database {
    /// List all policies for a tenant
    pub async fn list_policies(
        &self,
        tenant_id: Uuid,
        limit: i64,
        offset: i64,
    ) -> anyhow::Result<Vec<AbacPolicy>> {
        let policies = sqlx::query_as::<_, AbacPolicy>(
            r#"
            SELECT * FROM abac_policies 
            WHERE tenant_id = $1 
            AND deleted_at IS NULL
            ORDER BY priority DESC, created_at DESC
            LIMIT $2 OFFSET $3
            "#,
        )
        .bind(tenant_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await?;

        Ok(policies)
    }

    pub async fn get_active_policies(
        &self,
        tenant_id: Uuid,
        resource_type: &str,
        action: &str,
    ) -> anyhow::Result<Vec<AbacPolicy>> {
        let policies = sqlx::query_as::<_, AbacPolicy>(
            r#"
            SELECT * FROM abac_policies 
            WHERE tenant_id = $1 
            AND status = 'active'
            AND deleted_at IS NULL
            AND (resource_pattern = '*' OR resource_pattern LIKE $2 OR $3 LIKE REPLACE(resource_pattern, '*', '%'))
            AND (actions = '{}' OR $4 = ANY(actions) OR '*' = ANY(actions))
            ORDER BY priority DESC
            "#
        )
        .bind(tenant_id)
        .bind(format!("{}%", resource_type))
        .bind(resource_type)
        .bind(action)
        .fetch_all(&self.pool)
        .await?;

        Ok(policies)
    }

    pub async fn create_abac_policy(
        &self,
        tenant_id: Uuid,
        request: &CreateAbacPolicyRequest,
    ) -> anyhow::Result<AbacPolicy> {
        let policy = sqlx::query_as::<_, AbacPolicy>(
            r#"
            INSERT INTO abac_policies (
                tenant_id, name, display_name, description, effect, priority,
                resource_pattern, actions, conditions, status
            ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
            RETURNING *
            "#,
        )
        .bind(tenant_id)
        .bind(&request.name)
        .bind(&request.display_name)
        .bind(&request.description)
        .bind(&request.effect)
        .bind(request.priority.unwrap_or(0))
        .bind(&request.resource_pattern)
        .bind(&request.actions)
        .bind(request.conditions.clone().unwrap_or(serde_json::json!({})))
        .bind(request.status.clone().unwrap_or(PolicyStatus::Active))
        .fetch_one(&self.pool)
        .await?;

        Ok(policy)
    }
}

// ============================================
// SYSTEM SETTINGS QUERIES
// ============================================

impl Database {
    pub async fn get_system_settings(&self) -> anyhow::Result<SystemSettings> {
        let settings = sqlx::query_as::<_, SystemSettings>("SELECT * FROM system_settings LIMIT 1")
            .fetch_one(&self.pool)
            .await?;

        Ok(settings)
    }

    pub async fn complete_setup(
        &self,
        completed_by: Uuid,
        settings: serde_json::Value,
        founder_secret_hash: Option<&str>,
    ) -> anyhow::Result<()> {
        sqlx::query(
            r#"
            UPDATE system_settings SET 
                is_setup_complete = true,
                setup_completed_at = NOW(),
                setup_completed_by = $1,
                settings = $2,
                founder_secret_hash = COALESCE($3, founder_secret_hash),
                updated_at = NOW()
            "#,
        )
        .bind(completed_by)
        .bind(settings)
        .bind(founder_secret_hash)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn update_system_settings(&self, settings: serde_json::Value) -> anyhow::Result<()> {
        sqlx::query("UPDATE system_settings SET settings = $1, updated_at = NOW()")
            .bind(settings)
            .execute(&self.pool)
            .await?;

        Ok(())
    }

    pub async fn set_founder_access(
        &self,
        enabled: bool,
        secret_hash: Option<&str>,
    ) -> anyhow::Result<()> {
        sqlx::query("UPDATE system_settings SET founder_enabled = $1, founder_secret_hash = COALESCE($2, founder_secret_hash), updated_at = NOW()")
            .bind(enabled)
            .bind(secret_hash)
            .execute(&self.pool)
            .await?;

        Ok(())
    }

    pub async fn create_system_admin_role(&self, tenant_id: Uuid) -> anyhow::Result<Role> {
        let role = sqlx::query_as::<_, Role>(
            r#"
            INSERT INTO roles (tenant_id, name, display_name, description, is_system)
            VALUES ($1, 'admin', 'Administrator', 'System administrator with full access', true)
            ON CONFLICT (tenant_id, name) DO UPDATE SET display_name = EXCLUDED.display_name
            RETURNING *
            "#,
        )
        .bind(tenant_id)
        .fetch_one(&self.pool)
        .await?;

        Ok(role)
    }
}

// ============================================
// WEBAUTHN QUERIES
// ============================================

impl Database {
    pub async fn get_webauthn_credentials(
        &self,
        user_id: Uuid,
    ) -> anyhow::Result<Vec<WebAuthnCredential>> {
        let credentials = sqlx::query_as::<_, WebAuthnCredential>(
            "SELECT * FROM webauthn_credentials WHERE user_id = $1 AND is_active = true",
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(credentials)
    }

    pub async fn create_webauthn_credential(
        &self,
        user_id: Uuid,
        tenant_id: Uuid,
        credential_id: &[u8],
        credential_id_base64: &str,
        public_key: &[u8],
        public_key_algorithm: i32,
        counter: i32,
        device_name: Option<&str>,
        device_type: Option<&str>,
        transports: Option<Vec<String>>,
        aaguid: Option<&[u8]>,
        attestation_format: Option<&str>,
    ) -> anyhow::Result<WebAuthnCredential> {
        let credential = sqlx::query_as::<_, WebAuthnCredential>(
            r#"
            INSERT INTO webauthn_credentials (
                user_id, tenant_id, credential_id, credential_id_base64, public_key,
                public_key_algorithm, counter, device_name, device_type, transports,
                aaguid, attestation_format
            ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
            RETURNING *
            "#,
        )
        .bind(user_id)
        .bind(tenant_id)
        .bind(credential_id)
        .bind(credential_id_base64)
        .bind(public_key)
        .bind(public_key_algorithm)
        .bind(counter)
        .bind(device_name)
        .bind(device_type)
        .bind(&transports)
        .bind(aaguid)
        .bind(attestation_format)
        .fetch_one(&self.pool)
        .await?;

        Ok(credential)
    }

    pub async fn update_webauthn_counter(
        &self,
        credential_id: Uuid,
        counter: i32,
    ) -> anyhow::Result<()> {
        sqlx::query(
            "UPDATE webauthn_credentials SET counter = $2, last_used_at = NOW() WHERE id = $1",
        )
        .bind(credential_id)
        .bind(counter)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn create_webauthn_challenge(
        &self,
        user_id: Option<Uuid>,
        tenant_id: Uuid,
        challenge: &[u8],
        challenge_type: &str,
        validity_seconds: i32,
    ) -> anyhow::Result<WebAuthnChallenge> {
        let challenge_record = sqlx::query_as::<_, WebAuthnChallenge>(
            r#"
            INSERT INTO webauthn_challenges (user_id, tenant_id, challenge, challenge_type, expires_at)
            VALUES ($1, $2, $3, $4, NOW() + ($5 || ' seconds')::interval)
            RETURNING *
            "#
        )
        .bind(user_id)
        .bind(tenant_id)
        .bind(challenge)
        .bind(challenge_type)
        .bind(validity_seconds.to_string())
        .fetch_one(&self.pool)
        .await?;

        Ok(challenge_record)
    }

    pub async fn get_webauthn_challenge(
        &self,
        challenge_id: Uuid,
    ) -> anyhow::Result<Option<WebAuthnChallenge>> {
        let challenge = sqlx::query_as::<_, WebAuthnChallenge>(
            "SELECT * FROM webauthn_challenges WHERE id = $1 AND expires_at > NOW() AND used_at IS NULL"
        )
        .bind(challenge_id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(challenge)
    }

    pub async fn mark_webauthn_challenge_used(&self, challenge_id: Uuid) -> anyhow::Result<()> {
        sqlx::query("UPDATE webauthn_challenges SET used_at = NOW() WHERE id = $1")
            .bind(challenge_id)
            .execute(&self.pool)
            .await?;

        Ok(())
    }
}

// ============================================
// EMAIL VERIFICATION QUERIES
// ============================================

impl Database {
    pub async fn create_email_verification_token(
        &self,
        user_id: Uuid,
        tenant_id: Uuid,
        email: &str,
        token: &str,
        validity_hours: i32,
    ) -> anyhow::Result<Uuid> {
        use sha2::{Digest, Sha256};
        let token_hash = hex::encode(Sha256::digest(token.as_bytes()));

        let id: (Uuid,) = sqlx::query_as(
            r#"
            INSERT INTO email_verification_tokens (user_id, tenant_id, email, token_hash, expires_at)
            VALUES ($1, $2, $3, $4, NOW() + ($5 || ' hours')::interval)
            RETURNING id
            "#
        )
        .bind(user_id)
        .bind(tenant_id)
        .bind(email)
        .bind(&token_hash)
        .bind(validity_hours.to_string())
        .fetch_one(&self.pool)
        .await?;

        Ok(id.0)
    }

    pub async fn verify_email_token(
        &self,
        token: &str,
    ) -> anyhow::Result<Option<(Uuid, Uuid, String)>> {
        use sha2::{Digest, Sha256};
        let token_hash = hex::encode(Sha256::digest(token.as_bytes()));

        let result: Option<(Uuid, Uuid, String)> = sqlx::query_as(
            r#"
            SELECT user_id, tenant_id, email FROM email_verification_tokens 
            WHERE token_hash = $1 AND expires_at > NOW() AND verified_at IS NULL
            "#,
        )
        .bind(&token_hash)
        .fetch_optional(&self.pool)
        .await?;

        if let Some((user_id, tenant_id, _email)) = &result {
            // Mark as verified
            sqlx::query(
                "UPDATE email_verification_tokens SET verified_at = NOW() WHERE token_hash = $1",
            )
            .bind(&token_hash)
            .execute(&self.pool)
            .await?;

            // Update user's email_verified status
            sqlx::query("UPDATE users SET email_verified = true WHERE id = $1 AND tenant_id = $2")
                .bind(user_id)
                .bind(tenant_id)
                .execute(&self.pool)
                .await?;
        }

        Ok(result)
    }
}

// ============================================
// PASSWORD RESET QUERIES
// ============================================

impl Database {
    pub async fn create_password_reset_token(
        &self,
        user_id: Uuid,
        tenant_id: Uuid,
        token: &str,
        validity_hours: i32,
        ip_address: Option<&str>,
        user_agent: Option<&str>,
    ) -> anyhow::Result<Uuid> {
        use sha2::{Digest, Sha256};
        let token_hash = hex::encode(Sha256::digest(token.as_bytes()));

        let id: (Uuid,) = sqlx::query_as(
            r#"
            INSERT INTO password_reset_tokens (user_id, tenant_id, token_hash, expires_at, ip_address, user_agent)
            VALUES ($1, $2, $3, NOW() + ($4 || ' hours')::interval, $5::inet, $6)
            RETURNING id
            "#
        )
        .bind(user_id)
        .bind(tenant_id)
        .bind(&token_hash)
        .bind(validity_hours.to_string())
        .bind(ip_address)
        .bind(user_agent)
        .fetch_one(&self.pool)
        .await?;

        Ok(id.0)
    }

    pub async fn validate_password_reset_token(
        &self,
        token: &str,
    ) -> anyhow::Result<Option<(Uuid, Uuid)>> {
        use sha2::{Digest, Sha256};
        let token_hash = hex::encode(Sha256::digest(token.as_bytes()));

        let result: Option<(Uuid, Uuid)> = sqlx::query_as(
            r#"
            SELECT user_id, tenant_id FROM password_reset_tokens 
            WHERE token_hash = $1 AND expires_at > NOW() AND used_at IS NULL
            "#,
        )
        .bind(&token_hash)
        .fetch_optional(&self.pool)
        .await?;

        Ok(result)
    }

    pub async fn use_password_reset_token(
        &self,
        token: &str,
        new_password_hash: &str,
    ) -> anyhow::Result<bool> {
        use sha2::{Digest, Sha256};
        let token_hash = hex::encode(Sha256::digest(token.as_bytes()));

        // Get token info
        let result: Option<(Uuid, Uuid)> = sqlx::query_as(
            r#"
            SELECT user_id, tenant_id FROM password_reset_tokens 
            WHERE token_hash = $1 AND expires_at > NOW() AND used_at IS NULL
            "#,
        )
        .bind(&token_hash)
        .fetch_optional(&self.pool)
        .await?;

        if let Some((user_id, tenant_id)) = result {
            // Mark token as used
            sqlx::query("UPDATE password_reset_tokens SET used_at = NOW() WHERE token_hash = $1")
                .bind(&token_hash)
                .execute(&self.pool)
                .await?;

            // Update user's password
            sqlx::query("UPDATE users SET password_hash = $1, password_changed_at = NOW() WHERE id = $2 AND tenant_id = $3")
                .bind(new_password_hash)
                .bind(user_id)
                .bind(tenant_id)
                .execute(&self.pool)
                .await?;

            return Ok(true);
        }

        Ok(false)
    }
}

// ============================================
// USER PERMISSION QUERIES (for integration)
// ============================================

impl Database {
    /// Get all permissions for a user (through roles)
    pub async fn get_user_permissions(
        &self,
        tenant_id: Uuid,
        user_id: Uuid,
    ) -> anyhow::Result<Vec<Permission>> {
        let permissions = sqlx::query_as::<_, Permission>(
            r#"
            SELECT DISTINCT p.* FROM permissions p
            INNER JOIN role_permissions rp ON p.id = rp.permission_id
            INNER JOIN roles r ON rp.role_id = r.id
            INNER JOIN user_roles ur ON r.id = ur.role_id
            WHERE ur.user_id = $1 
              AND p.tenant_id = $2 
              AND p.deleted_at IS NULL
              AND r.deleted_at IS NULL
              AND (ur.valid_until IS NULL OR ur.valid_until > NOW())
            UNION
            SELECT DISTINCT p.* FROM permissions p
            INNER JOIN role_permissions rp ON p.id = rp.permission_id
            INNER JOIN roles r ON rp.role_id = r.id
            INNER JOIN group_roles gr ON r.id = gr.role_id
            INNER JOIN user_groups ug ON gr.group_id = ug.group_id
            WHERE ug.user_id = $1 
              AND p.tenant_id = $2 
              AND p.deleted_at IS NULL
              AND r.deleted_at IS NULL
            "#,
        )
        .bind(user_id)
        .bind(tenant_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(permissions)
    }

    /// Validate a global session token
    pub async fn validate_global_session(
        &self,
        token: &str,
    ) -> anyhow::Result<Option<GlobalSession>> {
        use sha2::{Digest, Sha256};
        let token_hash = hex::encode(Sha256::digest(token.as_bytes()));

        let session = sqlx::query_as::<_, GlobalSession>(
            r#"
            SELECT * FROM global_sessions 
            WHERE session_token_hash = $1 
              AND is_active = true 
              AND expires_at > NOW()
            "#,
        )
        .bind(&token_hash)
        .fetch_optional(&self.pool)
        .await?;

        // Update last activity if session found
        if let Some(ref s) = session {
            sqlx::query("UPDATE global_sessions SET last_activity_at = NOW() WHERE id = $1")
                .bind(s.id)
                .execute(&self.pool)
                .await?;
        }

        Ok(session)
    }
}

// ============================================
// PLUGIN QUERIES
// ============================================

impl Database {
    /// List all plugins with optional filters
    pub async fn list_plugins(
        &self,
        plugin_type: Option<PluginType>,
        status: Option<PluginStatus>,
        runtime: Option<PluginRuntime>,
        limit: i64,
        offset: i64,
    ) -> anyhow::Result<Vec<Plugin>> {
        let plugins = sqlx::query_as::<_, Plugin>(
            r#"
            SELECT * FROM plugins
            WHERE ($1::plugin_type IS NULL OR plugin_type = $1)
            AND ($2::plugin_status IS NULL OR status = $2)
            AND ($3::plugin_runtime IS NULL OR runtime = $3)
            ORDER BY installed_at DESC
            LIMIT $4 OFFSET $5
            "#,
        )
        .bind(plugin_type)
        .bind(status)
        .bind(runtime)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await?;

        Ok(plugins)
    }

    /// Count plugins with optional filters
    pub async fn count_plugins(
        &self,
        plugin_type: Option<PluginType>,
        status: Option<PluginStatus>,
        runtime: Option<PluginRuntime>,
    ) -> anyhow::Result<i64> {
        let count: (i64,) = sqlx::query_as(
            r#"
            SELECT COUNT(*) FROM plugins
            WHERE ($1::plugin_type IS NULL OR plugin_type = $1)
            AND ($2::plugin_status IS NULL OR status = $2)
            AND ($3::plugin_runtime IS NULL OR runtime = $3)
            "#,
        )
        .bind(plugin_type)
        .bind(status)
        .bind(runtime)
        .fetch_one(&self.pool)
        .await?;

        Ok(count.0)
    }

    /// Get a plugin by ID
    pub async fn get_plugin_by_id(&self, plugin_id: Uuid) -> anyhow::Result<Option<Plugin>> {
        let plugin = sqlx::query_as::<_, Plugin>("SELECT * FROM plugins WHERE id = $1")
            .bind(plugin_id)
            .fetch_optional(&self.pool)
            .await?;

        Ok(plugin)
    }

    /// Get a plugin by name
    pub async fn get_plugin_by_name(&self, name: &str) -> anyhow::Result<Option<Plugin>> {
        let plugin = sqlx::query_as::<_, Plugin>("SELECT * FROM plugins WHERE name = $1")
            .bind(name)
            .fetch_optional(&self.pool)
            .await?;

        Ok(plugin)
    }

    /// Create a new plugin
    pub async fn create_plugin(&self, manifest: &PluginManifest) -> anyhow::Result<Plugin> {
        let plugin = sqlx::query_as::<_, Plugin>(
            r#"
            INSERT INTO plugins (
                name, display_name, description, version, author, homepage_url,
                plugin_type, runtime, config_schema, default_config, entry_point,
                required_permissions, status
            ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, 'disabled')
            RETURNING *
            "#,
        )
        .bind(&manifest.name)
        .bind(&manifest.display_name)
        .bind(&manifest.description)
        .bind(&manifest.version)
        .bind(&manifest.author)
        .bind(&manifest.homepage_url)
        .bind(&manifest.plugin_type)
        .bind(&manifest.runtime)
        .bind(
            manifest
                .config_schema
                .clone()
                .unwrap_or(serde_json::json!({})),
        )
        .bind(
            manifest
                .default_config
                .clone()
                .unwrap_or(serde_json::json!({})),
        )
        .bind(&manifest.entry_point)
        .bind(&manifest.required_permissions)
        .fetch_one(&self.pool)
        .await?;

        Ok(plugin)
    }

    /// Update plugin status
    pub async fn update_plugin_status(
        &self,
        plugin_id: Uuid,
        status: PluginStatus,
    ) -> anyhow::Result<Option<Plugin>> {
        let plugin = sqlx::query_as::<_, Plugin>(
            "UPDATE plugins SET status = $2, updated_at = NOW() WHERE id = $1 RETURNING *",
        )
        .bind(plugin_id)
        .bind(status)
        .fetch_optional(&self.pool)
        .await?;

        Ok(plugin)
    }

    /// Set plugin as global (available to all tenants)
    pub async fn set_plugin_global(&self, plugin_id: Uuid, is_global: bool) -> anyhow::Result<()> {
        // We use a metadata field or a separate table for this
        // For simplicity, use a jsonb metadata field
        sqlx::query(
            r#"
            UPDATE plugins 
            SET default_config = jsonb_set(
                COALESCE(default_config, '{}'::jsonb), 
                '{__is_global}', 
                $2::jsonb
            ),
            updated_at = NOW()
            WHERE id = $1
            "#,
        )
        .bind(plugin_id)
        .bind(serde_json::json!(is_global))
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// List global plugins
    pub async fn list_global_plugins(&self) -> anyhow::Result<Vec<Plugin>> {
        let plugins = sqlx::query_as::<_, Plugin>(
            r#"
            SELECT * FROM plugins 
            WHERE status = 'enabled'
            AND (default_config->>'__is_global')::boolean = true
            ORDER BY installed_at DESC
            "#,
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(plugins)
    }

    /// Delete a plugin
    pub async fn delete_plugin(&self, plugin_id: Uuid) -> anyhow::Result<()> {
        sqlx::query("DELETE FROM plugins WHERE id = $1")
            .bind(plugin_id)
            .execute(&self.pool)
            .await?;

        Ok(())
    }

    /// Delete all plugin instances for a plugin
    pub async fn delete_plugin_instances(&self, plugin_id: Uuid) -> anyhow::Result<()> {
        sqlx::query("DELETE FROM plugin_instances WHERE plugin_id = $1")
            .bind(plugin_id)
            .execute(&self.pool)
            .await?;

        Ok(())
    }

    /// List plugin instances for a tenant
    pub async fn list_tenant_plugin_instances(
        &self,
        tenant_id: Uuid,
    ) -> anyhow::Result<Vec<PluginInstance>> {
        let instances = sqlx::query_as::<_, PluginInstance>(
            "SELECT * FROM plugin_instances WHERE tenant_id = $1 ORDER BY priority DESC",
        )
        .bind(tenant_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(instances)
    }

    /// Get a plugin instance
    pub async fn get_plugin_instance(
        &self,
        plugin_id: Uuid,
        tenant_id: Uuid,
    ) -> anyhow::Result<Option<PluginInstance>> {
        let instance = sqlx::query_as::<_, PluginInstance>(
            "SELECT * FROM plugin_instances WHERE plugin_id = $1 AND tenant_id = $2",
        )
        .bind(plugin_id)
        .bind(tenant_id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(instance)
    }

    /// Create a plugin instance for a tenant
    pub async fn create_plugin_instance(
        &self,
        plugin_id: Uuid,
        tenant_id: Uuid,
        config: serde_json::Value,
    ) -> anyhow::Result<PluginInstance> {
        let instance = sqlx::query_as::<_, PluginInstance>(
            r#"
            INSERT INTO plugin_instances (plugin_id, tenant_id, config, is_enabled, priority)
            VALUES ($1, $2, $3, true, 0)
            RETURNING *
            "#,
        )
        .bind(plugin_id)
        .bind(tenant_id)
        .bind(config)
        .fetch_one(&self.pool)
        .await?;

        Ok(instance)
    }

    /// Update plugin instance configuration
    pub async fn update_plugin_instance_config(
        &self,
        plugin_id: Uuid,
        tenant_id: Uuid,
        config: serde_json::Value,
    ) -> anyhow::Result<Option<PluginInstance>> {
        let instance = sqlx::query_as::<_, PluginInstance>(
            r#"
            UPDATE plugin_instances 
            SET config = $3, updated_at = NOW()
            WHERE plugin_id = $1 AND tenant_id = $2
            RETURNING *
            "#,
        )
        .bind(plugin_id)
        .bind(tenant_id)
        .bind(config)
        .fetch_optional(&self.pool)
        .await?;

        Ok(instance)
    }

    /// Update plugin instance status
    pub async fn update_plugin_instance_status(
        &self,
        plugin_id: Uuid,
        tenant_id: Uuid,
        enabled: bool,
        priority: i32,
    ) -> anyhow::Result<Option<PluginInstance>> {
        let instance = sqlx::query_as::<_, PluginInstance>(
            r#"
            UPDATE plugin_instances 
            SET is_enabled = $3, priority = $4, updated_at = NOW()
            WHERE plugin_id = $1 AND tenant_id = $2
            RETURNING *
            "#,
        )
        .bind(plugin_id)
        .bind(tenant_id)
        .bind(enabled)
        .bind(priority)
        .fetch_optional(&self.pool)
        .await?;

        Ok(instance)
    }

    /// Delete a plugin instance
    pub async fn delete_plugin_instance(
        &self,
        plugin_id: Uuid,
        tenant_id: Uuid,
    ) -> anyhow::Result<()> {
        sqlx::query("DELETE FROM plugin_instances WHERE plugin_id = $1 AND tenant_id = $2")
            .bind(plugin_id)
            .bind(tenant_id)
            .execute(&self.pool)
            .await?;

        Ok(())
    }

    /// Get enabled plugin instances for a tenant (for hook execution)
    pub async fn get_enabled_plugins_for_tenant(
        &self,
        tenant_id: Uuid,
        plugin_type: Option<PluginType>,
    ) -> anyhow::Result<Vec<(Plugin, PluginInstance)>> {
        let rows = sqlx::query(
            r#"
            SELECT 
                p.id as p_id, p.name as p_name, p.display_name as p_display_name,
                p.description as p_description, p.version as p_version, p.author as p_author,
                p.homepage_url as p_homepage_url, p.plugin_type as p_plugin_type, 
                p.runtime as p_runtime, p.config_schema as p_config_schema,
                p.default_config as p_default_config, p.entry_point as p_entry_point,
                p.required_permissions as p_required_permissions, p.status as p_status,
                p.error_message as p_error_message, p.invocation_count as p_invocation_count,
                p.last_invoked_at as p_last_invoked_at, p.average_latency_ms as p_average_latency_ms,
                p.installed_at as p_installed_at, p.updated_at as p_updated_at,
                p.installed_by as p_installed_by,
                pi.id as pi_id, pi.plugin_id as pi_plugin_id, pi.tenant_id as pi_tenant_id,
                pi.config as pi_config, pi.is_enabled as pi_is_enabled, pi.priority as pi_priority,
                pi.created_at as pi_created_at, pi.updated_at as pi_updated_at,
                pi.created_by as pi_created_by
            FROM plugins p
            INNER JOIN plugin_instances pi ON p.id = pi.plugin_id
            WHERE pi.tenant_id = $1 
            AND pi.is_enabled = true
            AND p.status = 'enabled'
            AND ($2::plugin_type IS NULL OR p.plugin_type = $2)
            ORDER BY pi.priority DESC
            "#,
        )
        .bind(tenant_id)
        .bind(plugin_type)
        .fetch_all(&self.pool)
        .await?;

        let mut results = Vec::new();
        for row in rows {
            let plugin = Plugin {
                id: row.get("p_id"),
                name: row.get("p_name"),
                display_name: row.get("p_display_name"),
                description: row.get("p_description"),
                version: row.get("p_version"),
                author: row.get("p_author"),
                homepage_url: row.get("p_homepage_url"),
                plugin_type: row.get("p_plugin_type"),
                runtime: row.get("p_runtime"),
                config_schema: row.get("p_config_schema"),
                default_config: row.get("p_default_config"),
                entry_point: row.get("p_entry_point"),
                required_permissions: row.get("p_required_permissions"),
                status: row.get("p_status"),
                error_message: row.get("p_error_message"),
                invocation_count: row.get("p_invocation_count"),
                last_invoked_at: row.get("p_last_invoked_at"),
                average_latency_ms: row.get("p_average_latency_ms"),
                installed_at: row.get("p_installed_at"),
                updated_at: row.get("p_updated_at"),
                installed_by: row.get("p_installed_by"),
            };

            let instance = PluginInstance {
                id: row.get("pi_id"),
                plugin_id: row.get("pi_plugin_id"),
                tenant_id: row.get("pi_tenant_id"),
                config: row.get("pi_config"),
                is_enabled: row.get("pi_is_enabled"),
                priority: row.get("pi_priority"),
                created_at: row.get("pi_created_at"),
                updated_at: row.get("pi_updated_at"),
                created_by: row.get("pi_created_by"),
            };

            results.push((plugin, instance));
        }

        Ok(results)
    }

    /// Log a plugin event
    pub async fn log_plugin_event(
        &self,
        plugin_id: Uuid,
        tenant_id: Option<Uuid>,
        event_type: &str,
        event_data: serde_json::Value,
        success: bool,
        error_message: Option<&str>,
        result_data: serde_json::Value,
        duration_ms: i32,
    ) -> anyhow::Result<()> {
        sqlx::query(
            r#"
            INSERT INTO plugin_events (
                plugin_id, tenant_id, event_type, event_data,
                completed_at, duration_ms, success, error_message, result_data
            ) VALUES ($1, $2, $3, $4, NOW(), $5, $6, $7, $8)
            "#,
        )
        .bind(plugin_id)
        .bind(tenant_id)
        .bind(event_type)
        .bind(event_data)
        .bind(duration_ms)
        .bind(success)
        .bind(error_message)
        .bind(result_data)
        .execute(&self.pool)
        .await?;

        // Update plugin metrics - calculate running average correctly
        // Formula: new_avg = old_avg + (new_value - old_avg) / (count + 1)
        sqlx::query(
            r#"
            UPDATE plugins SET
                last_invoked_at = NOW(),
                average_latency_ms = average_latency_ms + ($2 - average_latency_ms) / (invocation_count + 1),
                invocation_count = invocation_count + 1
            WHERE id = $1
            "#,
        )
        .bind(plugin_id)
        .bind(duration_ms as f64)
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}
