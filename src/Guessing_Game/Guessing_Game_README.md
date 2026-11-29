# Part 1: Guessing Game 🎯

The computer picks a secret number from 1 to 100. You keep guessing, and it says whether you're too small or too big, until you get it.

**Run:** `cargo run --bin guessing_game`

**Demo:** [`../../assets/guessing_game_demo.mp4`](../../assets/guessing_game_demo.mp4)

**How it works**
1. `rand::rng().random_range(1..=100)` picks the secret number.
2. `loop` keeps asking for input with `io::stdin().read_line(&mut guess)`.
3. `guess.trim().parse()` turns the text into a `u32`. A `match` on `Ok` / `Err` skips bad input with `continue`.
4. `guess.cmp(&secret_number)` returns `Ordering::Less / Greater / Equal`. On `Equal` the player wins and `break` ends the loop.

**Learned:** `mut`, mutable references, external crates, `Result` + `match`, shadowing, the `Ordering` enum, `loop`/`continue`/`break`.

---

# 📖 Line-by-line explanation (for complete beginners)

## Part 0: Basic words first

- A **program** is a list of instructions. The computer reads them **top to bottom**.
- A **variable** is a box with a name. You put a value inside it, like `5` or `"hello"`.
- A **function** is a named group of instructions. You "call" it to make it do its work.
- A **type** is what *kind* of value is in the box: a number, some text, and so on.
- `//` starts a **comment**. The computer ignores it. Comments are notes for humans. (`//!` is a special documentation comment.)
- `;` marks the **end of an instruction**, like a full stop `.` in English.
- `{ }` **groups lines together**, like a container.

## Part 1: The `use` lines

```rust
use std::cmp::Ordering;
```

| Word | Meaning |
|---|---|
| `use` | "I want to use something from somewhere else." |
| `std` | The **standard library**: a big toolbox that comes free with Rust. |
| `::` | Means "inside". Like folders: `std::cmp` = "the `cmp` folder inside `std`". |
| `cmp` | Short for **compare**. |
| `Ordering` | Holds the result of a comparison: **Less**, **Greater** or **Equal**. |

**In English:** "Bring the `Ordering` tool from the compare section of the standard toolbox."

```rust
use std::io;
```

`io` = **Input / Output**. Input means the user types something in. Output means the program shows something on screen. **In English:** "Bring the tools to read what the user types."

```rust
use rand::RngExt;
```

| Word | Meaning |
|---|---|
| `rand` | A toolbox for **random** numbers. It is **not** part of `std`. It's downloaded because of `rand = "0.10.4"` in `Cargo.toml`. |
| `RngExt` | `Rng` = **R**andom **N**umber **G**enerator, `Ext` = extension (extra abilities). It gives us `random_range`. |

## Part 2: The start of the program

```rust
fn main() {
```

| Word | Meaning |
|---|---|
| `fn` | "I am creating a **function**." |
| `main` | The function's name. **Rust always starts running from `main`.** |
| `()` | The function's inputs. Empty means none. |
| `{` | The instructions start here. The matching `}` at the bottom ends it. |

```rust
    println!("=== Welcome to the Guessing Game! ===");
```

| Word | Meaning |
|---|---|
| `println` | **Print line**: show text on screen, then go to a new line. |
| `!` | Means it's a **macro** (a special function). `println` always needs `!`. |
| `"..."` | Text in double quotes is a **string**, shown exactly as written. |

## Part 3: Making the secret number

```rust
    let secret_number = rand::rng().random_range(1..=100);
```

| Word | Meaning |
|---|---|
| `let` | "Create a new box (variable)." |
| `secret_number` | The box's name (lowercase words joined with `_`). |
| `=` | "Put the right side into the box on the left." (Not maths "equals".) |
| `rand::rng()` | Get a **random number machine** from `rand`. `()` = run it now. |
| `.` | "Use this thing's ability." |
| `random_range(...)` | "Give me a random number in this range." |
| `1..=100` | 1 to 100, **100 included**. (`1..100` would stop at 99.) |

**In English:** "Create a box `secret_number` and put a random number from 1 to 100 in it." For example, `57`.

## Part 4: Repeating forever

```rust
    loop {
```

`loop` = "repeat the lines inside `{ }` forever." The only way out is `break`.

```rust
        println!("\nPlease input your guess:");
```

`\n` inside a string = **new line** (an empty line).

## Part 5: A box for the user's text

```rust
        let mut guess = String::new();
```

| Word | Meaning |
|---|---|
| `let` | Create a box. |
| `mut` | **Mutable**, meaning **changeable**. In Rust, boxes **cannot change** unless you write `mut`. |
| `guess` | The box's name. |
| `String` | Type: **text that can grow**. |
| `::new()` | Make a **new, empty** one → `""`. |

## Part 6: Reading what the user types

```rust
        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");
```

This is **one instruction** over 3 lines. It ends at `;`.

| Word | Meaning |
|---|---|
| `io::stdin()` | **St**andar**d in**put, which is the keyboard. |
| `.read_line(...)` | Wait for the user to type a line and press Enter. |
| `&mut guess` | `&` = **borrow** ("I'm lending you my box"). `mut` = "you may change what's inside." So: "borrow my `guess` box and fill it." |
| `.expect("...")` | If reading fails (rare), stop the program with this message. |

⚠️ If the user types `42`, the box now holds the **text** `"42\n"` (the characters 4 and 2 plus Enter), **not a number yet**.

## Part 7: Converting text into a number

```rust
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Invalid input! Please type a valid whole number.");
                continue;
            }
        };
```

**First half: `let guess: u32 =`**

| Word | Meaning |
|---|---|
| `let guess` | A **new** box, also called `guess`. It replaces the old one. This is called **shadowing**. |
| `:` | "and its type is…" |
| `u32` | **Unsigned** (no minus sign) whole number, 32 bits in size. E.g. 0, 1, 42. |

**Second half: `guess.trim().parse()`**

| Word | Meaning |
|---|---|
| `guess` | The **old** text box, `"42\n"`. |
| `.trim()` | Removes spaces and the Enter key: `"42\n"` → `"42"`. |
| `.parse()` | **Tries** to turn text into a number: `"42"` → `42`. |

If the user typed `hello`, it can't become a number. So `parse()` hands back an **envelope** (called **`Result`**) with one of two labels:
- **`Ok(42)`**: success, the number is inside.
- **`Err(...)`**: it failed.

Rust *forces* you to check which one you got. This is how it prevents crashes.

**Third part: `match`.** It means "look at the value and do something different for each case", like a sorting machine.

| Code | Meaning |
|---|---|
| `Ok(num) => num,` | If **Ok**, take the number out, call it `num`, and put it into the new `guess` box. `=>` means "then do this". |
| `Err(_) => { ... }` | If **Err**… (`_` = "I don't care about the error details"). |
| `println!(...)` | Tell the user the input was wrong. |
| `continue` | **Skip the rest of the loop and go back to the top** to ask again. |

## Part 8: Showing the guess

```rust
        println!("You guessed: {}", guess);
```

`{}` is a **blank to fill**. Rust replaces it with the value of `guess` → `You guessed: 42`.

## Part 9: Comparing with the secret

```rust
        match guess.cmp(&secret_number) {
```

| Word | Meaning |
|---|---|
| `guess.cmp(...)` | "Compare `guess` with…" |
| `&secret_number` | "…the secret number." `&` = borrow it just to look at it (no `mut`, because we don't change it). |

`cmp` answers with one of three values from `Ordering`:

```rust
            Ordering::Less => println!("Too small! Try a higher number."),
            Ordering::Greater => println!("Too big! Try a lower number."),
            Ordering::Equal => {
                println!("🎉 Congratulations! You guessed the number! You win!");
                break;
            }
```

- **Less** → print "Too small", then loop again.
- **Greater** → print "Too big", then loop again.
- **Equal** → print the win message, then `break` = **exit the loop**.

## Part 10: The closing braces

```rust
        }   // end of match
    }       // end of loop
}           // end of main, so the program ends
```

## The whole story, as one example

1. The secret is set to **57**.
2. You type `abc` → `parse` fails with `Err` → "Invalid input!" → `continue` back to the top.
3. You type `30` → number 30 → `Less` → "Too small!" → loop again.
4. You type `80` → `Greater` → "Too big!" → loop again.
5. You type `57` → `Equal` → "You win!" → `break` → the program ends.

## The 3 big Rust ideas from this lesson

| Idea | Meaning |
|---|---|
| `mut` | Variables can't change unless marked `mut` |
| `Result` (`Ok` / `Err`) | Things that can fail give back Ok or Err, and you must handle both |
| `match` | Checks a value against each possible case |

---

# ❓ Q&A: Can I read a number directly from input?

**No.** In Rust the keyboard **always gives text**. Even `42` arrives as the characters `'4'` `'2'` plus Enter, so you **must** convert it with `.parse()`. (Python is the same: `int(input())`.)

**Option 1: Shorter, using `expect`**

```rust
let mut input = String::new();
io::stdin().read_line(&mut input).expect("Failed to read line");
let guess: u32 = input.trim().parse().expect("Please type a number!");
```

`.expect(...)` means "give me the number, or **crash** with this message." It's shorter, but typing `abc` stops the whole program instead of asking again. That's why the game uses `match`.

**Option 2: Your own helper function**

```rust
fn read_number() -> u32 {
    loop {
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Failed to read line");
        match input.trim().parse() {
            Ok(num) => return num,
            Err(_) => println!("Please type a valid number:"),
        }
    }
}
```

| Word | Meaning |
|---|---|
| `-> u32` | "This function gives back a `u32` number." |
| `return num` | "Give `num` back to the caller and stop the function." |

Then in the game: `let guess = read_number();`. It *feels* direct, but the conversion is just hidden inside the function. Good next exercise for learning functions!
