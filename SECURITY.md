# Reporting a security issue in Orbit

Please keep vulnerability details out of public issues, pull requests, screenshots and CI logs. This project currently maintains development source on `main`. There is no supported binary release or backport schedule.

## Contact the maintainer

1. Check [Orbit's Security tab](https://github.com/bphau121020/orbit-ide/security). If **Report a vulnerability** is available, use it to submit a private report.
2. If private reporting is unavailable, [request a private contact channel](https://github.com/bphau121020/orbit-ide/issues/new?title=Private%20contact%20request&body=Please%20provide%20a%20private%20reporting%20channel.). Post only the request for contact. Do not name the affected component or describe the issue. Wait for a verified maintainer to arrange a private channel.

## What to send privately

Include the commit ID, OS and architecture, the permission or data boundary involved, the impact, and a minimal reproduction using a disposable profile and synthetic data. Mention any workaround you have verified. A report can be useful even without a proposed fix.

Never attach real keys, login codes, cookies, session databases, proprietary workspaces or unredacted traces. If a credential was exposed, revoke it with the issuer and replace it. Deleting the message alone leaves the credential usable.

## Maintainer response

Reproduce in isolation and determine which versions and data are affected. Give priority to unauthorized dispatch or spending, disclosure of credentials, execution without approval, cross-profile access and replay of uncertain file operations. Coordinate the fix, regression test and disclosure privately with the reporter. Publish remediation steps once it is safe to do so.
