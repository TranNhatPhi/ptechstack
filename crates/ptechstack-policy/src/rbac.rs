use thiserror::Error;

/// Organization workspace roles from Ptechstack security architecture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkspaceRole {
    Owner,
    Admin,
    Developer,
    Reviewer,
    Viewer,
}

/// Distinguishes human users from isolated service, worker, and publisher identities.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrincipalKind {
    User,
    Service,
    Worker,
    Publisher,
}

/// Multi-tenant resource boundary for org- and project-scoped authorization.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ResourceScope {
    pub org_id: Option<String>,
    pub project_id: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RbacAction {
    ViewResults,
    CreateTask,
    SyncAdapters,
    SubmitReview,
    ApproveTask,
    ManagePacks,
    ManageWorkspace,
    ExecuteWorkerJob,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum RbacError {
    #[error("Role '{role:?}' is not permitted to perform action '{action:?}'")]
    PermissionDenied {
        role: WorkspaceRole,
        action: RbacAction,
    },

    #[error("Principal kind '{kind:?}' is not permitted to perform action '{action:?}'")]
    PrincipalKindDenied {
        kind: PrincipalKind,
        action: RbacAction,
    },

    #[error("Cross-tenant access denied: principal scope '{principal_scope}' cannot access target '{target_scope}'")]
    CrossTenantAccessDenied {
        principal_scope: String,
        target_scope: String,
    },
}

pub struct RbacEnforcer;

impl RbacEnforcer {
    pub fn check(role: WorkspaceRole, action: RbacAction) -> Result<(), RbacError> {
        let allowed = match role {
            WorkspaceRole::Owner => true,
            WorkspaceRole::Admin => !matches!(action, RbacAction::ManageWorkspace),
            WorkspaceRole::Developer => matches!(
                action,
                RbacAction::ViewResults
                    | RbacAction::CreateTask
                    | RbacAction::SyncAdapters
                    | RbacAction::ManagePacks
                    | RbacAction::ExecuteWorkerJob
            ),
            WorkspaceRole::Reviewer => matches!(
                action,
                RbacAction::ViewResults | RbacAction::SubmitReview | RbacAction::ApproveTask
            ),
            WorkspaceRole::Viewer => matches!(action, RbacAction::ViewResults),
        };

        if allowed {
            Ok(())
        } else {
            Err(RbacError::PermissionDenied { role, action })
        }
    }

    /// Enforces principal-kind separation, role RBAC, and multi-tenant org/project resource boundaries.
    pub fn check_scoped(
        kind: PrincipalKind,
        role: WorkspaceRole,
        principal_scope: &ResourceScope,
        action: RbacAction,
        target_scope: &ResourceScope,
    ) -> Result<(), RbacError> {
        // 1. Principal-kind least privilege (e.g., Worker principals cannot approve tasks or manage workspace).
        let kind_allowed = match kind {
            PrincipalKind::User | PrincipalKind::Service => true,
            PrincipalKind::Worker => matches!(
                action,
                RbacAction::ExecuteWorkerJob | RbacAction::ViewResults
            ),
            PrincipalKind::Publisher => {
                matches!(action, RbacAction::ManagePacks | RbacAction::ViewResults)
            }
        };
        if !kind_allowed {
            return Err(RbacError::PrincipalKindDenied { kind, action });
        }

        // 2. Role permission check.
        Self::check(role, action)?;

        // 3. Organization isolation check.
        if let (Some(p_org), Some(t_org)) = (&principal_scope.org_id, &target_scope.org_id) {
            if !p_org.eq_ignore_ascii_case(t_org) {
                return Err(RbacError::CrossTenantAccessDenied {
                    principal_scope: format!("org:{p_org}"),
                    target_scope: format!("org:{t_org}"),
                });
            }
        }

        // 4. Project isolation check when both scopes specify a project.
        if let (Some(p_proj), Some(t_proj)) =
            (&principal_scope.project_id, &target_scope.project_id)
        {
            if !p_proj.eq_ignore_ascii_case(t_proj) {
                return Err(RbacError::CrossTenantAccessDenied {
                    principal_scope: format!("project:{p_proj}"),
                    target_scope: format!("project:{t_proj}"),
                });
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enforces_role_permission_boundaries() {
        assert!(RbacEnforcer::check(WorkspaceRole::Owner, RbacAction::ManageWorkspace).is_ok());
        assert!(RbacEnforcer::check(WorkspaceRole::Reviewer, RbacAction::ApproveTask).is_ok());
        assert!(RbacEnforcer::check(WorkspaceRole::Developer, RbacAction::CreateTask).is_ok());

        assert!(matches!(
            RbacEnforcer::check(WorkspaceRole::Viewer, RbacAction::ApproveTask),
            Err(RbacError::PermissionDenied { .. })
        ));
        assert!(matches!(
            RbacEnforcer::check(WorkspaceRole::Developer, RbacAction::ManageWorkspace),
            Err(RbacError::PermissionDenied { .. })
        ));
    }

    #[test]
    fn enforces_cross_tenant_and_worker_principal_isolation() {
        let org_a = ResourceScope {
            org_id: Some("org-alpha".to_string()),
            project_id: Some("proj-1".to_string()),
        };
        let org_b = ResourceScope {
            org_id: Some("org-beta".to_string()),
            project_id: Some("proj-2".to_string()),
        };

        // Developer in Org A CANNOT view or mutate tasks in Org B
        assert!(matches!(
            RbacEnforcer::check_scoped(
                PrincipalKind::User,
                WorkspaceRole::Developer,
                &org_a,
                RbacAction::ViewResults,
                &org_b
            ),
            Err(RbacError::CrossTenantAccessDenied { .. })
        ));

        // Same org & project succeeds
        assert!(RbacEnforcer::check_scoped(
            PrincipalKind::User,
            WorkspaceRole::Developer,
            &org_a,
            RbacAction::CreateTask,
            &org_a
        )
        .is_ok());

        // Worker principal CAN execute worker jobs, CANNOT approve tasks even if given Reviewer/Owner role
        assert!(RbacEnforcer::check_scoped(
            PrincipalKind::Worker,
            WorkspaceRole::Developer,
            &org_a,
            RbacAction::ExecuteWorkerJob,
            &org_a
        )
        .is_ok());
        assert!(matches!(
            RbacEnforcer::check_scoped(
                PrincipalKind::Worker,
                WorkspaceRole::Owner,
                &org_a,
                RbacAction::ApproveTask,
                &org_a
            ),
            Err(RbacError::PrincipalKindDenied { .. })
        ));
    }
}
