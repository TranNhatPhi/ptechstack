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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RbacAction {
    ViewResults,
    CreateTask,
    SyncAdapters,
    SubmitReview,
    ApproveTask,
    ManagePacks,
    ManageWorkspace,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum RbacError {
    #[error("Role '{role:?}' is not permitted to perform action '{action:?}'")]
    PermissionDenied {
        role: WorkspaceRole,
        action: RbacAction,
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
}
