//! LDAP configuration entity

use aide::OperationIo;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// LDAP connection configuration
#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize, OperationIo, Default)]
pub struct LdapConfig {
    /// LDAP server hostname
    pub host: String,
    /// LDAP server port (default: 389, SSL: 636)
    pub port: u16,
    /// Use SSL/TLS connection
    pub use_ssl: bool,
    /// Use STARTTLS
    pub use_starttls: bool,
    /// Bind DN for authentication
    pub bind_dn: Option<String>,
    /// Base DN for searches
    pub base_dn: String,
    /// User search base (relative to base_dn)
    pub user_search_base: Option<String>,
    /// User search filter (use {0} for username placeholder)
    pub user_search_filter: String,
    /// Group search base (relative to base_dn)
    pub group_search_base: Option<String>,
    /// Group search filter (use {0} for user DN placeholder)
    pub group_search_filter: String,
    /// User object class
    pub user_object_class: String,
    /// Group object class
    pub group_object_class: String,
    /// UUID attribute name
    pub uuid_attribute: String,
    /// Username attribute name
    pub username_attribute: String,
    /// Email attribute name
    pub email_attribute: String,
    /// First name attribute name
    pub first_name_attribute: String,
    /// Last name attribute name
    pub last_name_attribute: String,
    /// Group name attribute name
    pub group_name_attribute: String,
    /// Member attribute name in groups
    pub member_attribute: String,
    /// Connection timeout in seconds
    pub connection_timeout_seconds: u32,
    /// Read timeout in seconds
    pub read_timeout_seconds: u32,
    /// Sync interval in minutes (0 = disabled)
    pub sync_interval_minutes: u32,
}

impl LdapConfig {
    /// Create default LDAP configuration
    pub fn new(host: &str, base_dn: &str) -> Self {
        Self {
            host: host.to_string(),
            port: 389,
            use_ssl: false,
            use_starttls: false,
            bind_dn: None,
            base_dn: base_dn.to_string(),
            user_search_base: None,
            user_search_filter: "(&(objectClass=person)(|(uid={0})(mail={0})))".to_string(),
            group_search_base: None,
            group_search_filter: "(&(objectClass=groupOfNames)(member={0}))".to_string(),
            user_object_class: "inetOrgPerson".to_string(),
            group_object_class: "groupOfNames".to_string(),
            uuid_attribute: "entryUUID".to_string(),
            username_attribute: "uid".to_string(),
            email_attribute: "mail".to_string(),
            first_name_attribute: "givenName".to_string(),
            last_name_attribute: "sn".to_string(),
            group_name_attribute: "cn".to_string(),
            member_attribute: "member".to_string(),
            connection_timeout_seconds: 10,
            read_timeout_seconds: 30,
            sync_interval_minutes: 60,
        }
    }

    /// Create Active Directory-specific configuration
    pub fn active_directory(host: &str, base_dn: &str) -> Self {
        Self {
            host: host.to_string(),
            port: 389,
            use_ssl: false,
            use_starttls: true,
            bind_dn: None,
            base_dn: base_dn.to_string(),
            user_search_base: None,
            user_search_filter:
                "(&(objectClass=user)(|(sAMAccountName={0})(userPrincipalName={0})))".to_string(),
            group_search_base: None,
            group_search_filter: "(&(objectClass=group)(member={0}))".to_string(),
            user_object_class: "user".to_string(),
            group_object_class: "group".to_string(),
            uuid_attribute: "objectGUID".to_string(),
            username_attribute: "sAMAccountName".to_string(),
            email_attribute: "mail".to_string(),
            first_name_attribute: "givenName".to_string(),
            last_name_attribute: "sn".to_string(),
            group_name_attribute: "cn".to_string(),
            member_attribute: "member".to_string(),
            connection_timeout_seconds: 10,
            read_timeout_seconds: 30,
            sync_interval_minutes: 60,
        }
    }

    /// Get the full user search base DN
    pub fn full_user_search_base(&self) -> String {
        match &self.user_search_base {
            Some(sub) => format!("{},{}", sub, self.base_dn),
            None => self.base_dn.clone(),
        }
    }

    /// Get the full group search base DN
    pub fn full_group_search_base(&self) -> String {
        match &self.group_search_base {
            Some(sub) => format!("{},{}", sub, self.base_dn),
            None => self.base_dn.clone(),
        }
    }

    /// Build user search filter with username substitution
    pub fn build_user_search_filter(&self, username: &str) -> String {
        self.user_search_filter.replace("{0}", username)
    }

    /// Build group search filter with user DN substitution
    pub fn build_group_search_filter(&self, user_dn: &str) -> String {
        self.group_search_filter.replace("{0}", user_dn)
    }
}

/// LDAP user representation
#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize)]
pub struct LdapUser {
    /// Distinguished Name
    pub dn: String,
    /// UUID/GUID
    pub uuid: String,
    /// Username
    pub username: String,
    /// Email address
    pub email: Option<String>,
    /// First name
    pub first_name: Option<String>,
    /// Last name
    pub last_name: Option<String>,
    /// Display name
    pub display_name: Option<String>,
    /// Is enabled/active
    pub is_enabled: bool,
    /// Group DNs
    pub groups: Vec<String>,
    /// Raw attributes
    pub attributes: serde_json::Value,
}

/// LDAP group representation
#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize)]
pub struct LdapGroup {
    /// Distinguished Name
    pub dn: String,
    /// UUID/GUID
    pub uuid: String,
    /// Group name
    pub name: String,
    /// Description
    pub description: Option<String>,
    /// Member DNs
    pub members: Vec<String>,
    /// Raw attributes
    pub attributes: serde_json::Value,
}

/// LDAP sync status
#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize, PartialEq, Eq, Default)]
pub enum LdapSyncStatus {
    #[default]
    Never,
    Running,
    Success,
    Failed,
}

/// LDAP sync result
#[derive(Debug, Clone, Serialize, JsonSchema, Deserialize)]
pub struct LdapSyncResult {
    pub users_synced: i32,
    pub users_created: i32,
    pub users_updated: i32,
    pub users_disabled: i32,
    pub groups_synced: i32,
    pub groups_created: i32,
    pub groups_updated: i32,
    pub success: bool,
    pub error_message: Option<String>,
}

impl Default for LdapSyncResult {
    fn default() -> Self {
        Self {
            users_synced: 0,
            users_created: 0,
            users_updated: 0,
            users_disabled: 0,
            groups_synced: 0,
            groups_created: 0,
            groups_updated: 0,
            success: true,
            error_message: None,
        }
    }
}
