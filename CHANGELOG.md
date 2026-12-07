# Changelog

## Unreleased

- `.arvumi` is now a TOML file (`[project] id = "..."`). `arvumi link` requires a
  project UUID; re-run it in directories linked with an earlier version.
- `arvumi preview-protection` shows, enables, disables and rotates weekly preview passwords.
- `arvumi environments` shows URLs on the deployment domain reported by the
  installation's `/api/platform`, so it works with any Arvumi installation.

## 0.1.2

Initial crates.io release candidate:

- Independently installable `arvumi` executable, without server dependencies.
- GitHub browser sign-in and API-key configuration.
- Deployments from connected Git repositories and streamed build logs.
- Project linking, repository grants, and project creation.
- Environment variables, custom domains, environments, and team management.
- Function resource settings and authenticated PostgreSQL tunnels.
- Package version output, first-use login defaults, and credential-safe config output.
