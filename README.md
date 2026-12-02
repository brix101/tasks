# tasks

A to-do list you run from the terminal: a Rust refresher project that covers
CRUD (create, read, update, delete).

```sh
tasks add "Buy milk"        # Create
tasks list                  # Read
tasks edit 1 "Buy oat milk" # Update
tasks done 1                # Update
tasks delete 1              # Delete
```

During development, pass arguments after `--`:

```sh
cargo run -- add "Buy milk"
```

## Milestones

Each milestone works on its own before the next one starts. Commit after each.

- [ ] 1. Read the command from the terminal arguments (`std::env::args`, `match`)
- [ ] 2. `Task` and `TaskList` structs with add, list, edit, done and delete, in memory
- [ ] 3. Handle mistakes (`Result`, `?`): `tasks done 99` prints an error, no crash
- [ ] 4. Save to `tasks.json` with `serde` and `serde_json`
- [ ] 5. Replace the hand-written argument parsing with `clap`
- [ ] 6. Unit tests for `TaskList` (`cargo test`)

Stretch: `--done` / `--todo` filters, priorities or due dates, `anyhow` errors,
SQLite with `rusqlite`, `cargo install --path .`

## Commands

```sh
cargo run -- list   # run
cargo test          # test
cargo clippy        # lint
```
