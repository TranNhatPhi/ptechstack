use ptechstack_core::TaskRun;
use ptechstack_eval::EvaluationReport;
use tokio_postgres::{Client, NoTls};

/// Pure-Rust PostgreSQL repository synced against `migrations/001_initial_schema.sql`.
pub struct PostgresRepo {
    client: Client,
}

impl PostgresRepo {
    pub async fn connect(database_url: &str) -> Result<Self, String> {
        let (client, connection) = tokio_postgres::connect(database_url, NoTls)
            .await
            .map_err(|e| format!("Failed to connect to PostgreSQL: {e}"))?;

        tokio::spawn(async move {
            if let Err(err) = connection.await {
                eprintln!("PostgreSQL background connection error: {err}");
            }
        });

        Ok(Self { client })
    }

    pub async fn ping(&self) -> bool {
        self.client.simple_query("SELECT 1").await.is_ok()
    }

    async fn ensure_project(&self, project_slug: &str, project_name: &str) -> Result<String, String> {
        self.client
            .execute(
                "INSERT INTO organizations (slug, name) VALUES ('default', 'Default Organization') ON CONFLICT (slug) DO NOTHING",
                &[],
            )
            .await
            .map_err(|e| format!("ensure_org error: {e}"))?;

        let org_row = self
            .client
            .query_one("SELECT id::text FROM organizations WHERE slug = 'default'", &[])
            .await
            .map_err(|e| format!("fetch_org error: {e}"))?;
        let org_id: String = org_row.get(0);

        let proj_row = self
            .client
            .query_one(
                "INSERT INTO projects (organization_id, slug, name) \
                 VALUES ($1::uuid, $2, $3) \
                 ON CONFLICT (organization_id, slug) DO UPDATE SET name = EXCLUDED.name \
                 RETURNING id::text",
                &[&org_id, &project_slug, &project_name],
            )
            .await
            .map_err(|e| format!("ensure_project error: {e}"))?;

        Ok(proj_row.get(0))
    }

    pub async fn upsert_task(&self, run: &TaskRun, tier: &str) -> Result<(), String> {
        let project_id = self
            .ensure_project(&run.contract.project_id, &run.contract.project_id)
            .await?;

        let workflow_slug = run
            .contract
            .workflow_id
            .as_deref()
            .unwrap_or("feature-development");
        let safe_tier = match tier {
            "quick" | "strict" => tier,
            _ => "standard",
        };
        let constraints_json =
            serde_json::to_string(&run.contract.constraints).unwrap_or_else(|_| "[]".to_string());
        let criteria_json = serde_json::to_string(&run.contract.acceptance_criteria)
            .unwrap_or_else(|_| "[]".to_string());
        let state_str = format!("{:?}", run.state).to_uppercase();

        self.client
            .execute(
                "INSERT INTO tasks \
                 (project_id, task_key, workflow_slug, tier, title, objective, constraints, acceptance_criteria, state, plan_approved) \
                 VALUES ($1::uuid, $2, $3, $4, $5, $6, $7::jsonb, $8::jsonb, $9, $10) \
                 ON CONFLICT (project_id, task_key) DO UPDATE \
                 SET state = EXCLUDED.state, plan_approved = EXCLUDED.plan_approved, updated_at = NOW()",
                &[
                    &project_id,
                    &run.contract.task_id,
                    &workflow_slug,
                    &safe_tier,
                    &run.contract.title,
                    &run.contract.objective,
                    &constraints_json,
                    &criteria_json,
                    &state_str,
                    &run.plan_approved,
                ],
            )
            .await
            .map_err(|e| format!("upsert_task error: {e}"))?;

        Ok(())
    }

    pub async fn record_evaluation(
        &self,
        project_slug: &str,
        report: &EvaluationReport,
    ) -> Result<(), String> {
        let project_id = self.ensure_project(project_slug, project_slug).await?;
        let dimensions_json =
            serde_json::to_string(&report.dimensions).unwrap_or_else(|_| "[]".to_string());
        let total_score = report.total_score as i32;
        let max_score = report.max_score as i32;

        self.client
            .execute(
                "INSERT INTO evaluations (project_id, total_score, max_score, grade, dimensions) \
                 VALUES ($1::uuid, $2, $3, $4, $5::jsonb)",
                &[
                    &project_id,
                    &total_score,
                    &max_score,
                    &report.grade,
                    &dimensions_json,
                ],
            )
            .await
            .map_err(|e| format!("record_evaluation error: {e}"))?;

        Ok(())
    }

    pub async fn record_audit(
        &self,
        actor: &str,
        role: &str,
        action: &str,
        target: &str,
        outcome: &str,
        details: &str,
    ) -> Result<(), String> {
        self.client
            .execute(
                "INSERT INTO audit_logs (actor, role, action, target, outcome, details) \
                 VALUES ($1, $2, $3, $4, $5, $6)",
                &[&actor, &role, &action, &target, &outcome, &details],
            )
            .await
            .map_err(|e| format!("record_audit error: {e}"))?;

        Ok(())
    }
}
