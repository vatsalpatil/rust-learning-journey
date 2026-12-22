# Part 14: To-Do List (in memory) ✅

A to-do list, split over three files that each have one job.

**Run:** `cargo run --bin todo_list`

| Command | What it does |
|---|---|
| `add buy milk` | Adds a task |
| `done 2` | Ticks task 2, or unticks it |
| `remove 2` | Removes task 2 |
| `clean` | Removes all finished tasks |
| `show`, `quit` | What they say |

**Learned:** modules, `pub` and private, `use crate::`, `.retain()`, `.get_mut()`, `.checked_sub()`.

---

## 🗺️ The files

| File | Job | Knows about |
|---|---|---|
| `task.rs` | What **one** task is | nothing else |
| `list.rs` | What you can do with **many** tasks | `task` |
| `Todo_List.rs` | Talks to the user | `list` |

`list.rs` never prints anything. So you could put a window or a website in front of it, without changing a line.

# 📖 The new ideas

## 1. `mod`: include a file

```rust
mod list;
mod task;
```

"There are files `list.rs` and `task.rs` next to me. They're part of this program." You write this **once**, in the main file. Python has no equivalent: there, `import` does both this and `use`.

## 2. `use`: a shorter name

```rust
use crate::task::Task;
```

`crate` is the top of your program. This line lets `list.rs` write `Task` instead of `crate::task::Task`.

## 3. ⭐ `pub`: what others may see

Everything in a module is **private** unless you write `pub`:

```rust
pub struct Task {
    pub text: String,
    done: bool,          // private
}
```

Other files can read `text`, but have to use `is_done()` and `toggle()` for `done`. In Python, `_done` would be a polite request. Here it's a rule.

## 4. Safe positions, in one line

```rust
let task = self.tasks.get_mut(number.checked_sub(1)?)?;
```

| Piece | If it goes wrong |
|---|---|
| `number.checked_sub(1)` | `0 - 1` gives `None` instead of a crash |
| `.get_mut(index)` | `None` if there's no such task (`tasks[index]` would crash) |
| `?` (twice) | Hands the `None` to the caller |

## 5. `.retain()`: keep what passes the test

```rust
self.tasks.retain(|task| !task.is_done());
```

Python: `tasks = [t for t in tasks if not t.done]`.

---

## 🧯 A mistake, and the REAL compiler error

```rust
println!("{}", task.done);
```
```text
error[E0616]: field `done` of struct `Task` is private
5 |     println!("{} {}", task.text, task.done);
  |                                       ^^^^ private field
```
**Fix:** `task.is_done()`.

## 🏋️ Challenge

1. Add priorities: an `enum Priority { Low, High }` in `task.rs`. Show high ones first.
2. Add `edit 2 new text`. In which file does each piece belong?
3. Move `show` into its own file `ui.rs`.

> 🔜 **Part 15:** the same list, saved to a file.
