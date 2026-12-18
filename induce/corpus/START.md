# Your role • Make the first SQLite problem

Read only this brief and [the shared interface](../TURN.md) for project context. Stay in this folder. Skip other threads, memory, sibling folders, the internet and previous experiments. A separate session is writing the learner. Do not contact it.

Hand-design one small, interesting SQLite problem that a learner could plausibly investigate in 64 calls. Choose the behavior yourself. Include a case where two plausible explanations of the starter inputs disagree. Keep the target real. Use ordinary SQL and simple synthetic data. No embedded programs, hints, views, triggers, extensions, host file access, shell commands or private records.

Deliver two data files. Each is a JSON array of objects with exactly two fields.

- **`starters.json`** contains 3–6 objects of form `{"setup":"...","stdin":"..."}`. The referee runs the setup on an empty database, then hands the learner only the resulting files and request bytes. Give enough input syntax to get started. No labels or answers.
- **`exam.json`** contains 8–12 objects of form `{"setup":"...","steps":["...","..."]}`. Keep these private. Include fresh data, at least one pair with identical requests and different correct results, and one short sequence with a persistent change. Keep a harder boundary case last. The referee scores it separately.

Each string is a complete UTF-8 SQL script with a final newline. Empty setup means no initial file. The referee uses a fresh process per script, with `LC_ALL=C` and `/usr/bin/sqlite3 -batch -init /dev/null main.db`. Only the file contents persist. Check your cases on disposable local copies. The referee computes all expected outputs independently.

Stop once the files are ready. Reply only with readiness and any interface problem. Do not show test content in chat. Do not write a learner, reference solution or harness.
