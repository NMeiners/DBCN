# Security Policy

DBCN nodes run on end-user machines, so preserving confidentiality, integrity, and availability is critical. Please follow the policy below when reporting vulnerabilities or suspicious behavior.

## Supported versions

Only the latest commit on `main` receives security updates. If you run a fork or downstream build, we encourage you to stay current with the upstream spec and code.

## Reporting a vulnerability

1. **Do not open a public issue.** Email `security@dbcn.example` with:
   - A detailed description of the issue and potential impact.
   - Steps to reproduce, including host OS and configuration snippets.
   - Any proof-of-concept code or logs (encrypt if the data is sensitive).
2. Expect an acknowledgment within **3 business days**.
3. We aim to provide a remediation plan or fix within **14 days**, depending on severity.

## Responsible disclosure

- Please give us time to investigate and release a fix before discussing details publicly.
- If the issue affects other parts of the ecosystem (e.g., the control plane), we will coordinate with the relevant owners.

## Hardening guidelines

While waiting for a fix you can:

- Disable optional networking features (`network.enable_sync = false`) if the vulnerability is related to remote interaction.
- Reduce `max_concurrent_containers` to zero to pause task execution while still allowing telemetry and updates.
- Monitor logs under `dbcn_root/logs/` for unexpected activity.

Thank you for helping keep the network safe!
