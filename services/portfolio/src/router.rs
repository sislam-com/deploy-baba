use rusqlite::Connection;
use service_protocol::{ServiceRequest, ServiceResponse};
use std::sync::{Arc, Mutex};
use tracing::error;

use crate::handlers;

const JOBS_PREFIX: &str = "/api/v1/portfolio/jobs/";
const CHALLENGES_PREFIX: &str = "/api/v1/portfolio/challenges/";

/// Returns the single path segment following `prefix`, e.g.
/// `/api/v1/portfolio/jobs/acme` with prefix `/api/v1/portfolio/jobs/` → `Some("acme")`.
///
/// Returns `None` when the path does not start with `prefix`, the segment is
/// empty (trailing slash), or the remainder contains further `/` segments.
fn slug_after<'a>(path: &'a str, prefix: &str) -> Option<&'a str> {
    path.strip_prefix(prefix)
        .filter(|slug| !slug.is_empty() && !slug.contains('/'))
}

pub async fn route(db: &Arc<Mutex<Connection>>, req: ServiceRequest) -> ServiceResponse {
    let path = req.path.as_str();
    let method = req.method.as_str();

    match (method, path) {
        ("GET", "/api/v1/portfolio/jobs") => handlers::jobs::list_jobs(db).await,
        ("GET", p) if slug_after(p, JOBS_PREFIX).is_some() => {
            let slug = slug_after(p, JOBS_PREFIX).unwrap_or_default();
            handlers::jobs::get_job(db, slug).await
        }
        ("GET", "/api/v1/portfolio/competencies") => {
            handlers::competencies::list_competencies(db).await
        }
        ("GET", "/api/v1/portfolio/about") => handlers::about::list_about(db).await,
        ("GET", "/api/v1/portfolio/social-links") => {
            handlers::social_links::list_social_links(db).await
        }
        ("GET", "/api/v1/portfolio/resume") => handlers::resume::get_resume(db).await,
        ("GET", "/api/v1/portfolio/challenges") => handlers::challenges::list_challenges(db).await,
        ("GET", p) if slug_after(p, CHALLENGES_PREFIX).is_some() => {
            let slug = slug_after(p, CHALLENGES_PREFIX).unwrap_or_default();
            handlers::challenges::get_challenge(db, slug).await
        }
        _ => {
            error!(method = %method, path = %path, "unknown route");
            ServiceResponse::error(404, "not found")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slug_after_extracts_single_segment() {
        assert_eq!(
            slug_after("/api/v1/portfolio/jobs/senior-engineer-acme", JOBS_PREFIX),
            Some("senior-engineer-acme")
        );
        assert_eq!(
            slug_after("/api/v1/portfolio/challenges/zero-cost", CHALLENGES_PREFIX),
            Some("zero-cost")
        );
    }

    #[test]
    fn slug_after_rejects_non_matching_paths() {
        // The old match arm compared against this literal; it must not be special.
        assert_eq!(slug_after("/api/v1/portfolio/jobs", JOBS_PREFIX), None);
        assert_eq!(slug_after("/api/v1/portfolio/jobs/", JOBS_PREFIX), None);
        assert_eq!(slug_after("/api/v1/portfolio/jobs/a/b", JOBS_PREFIX), None);
        assert_eq!(slug_after("/api/v1/portfolio/about", JOBS_PREFIX), None);
        assert_eq!(
            slug_after("/api/v1/portfolio/challenges/x", JOBS_PREFIX),
            None
        );
    }
}
