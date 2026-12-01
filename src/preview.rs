use clap::{Args, Subcommand};
use serde::Deserialize;

#[derive(Args)]
pub struct ProjectArg {
    /// Project ID (optional, reads from .arvumi file if exists)
    #[arg(long)]
    project: Option<String>,
}

#[derive(Subcommand)]
pub enum Action {
    /// Show whether protection is on and the current password
    Show {
        #[command(flatten)]
        project: ProjectArg,
        /// Print the raw JSON response
        #[arg(long)]
        json: bool,
    },
    /// Require a password for every non-production deployment
    Enable {
        #[command(flatten)]
        project: ProjectArg,
    },
    /// Make non-production deployments public again
    Disable {
        #[command(flatten)]
        project: ProjectArg,
    },
    /// Replace the password now; anyone signed in to a preview must re-enter it
    Rotate {
        #[command(flatten)]
        project: ProjectArg,
    },
}

#[derive(Deserialize)]
struct Protection {
    enabled: bool,
    password: Option<String>,
    rotates_at: Option<chrono::DateTime<chrono::Utc>>,
    can_manage: bool,
}

/// The HTTP method and path suffix for an action.
fn request(action: &Action) -> (reqwest::Method, &'static str, Option<serde_json::Value>) {
    match action {
        Action::Show { .. } => (reqwest::Method::GET, "", None),
        Action::Enable { .. } => (
            reqwest::Method::PUT,
            "",
            Some(serde_json::json!({"enabled": true})),
        ),
        Action::Disable { .. } => (
            reqwest::Method::PUT,
            "",
            Some(serde_json::json!({"enabled": false})),
        ),
        Action::Rotate { .. } => (reqwest::Method::POST, "/rotate", None),
    }
}

fn describe(protection: &Protection) -> String {
    match (&protection.password, protection.rotates_at) {
        (Some(password), Some(rotates)) if protection.enabled => format!(
            "Preview protection: on\nPassword: {password}\nRotates: {}",
            rotates
                .with_timezone(&chrono::Local)
                .format("%a %b %-d %Y, %H:%M %Z")
        ),
        _ if protection.enabled => {
            "Preview protection: on, but no password is available; run `arvumi preview-protection rotate`".into()
        }
        _ => "Preview protection: off".into(),
    }
}

pub async fn run(action: Action) -> eyre::Result<()> {
    let (Action::Show { project, .. }
    | Action::Enable { project }
    | Action::Disable { project }
    | Action::Rotate { project }) = &action;
    let project = project
        .project
        .clone()
        .or_else(super::read_project_link)
        .ok_or_else(|| eyre::eyre!("Use --project or run 'arvumi link <project-id>' first"))?;
    let project = uuid::Uuid::parse_str(&project)
        .map_err(|_| eyre::eyre!("Project ID must be a UUID, got {project:?}"))?;
    let config = super::load_config()?;
    let (method, suffix, body) = request(&action);
    let url = format!(
        "{}/api/projects/{project}/preview-protection{suffix}",
        config.api_url.trim_end_matches('/')
    );
    let mut request = reqwest::Client::new().request(method, url).header(
        reqwest::header::AUTHORIZATION,
        super::require_auth_header(&config),
    );
    if let Some(body) = body {
        request = request.json(&body);
    }
    let response = request.send().await?;
    let status = response.status();
    let text = response.text().await?;
    eyre::ensure!(status.is_success(), "{status}: {text}");
    if matches!(action, Action::Show { json: true, .. }) {
        println!("{text}");
        return Ok(());
    }
    let protection: Protection = serde_json::from_str(&text)?;
    {
        println!("{}", describe(&protection));
        if matches!(action, Action::Show { .. }) && !protection.can_manage {
            println!("You can view but not change preview protection for this project.");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn project() -> ProjectArg {
        ProjectArg { project: None }
    }
    #[test]
    fn actions_map_to_endpoints() {
        let cases = [
            (
                Action::Show {
                    project: project(),
                    json: false,
                },
                "GET",
                "",
                None,
            ),
            (
                Action::Enable { project: project() },
                "PUT",
                "",
                Some(serde_json::json!({"enabled": true})),
            ),
            (
                Action::Disable { project: project() },
                "PUT",
                "",
                Some(serde_json::json!({"enabled": false})),
            ),
            (
                Action::Rotate { project: project() },
                "POST",
                "/rotate",
                None,
            ),
        ];
        for (action, method, suffix, body) in cases {
            let (m, s, b) = request(&action);
            assert_eq!((m.as_str(), s, b), (method, suffix, body));
        }
    }
    #[test]
    fn output_names_password_and_rotation() {
        let on = Protection {
            enabled: true,
            password: Some("abcd-efgh-jkmn-pqrs".into()),
            rotates_at: Some("2026-12-07T00:00:00Z".parse().unwrap()),
            can_manage: true,
        };
        let text = describe(&on);
        assert!(text.contains("Password: abcd-efgh-jkmn-pqrs"));
        assert!(text.contains("Rotates: "));
        let off = Protection {
            enabled: false,
            password: None,
            rotates_at: None,
            can_manage: true,
        };
        assert_eq!(describe(&off), "Preview protection: off");
    }
}
