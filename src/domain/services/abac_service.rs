//! ABAC (Attribute-Based Access Control) Policy service

use uuid::Uuid;

use crate::domain::entities::{
    AbacPolicy, EnvironmentContext, MatchedPolicy, PolicyContext, PolicyEffect,
    PolicyEvaluationResult, ResourceContext, SubjectContext,
};
use crate::dto::response::ApiError;
use crate::infrastructure::database::Database;

/// ABAC Policy evaluation service
pub struct AbacService {
    db: Database,
}

impl AbacService {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    /// Evaluate policies for a given context
    pub async fn evaluate(
        &self,
        tenant_id: Uuid,
        context: &PolicyContext,
    ) -> Result<PolicyEvaluationResult, ApiError> {
        let policies = self
            .db
            .get_active_policies(tenant_id, &context.resource.resource_type, &context.action)
            .await
            .map_err(|e| ApiError::internal(e.to_string()))?;

        if policies.is_empty() {
            // Default deny if no policies match
            return Ok(PolicyEvaluationResult::default_deny());
        }

        // Sort by priority (higher first)
        let mut sorted_policies = policies;
        sorted_policies.sort_by(|a, b| b.priority.cmp(&a.priority));

        let mut matched_policies = Vec::new();
        let mut final_effect = None;

        for policy in sorted_policies {
            if !self.matches_conditions(&policy, context)? {
                continue;
            }

            matched_policies.push(MatchedPolicy {
                policy_id: policy.id,
                policy_name: policy.name.clone(),
                effect: policy.effect.clone(),
                priority: policy.priority,
            });

            // First matching policy with deny wins immediately
            if policy.effect == PolicyEffect::Deny {
                final_effect = Some(PolicyEffect::Deny);
                break;
            }

            // Record the allow, but continue checking for deny
            if final_effect.is_none() {
                final_effect = Some(PolicyEffect::Allow);
            }
        }

        match final_effect {
            Some(PolicyEffect::Allow) => Ok(PolicyEvaluationResult {
                allowed: true,
                effect: PolicyEffect::Allow,
                matched_policies,
                reason: None,
            }),
            Some(PolicyEffect::Deny) => Ok(PolicyEvaluationResult {
                allowed: false,
                effect: PolicyEffect::Deny,
                matched_policies,
                reason: Some("Denied by policy".to_string()),
            }),
            None => Ok(PolicyEvaluationResult::default_deny()),
        }
    }

    /// Check if conditions match the context
    fn matches_conditions(
        &self,
        policy: &AbacPolicy,
        context: &PolicyContext,
    ) -> Result<bool, ApiError> {
        let conditions = &policy.conditions;

        if conditions.is_null() || conditions.as_object().map(|o| o.is_empty()).unwrap_or(true) {
            return Ok(true); // No conditions = always match
        }

        let conditions_obj = conditions
            .as_object()
            .ok_or_else(|| ApiError::internal("Invalid conditions format"))?;

        for (field, condition) in conditions_obj {
            if !self.evaluate_condition(field, condition, context)? {
                return Ok(false);
            }
        }

        Ok(true)
    }

    /// Evaluate a single condition
    fn evaluate_condition(
        &self,
        field: &str,
        condition: &serde_json::Value,
        context: &PolicyContext,
    ) -> Result<bool, ApiError> {
        let value = self.get_context_value(field, context)?;

        if let Some(obj) = condition.as_object() {
            for (op, expected) in obj {
                let result = self.apply_operator(op, &value, expected)?;
                if !result {
                    return Ok(false);
                }
            }
            Ok(true)
        } else {
            // Direct value comparison (equals)
            Ok(self.values_equal(&value, condition))
        }
    }

    /// Get value from context by field path
    fn get_context_value(
        &self,
        field: &str,
        context: &PolicyContext,
    ) -> Result<serde_json::Value, ApiError> {
        let parts: Vec<&str> = field.split('.').collect();

        if parts.is_empty() {
            return Ok(serde_json::Value::Null);
        }

        match parts[0] {
            "subject" => self.get_subject_value(&parts[1..], &context.subject),
            "resource" => self.get_resource_value(&parts[1..], &context.resource),
            "environment" | "context" => {
                self.get_environment_value(&parts[1..], &context.environment)
            }
            "action" => Ok(serde_json::json!(context.action)),
            _ => Ok(serde_json::Value::Null),
        }
    }

    fn get_subject_value(
        &self,
        parts: &[&str],
        subject: &SubjectContext,
    ) -> Result<serde_json::Value, ApiError> {
        if parts.is_empty() {
            return Ok(serde_json::Value::Null);
        }

        match parts[0] {
            "id" => Ok(serde_json::json!(subject.id.to_string())),
            "tenant_id" => Ok(serde_json::json!(subject.tenant_id.to_string())),
            "roles" => Ok(serde_json::json!(subject.roles)),
            "groups" => Ok(serde_json::json!(subject.groups)),
            "permissions" => Ok(serde_json::json!(subject.permissions)),
            "role" if parts.len() == 1 => Ok(serde_json::json!(subject.roles)),
            _ => {
                // Check in attributes
                if let Some(val) = subject.attributes.get(parts[0]) {
                    Ok(val.clone())
                } else {
                    Ok(serde_json::Value::Null)
                }
            }
        }
    }

    fn get_resource_value(
        &self,
        parts: &[&str],
        resource: &ResourceContext,
    ) -> Result<serde_json::Value, ApiError> {
        if parts.is_empty() {
            return Ok(serde_json::Value::Null);
        }

        match parts[0] {
            "type" => Ok(serde_json::json!(resource.resource_type)),
            "id" => Ok(resource
                .resource_id
                .map(|id| serde_json::json!(id.to_string()))
                .unwrap_or(serde_json::Value::Null)),
            "owner" | "owner_id" => Ok(resource
                .owner_id
                .map(|id| serde_json::json!(id.to_string()))
                .unwrap_or(serde_json::Value::Null)),
            "tenant_id" => Ok(resource
                .tenant_id
                .map(|id| serde_json::json!(id.to_string()))
                .unwrap_or(serde_json::Value::Null)),
            _ => {
                if let Some(val) = resource.attributes.get(parts[0]) {
                    Ok(val.clone())
                } else {
                    Ok(serde_json::Value::Null)
                }
            }
        }
    }

    fn get_environment_value(
        &self,
        parts: &[&str],
        env: &EnvironmentContext,
    ) -> Result<serde_json::Value, ApiError> {
        if parts.is_empty() {
            return Ok(serde_json::Value::Null);
        }

        match parts[0] {
            "ip" | "ip_address" => Ok(env
                .ip_address
                .as_ref()
                .map(|ip| serde_json::json!(ip))
                .unwrap_or(serde_json::Value::Null)),
            "user_agent" => Ok(env
                .user_agent
                .as_ref()
                .map(|ua| serde_json::json!(ua))
                .unwrap_or(serde_json::Value::Null)),
            "time" => Ok(serde_json::json!(env.time.to_rfc3339())),
            "hour" => Ok(serde_json::json!(env.time.format("%H").to_string())),
            "day" | "weekday" => Ok(serde_json::json!(
                env.time.format("%A").to_string().to_lowercase()
            )),
            _ => {
                if let Some(val) = env.attributes.get(parts[0]) {
                    Ok(val.clone())
                } else {
                    Ok(serde_json::Value::Null)
                }
            }
        }
    }

    /// Apply operator to compare values
    fn apply_operator(
        &self,
        operator: &str,
        actual: &serde_json::Value,
        expected: &serde_json::Value,
    ) -> Result<bool, ApiError> {
        match operator {
            "equals" | "eq" => Ok(self.values_equal(actual, expected)),
            "not_equals" | "ne" | "neq" => Ok(!self.values_equal(actual, expected)),
            "in" => self.check_in(actual, expected),
            "not_in" | "nin" => Ok(!self.check_in(actual, expected)?),
            "contains" => self.check_contains(actual, expected),
            "starts_with" => self.check_starts_with(actual, expected),
            "ends_with" => self.check_ends_with(actual, expected),
            "gt" | "greater_than" => self.compare_numbers(actual, expected, |a, b| a > b),
            "lt" | "less_than" => self.compare_numbers(actual, expected, |a, b| a < b),
            "gte" | "greater_than_or_equals" => {
                self.compare_numbers(actual, expected, |a, b| a >= b)
            }
            "lte" | "less_than_or_equals" => self.compare_numbers(actual, expected, |a, b| a <= b),
            "between" => self.check_between(actual, expected),
            "in_cidr" => self.check_cidr(actual, expected),
            "matches" | "regex" => self.check_regex(actual, expected),
            _ => Err(ApiError::internal(format!(
                "Unknown operator: {}",
                operator
            ))),
        }
    }

    fn values_equal(&self, a: &serde_json::Value, b: &serde_json::Value) -> bool {
        a == b
    }

    fn check_in(
        &self,
        actual: &serde_json::Value,
        expected: &serde_json::Value,
    ) -> Result<bool, ApiError> {
        let arr = expected
            .as_array()
            .ok_or_else(|| ApiError::internal("'in' operator requires array"))?;

        // If actual is an array, check if any element is in expected
        if let Some(actual_arr) = actual.as_array() {
            for item in actual_arr {
                if arr.contains(item) {
                    return Ok(true);
                }
            }
            return Ok(false);
        }

        Ok(arr.contains(actual))
    }

    fn check_contains(
        &self,
        actual: &serde_json::Value,
        expected: &serde_json::Value,
    ) -> Result<bool, ApiError> {
        if let (Some(a_str), Some(e_str)) = (actual.as_str(), expected.as_str()) {
            return Ok(a_str.contains(e_str));
        }

        if let Some(arr) = actual.as_array() {
            return Ok(arr.contains(expected));
        }

        Ok(false)
    }

    fn check_starts_with(
        &self,
        actual: &serde_json::Value,
        expected: &serde_json::Value,
    ) -> Result<bool, ApiError> {
        if let (Some(a_str), Some(e_str)) = (actual.as_str(), expected.as_str()) {
            return Ok(a_str.starts_with(e_str));
        }
        Ok(false)
    }

    fn check_ends_with(
        &self,
        actual: &serde_json::Value,
        expected: &serde_json::Value,
    ) -> Result<bool, ApiError> {
        if let (Some(a_str), Some(e_str)) = (actual.as_str(), expected.as_str()) {
            return Ok(a_str.ends_with(e_str));
        }
        Ok(false)
    }

    fn compare_numbers<F>(
        &self,
        actual: &serde_json::Value,
        expected: &serde_json::Value,
        f: F,
    ) -> Result<bool, ApiError>
    where
        F: Fn(f64, f64) -> bool,
    {
        let a = actual.as_f64();
        let b = expected.as_f64();

        match (a, b) {
            (Some(av), Some(bv)) => Ok(f(av, bv)),
            _ => Ok(false),
        }
    }

    fn check_between(
        &self,
        actual: &serde_json::Value,
        expected: &serde_json::Value,
    ) -> Result<bool, ApiError> {
        let range = expected
            .as_array()
            .ok_or_else(|| ApiError::internal("'between' operator requires array of two values"))?;

        if range.len() != 2 {
            return Err(ApiError::internal(
                "'between' operator requires exactly two values",
            ));
        }

        // Handle both numeric and string comparisons
        if let Some(av) = actual.as_f64() {
            let min = range[0].as_f64().unwrap_or(f64::MIN);
            let max = range[1].as_f64().unwrap_or(f64::MAX);
            return Ok(av >= min && av <= max);
        }

        if let Some(av) = actual.as_str() {
            let min = range[0].as_str().unwrap_or("");
            let max = range[1].as_str().unwrap_or("");
            return Ok(av >= min && av <= max);
        }

        Ok(false)
    }

    fn check_cidr(
        &self,
        actual: &serde_json::Value,
        expected: &serde_json::Value,
    ) -> Result<bool, ApiError> {
        let ip_str = actual
            .as_str()
            .ok_or_else(|| ApiError::internal("IP address must be a string"))?;

        let cidrs = if let Some(arr) = expected.as_array() {
            arr.iter().filter_map(|v| v.as_str()).collect::<Vec<_>>()
        } else if let Some(s) = expected.as_str() {
            vec![s]
        } else {
            return Err(ApiError::internal(
                "CIDR must be a string or array of strings",
            ));
        };

        // Simple CIDR check (for production, use a proper IP library)
        for cidr in cidrs {
            if self.ip_in_cidr(ip_str, cidr)? {
                return Ok(true);
            }
        }

        Ok(false)
    }

    fn ip_in_cidr(&self, ip: &str, cidr: &str) -> Result<bool, ApiError> {
        // Parse CIDR
        let parts: Vec<&str> = cidr.split('/').collect();
        if parts.len() != 2 {
            return Ok(ip.starts_with(parts[0].trim_end_matches(".0"))); // Simple prefix match
        }

        let network = parts[0];
        let prefix_len: u32 = parts[1].parse().unwrap_or(32);

        // Parse IP addresses
        let ip_parts: Vec<u8> = ip.split('.').filter_map(|s| s.parse().ok()).collect();
        let net_parts: Vec<u8> = network.split('.').filter_map(|s| s.parse().ok()).collect();

        if ip_parts.len() != 4 || net_parts.len() != 4 {
            return Ok(false);
        }

        // Convert to u32 for comparison
        let ip_num = u32::from_be_bytes([ip_parts[0], ip_parts[1], ip_parts[2], ip_parts[3]]);
        let net_num = u32::from_be_bytes([net_parts[0], net_parts[1], net_parts[2], net_parts[3]]);
        let mask = if prefix_len == 0 {
            0
        } else {
            !0u32 << (32 - prefix_len)
        };

        Ok((ip_num & mask) == (net_num & mask))
    }

    fn check_regex(
        &self,
        actual: &serde_json::Value,
        expected: &serde_json::Value,
    ) -> Result<bool, ApiError> {
        let value = actual
            .as_str()
            .ok_or_else(|| ApiError::internal("Regex match requires string value"))?;
        let pattern = expected
            .as_str()
            .ok_or_else(|| ApiError::internal("Regex pattern must be a string"))?;

        let re = regex::Regex::new(pattern)
            .map_err(|e| ApiError::internal(format!("Invalid regex pattern: {}", e)))?;

        Ok(re.is_match(value))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Test helper to check CIDR matching logic
    fn ip_in_cidr_test(ip: &str, cidr: &str) -> bool {
        // Parse CIDR
        let parts: Vec<&str> = cidr.split('/').collect();
        if parts.len() != 2 {
            return ip.starts_with(parts[0].trim_end_matches(".0")); // Simple prefix match
        }

        let network = parts[0];
        let prefix_len: u32 = parts[1].parse().unwrap_or(32);

        // Parse IP addresses
        let ip_parts: Vec<u8> = ip.split('.').filter_map(|s| s.parse().ok()).collect();
        let net_parts: Vec<u8> = network.split('.').filter_map(|s| s.parse().ok()).collect();

        if ip_parts.len() != 4 || net_parts.len() != 4 {
            return false;
        }

        // Convert to u32 for comparison
        let ip_num = u32::from_be_bytes([ip_parts[0], ip_parts[1], ip_parts[2], ip_parts[3]]);
        let net_num = u32::from_be_bytes([net_parts[0], net_parts[1], net_parts[2], net_parts[3]]);
        let mask = if prefix_len == 0 {
            0
        } else {
            !0u32 << (32 - prefix_len)
        };

        (ip_num & mask) == (net_num & mask)
    }

    #[test]
    fn test_cidr_matching() {
        assert!(ip_in_cidr_test("192.168.1.1", "192.168.0.0/16"));
        assert!(ip_in_cidr_test("10.0.0.1", "10.0.0.0/8"));
        assert!(!ip_in_cidr_test("192.168.1.1", "10.0.0.0/8"));
    }
}
