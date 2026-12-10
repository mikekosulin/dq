# AI policy

Use any AI tool or model you like, or none. You don't have to say whether you used one or which. dq itself is developed with AI assistance, so the bar is the same for everyone: we judge the result, not the tool.

What we do ask is that a human stands behind every contribution. That human is you.

## Pull requests

- you understand every line you submit, and can explain and defend it in review without going back to the tool;
- you ran `make check` locally (format, clippy, tests), and tried the change yourself;
- new behaviour comes with a test written first; the project is developed test-first;
- one topic per PR: no drive-by rewrites, renames or reformatting the change doesn't need;
- the description says, in your own words, what changed, why, and how you tested it;
- answers to review comments come from you, not pasted from a chat.

## Issues and discussions

Describe what you saw yourself: the command, the output, the version (`dq --version`). Don't paste unverified AI output: a generated analysis of a bug you haven't reproduced, invented flags, a summary of code nobody read. If a tool's output helps, quote the relevant part and say what you checked.

## Security reports

Reports go through [SECURITY.md](SECURITY.md). A report must be reproduced against a real dq build, with the version, the exact steps and what you observed. "This code looks like it could be vulnerable" is not a report; speculative or hallucinated reports are closed without a detailed answer.

## What maintainers do with slop

Maintainers may close, without long discussion, a PR or issue that is low-effort, untested, unverified, or that its author can't explain. One opened by an agent that no human reviewed first counts as unverified. That is not a judgement of you; it is how a small project keeps time for real work. You are welcome to come back with a reworked version.

Repeated slop after that falls under the [Code of Conduct](CODE_OF_CONDUCT.md) and may lead to a block from the repository.
