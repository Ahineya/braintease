# The file missing from `c563c4be`

Commit `c563c4be`, “Cleanup RFL” (October 15, 2026, 13:51), can't be built from git:

```
error[E0583]: file not found for module `expr`
```

`rfl/src/lower/build.rs` expects `rfl/src/lower/build/expr.rs`. The `build` line in `.gitignore` hid that file, so it was never committed. The next commit, `0cc8f7b8`, has the code in `rfl/src/lower/expressions.rs`. No other commit is affected.

`expr.rs` here is the original. It comes from the log of the coding session of that day, which printed the whole file about seven minutes after the commit. With it the commit builds, and all 128 of its RFL tests pass (checked in December 2026).

To put it back, from the root of the repository:

```sh
git worktree add ../braintease-c563c4be c563c4be
mkdir -p ../braintease-c563c4be/rfl/src/lower/build
cp docs/recovered/rfl-c563c4be/expr.rs ../braintease-c563c4be/rfl/src/lower/build/
```
