---
name: durability-review
description: Review a diff that touches the engine, store, sandbox, githost or migrations for crash-safety bugs. Use before approving any such change.
---
# Durability review
For each side effect in the diff, answer with file and line:
1. Where is intent recorded before it happens?
2. If the process dies right after it, what does the next worker do?
3. Can it happen twice? If so, why is that harmless?
4. Is every write fenced by `lease_epoch`, in the same transaction as its event?
5. Can a stale worker still affect the current workspace or GitHub?
6. Which test in `make crash` proves this?

Report every question with no answer as a blocking finding. Do not fix code; report it to the author.
