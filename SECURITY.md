# Security

This is an unaudited research project. Keep production data out of it. Only the latest commit on
`main` receives fixes.

[Report security problems privately](https://github.com/jiayaoqijia/qpack-rattle/security/advisories/new).
Include the revisions, instructions to reproduce the issue, the observed result and the expected result.
Use synthetic data. Never send live traffic, cookies, credentials or a memory dump.

Please report incorrect acceptance or rejection, a wrong field, a proof gap, or a successful build after
a change that should violate the contract. Identify the affected formula if possible. For issues specific to
[Rattle](https://github.com/anthropics/rattle/security) or [h3](https://github.com/hyperium/h3/security),
follow the upstream reporting instructions.

## Limits

A size limit covers the decoded field section. The decoder can still allocate space for a large intermediate
field before rejecting the section. The verification does not cover denial of service, traffic analysis,
HTTP semantics or use of never-index flags by intermediaries. See [SOUNDNESS.md](SOUNDNESS.md).
