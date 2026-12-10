# Security policy

## Supported versions

dq is a prerelease without published versions yet: report against the latest `main`.

## Reporting a vulnerability

Please **do not open a public issue**. Report privately via [GitHub private vulnerability reporting](https://github.com/mikekosulin/dq/security/advisories/new) (Security tab → *Report a vulnerability*).

Include what you need to reproduce it: the commit or version (`dq --version`), OS, the command and input, and what an attacker gains. Reproduce it against a real dq build first: speculative or unverified reports, AI-generated or not, are closed ([AI_POLICY.md](AI_POLICY.md#security-reports)).

What to expect:

- an acknowledgement within 3 business days;
- an assessment and a fix plan within 14 days;
- a fix and a GitHub Security Advisory crediting you (unless you prefer otherwise).

## Scope

In scope — anything where dq itself harms the machine it runs on or the people and agents using it, for example:

- a crafted docset or pack that makes dq write outside its data directory, run code, or exhaust the machine;
- documentation content that reaches an AI agent (through MCP or copied context) with hidden instructions dq should have stripped, once that path exists;
- the web server or MCP server reachable beyond localhost without being asked to, once they exist;
- dq sending anything about you or your queries over the network.

Out of scope: mistakes in the documentation itself (report those to its authors or to DevDocs) and issues that need an already compromised machine.
