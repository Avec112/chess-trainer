## Language

Write all code (identifiers, comments, commit messages) and documentation in English.

## Agent skills

### Issue tracker

Issues and specs live in GitHub Issues for `Avec112/chess-trainer`, via the `gh` CLI. See `docs/agents/issue-tracker.md`.

### Triage labels

The five default labels: `needs-triage`, `needs-info`, `ready-for-agent`, `ready-for-human`, `wontfix`. See `docs/agents/triage-labels.md`.

### Domain docs

Single-context: one `GLOSSARY.md` and `docs/adr/` at the repo root. See `docs/agents/domain.md`.

## Working beside the owner

The owner tests the app with `npm run tauri dev` in `~/projects/chess-trainer`, and it reloads when a file there changes. So:

- Change code only in the worktree `~/projects/chess-trainer-claude`, on a branch from `main`. If it is missing, make it with `git worktree add` and run `npm ci`.
- Run your app from there, with its own port and data, and as a process group of its own:

  ```sh
  XDG_DATA_HOME=<temporary folder> setsid npm run tauri dev -- --config '{"build":{"beforeDevCommand":"npm run dev -- --port 1421","devUrl":"http://localhost:1421"}}'
  ```

- Stop only that process group. Never use `pkill` with a pattern that fits the owner's app too.
- Before you bring changes into `~/projects/chess-trainer`, check whether the owner's app is running. If it is, say what will happen and wait for an OK: a change in `src/` reloads the page, one in Rust restarts the app, and a new migration changes the database, so the owner should quit first.
