# ODD: Organic-Driven Development

ODD is Hatboo's own development protocol: it scales process to the real size,
uncertainty and risk of a change instead of applying a fixed pipeline.

## The loop

1. **Authorization** - a question is not authorization to edit. Only an
   imperative ("add", "fix", "refactor") authorizes a change.
2. **Explore in proportion** - read only the code related to the change.
3. **Classify** - by understanding, risk and resumability, not file count:
   - *Small*: understood, contained risk, resumable from request + diff.
   - *Large*: multi-session, external waits, or touches money, permissions,
     user data or migrations.
4. **One document for large work** - `odd/tasks/<feature>.md` with specs
   (`S#`), tasks (`T#`) and a log (`L#`).
5. **Preserve the user's exact words** in specs (UI labels, error messages,
   acceptance criteria).
6. **Pass documents by reference** to subagents, never paraphrased.
7. **Test first when meaningful** - RED, GREEN, REFACTOR.
8. **Close with a verified report** - what was done, what was verified, what
   passed, what failed, what remains.

## CLI

```powershell
hatboo odd classify "change the invoice rounding"
hatboo odd new export-csv --request "..." --spec "..."
hatboo odd list
hatboo odd show export-csv
hatboo odd spec export-csv "The button says \"Export CSV\""
hatboo odd task export-csv --specs S1,S2 "GET /tasks/export endpoint"
hatboo odd log export-csv "separator changed to ;"
hatboo odd done export-csv T1 --commit a1b2c3d
```

Documents live in `odd/tasks`. `HATBOO_ODD=0` disables the system-prompt
injection; `HATBOO_ODD_DIR` changes the directory.
