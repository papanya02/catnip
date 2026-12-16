# Security Policy

## Current status

CATNIP is under active initial development. It is **not currently suitable for storing real secrets**. The repository does not yet contain a complete vault implementation and has not undergone an independent security audit.

Do not submit real passwords, API keys, private keys, recovery material or personal data in GitHub issues.

## Reporting a vulnerability

Please do not publish exploitable details in a public issue. Use GitHub's private vulnerability reporting for this repository when enabled. If private reporting is unavailable, contact the repository maintainer through a private channel and provide:
- affected commit or release;
- impact and preconditions;
- minimal reproduction steps;
- suggested mitigation, if known.

Do not include real credentials or user vault contents.

## Security claims

A feature is considered implemented only when its code, tests and documented threat assumptions are present. A passing test suite is not an independent audit. Do not describe CATNIP or LOOM as audited unless a genuine independent audit has been completed and published.

## Supported versions

There are no stable releases yet. Security fixes and release support policy will be established before the first stable release.
