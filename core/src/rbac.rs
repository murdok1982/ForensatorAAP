//! Role based access control.
//!
//! Authorization is always evaluated in the backend, never trusted from the UI.
//! Case visibility is explicit: being authenticated does not grant access to
//! every case. Administrators are the only role with global visibility.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Role {
    Administrator,
    Supervisor,
    Examiner,
    Analyst,
    Auditor,
    ReadOnly,
}

impl Role {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "ADMINISTRATOR" => Some(Role::Administrator),
            "SUPERVISOR" => Some(Role::Supervisor),
            "EXAMINER" => Some(Role::Examiner),
            "ANALYST" => Some(Role::Analyst),
            "AUDITOR" => Some(Role::Auditor),
            "READ_ONLY" => Some(Role::ReadOnly),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Role::Administrator => "ADMINISTRATOR",
            Role::Supervisor => "SUPERVISOR",
            Role::Examiner => "EXAMINER",
            Role::Analyst => "ANALYST",
            Role::Auditor => "AUDITOR",
            Role::ReadOnly => "READ_ONLY",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Permission {
    CreateCase,
    ReadCase,
    ModifyCase,
    ArchiveCase,
    SoftDeleteCase,
    RegisterEvidence,
    AcquireEvidence,
    AcquireSensitiveEvidence,
    AnalyzeEvidence,
    ExportReport,
    VerifyCustody,
    ViewAudit,
    ManageUsers,
    ManageKeys,
}

impl Permission {
    pub fn as_str(&self) -> &'static str {
        match self {
            Permission::CreateCase => "CREATE_CASE",
            Permission::ReadCase => "READ_CASE",
            Permission::ModifyCase => "MODIFY_CASE",
            Permission::ArchiveCase => "ARCHIVE_CASE",
            Permission::SoftDeleteCase => "SOFT_DELETE_CASE",
            Permission::RegisterEvidence => "REGISTER_EVIDENCE",
            Permission::AcquireEvidence => "ACQUIRE_EVIDENCE",
            Permission::AcquireSensitiveEvidence => "ACQUIRE_SENSITIVE_EVIDENCE",
            Permission::AnalyzeEvidence => "ANALYZE_EVIDENCE",
            Permission::ExportReport => "EXPORT_REPORT",
            Permission::VerifyCustody => "VERIFY_CUSTODY",
            Permission::ViewAudit => "VIEW_AUDIT",
            Permission::ManageUsers => "MANAGE_USERS",
            Permission::ManageKeys => "MANAGE_KEYS",
        }
    }
}

pub fn permissions_for(role: Role) -> &'static [Permission] {
    use Permission::*;
    match role {
        Role::Administrator => &[
            CreateCase,
            ReadCase,
            ModifyCase,
            ArchiveCase,
            SoftDeleteCase,
            RegisterEvidence,
            AcquireEvidence,
            AcquireSensitiveEvidence,
            AnalyzeEvidence,
            ExportReport,
            VerifyCustody,
            ViewAudit,
            ManageUsers,
            ManageKeys,
        ],
        Role::Supervisor => &[
            CreateCase,
            ReadCase,
            ModifyCase,
            ArchiveCase,
            SoftDeleteCase,
            RegisterEvidence,
            AcquireEvidence,
            AcquireSensitiveEvidence,
            AnalyzeEvidence,
            ExportReport,
            VerifyCustody,
            ViewAudit,
        ],
        Role::Examiner => &[
            CreateCase,
            ReadCase,
            ModifyCase,
            ArchiveCase,
            RegisterEvidence,
            AcquireEvidence,
            AcquireSensitiveEvidence,
            AnalyzeEvidence,
            ExportReport,
            VerifyCustody,
        ],
        Role::Analyst => &[
            ReadCase,
            AnalyzeEvidence,
            ExportReport,
            VerifyCustody,
            ViewAudit,
        ],
        Role::Auditor => &[ReadCase, VerifyCustody, ViewAudit, ExportReport],
        Role::ReadOnly => &[ReadCase],
    }
}

pub fn role_allows(role: Role, permission: Permission) -> bool {
    permissions_for(role).contains(&permission)
}

#[derive(Debug, Clone, Copy)]
pub struct CaseAccess {
    pub role: Role,
    pub is_member: bool,
    pub is_case_owner: bool,
}

/// A user may act on a case only when the role grants the permission AND the
/// user is explicitly attached to the case (owner or member). Administrators
/// are the only exception.
pub fn authorize_case(access: CaseAccess, permission: Permission) -> bool {
    if access.role == Role::Administrator {
        return true;
    }
    if !role_allows(access.role, permission) {
        return false;
    }
    access.is_member || access.is_case_owner
}

pub fn authorize_global(role: Role, permission: Permission) -> bool {
    role_allows(role, permission)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_only_cannot_write() {
        assert!(role_allows(Role::ReadOnly, Permission::ReadCase));
        assert!(!role_allows(Role::ReadOnly, Permission::ModifyCase));
        assert!(!role_allows(Role::ReadOnly, Permission::AcquireEvidence));
    }

    #[test]
    fn analyst_cannot_acquire_or_modify() {
        assert!(role_allows(Role::Analyst, Permission::AnalyzeEvidence));
        assert!(!role_allows(Role::Analyst, Permission::AcquireEvidence));
        assert!(!role_allows(Role::Analyst, Permission::ModifyCase));
    }

    #[test]
    fn non_admin_needs_case_membership() {
        let outsider = CaseAccess {
            role: Role::Examiner,
            is_member: false,
            is_case_owner: false,
        };
        assert!(!authorize_case(outsider, Permission::ReadCase));

        let member = CaseAccess {
            is_member: true,
            ..outsider
        };
        assert!(authorize_case(member, Permission::ReadCase));
    }

    #[test]
    fn admin_has_global_access() {
        let admin = CaseAccess {
            role: Role::Administrator,
            is_member: false,
            is_case_owner: false,
        };
        assert!(authorize_case(admin, Permission::ReadCase));
        assert!(authorize_case(admin, Permission::ManageUsers));
    }

    #[test]
    fn auditor_cannot_modify_even_as_member() {
        let auditor = CaseAccess {
            role: Role::Auditor,
            is_member: true,
            is_case_owner: false,
        };
        assert!(authorize_case(auditor, Permission::ViewAudit));
        assert!(!authorize_case(auditor, Permission::ModifyCase));
    }
}
