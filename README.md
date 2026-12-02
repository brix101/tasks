# tasks

A to-do list you run in the terminal: a Rust refresher project that covers
CRUD (create, read, update, delete). It shows a menu and keeps running until
you choose Exit.

```
1) Add task
2) List tasks
3) Edit task
4) Mark task done
5) Delete task
6) Exit
Choose: 1
Title: Buy milk
Added task 1
```

```sh
cargo run      # start the menu
cargo test     # test
cargo clippy   # lint
```

Quit with the Exit option, ctrl+d (end of input) or ctrl+c.

## Milestones

Each milestone works on its own before the next one starts. Commit after each.

- [x] 1. Menu loop: show the options, read a choice, repeat until Exit
      (`loop`, `stdin().read_line`, `match`)
- [x] 2. `Task` and `TaskList` structs with add, list, edit, done and delete, in memory
- [x] 3. Handle mistakes (`Result`, `?`): a bad choice or a missing ID prints a message, no crash
- [x] 4. Save to `tasks.json` with `serde` and `serde_json`
- [ ] 5. Arrow-key menus and prompts with `dialoguer`
- [ ] 6. Unit tests for `TaskList` (`cargo test`) — started, 2 tests so far

Stretch: show only done / not-done tasks, priorities or due dates,
~~"Delete task 1? (y/n)" confirmation~~ (done), `anyhow` errors, SQLite with `rusqlite`,
`cargo install --path .`
