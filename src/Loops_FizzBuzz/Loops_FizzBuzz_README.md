# Part 3: Multiplication Table & FizzBuzz 🔁

A "Loops Playground" menu with three mini programs: a multiplication table, the classic FizzBuzz puzzle, and a rocket countdown.

**Run:** `cargo run --bin loops_fizzbuzz`

**How it works**
1. `loop` shows a menu. `match read_input().as_str()` picks the option (`_` catches anything else).
2. `read_number()` keeps asking until you type a valid whole number.
3. **Table:** `for i in 1..=10` multiplies your number by 1 to 10.
4. **FizzBuzz:** `for n in 1..=limit` and the `%` (remainder) operator decide Fizz / Buzz / FizzBuzz.
5. **Countdown:** done twice, once with `while` and once with `for` + `.rev()`.

**Learned:** `for` loops, ranges (`1..=10` vs `1..10`), `while`, `%`, `.rev()`, `print!` vs `println!`, `-=`, `return` inside a loop, `{:>4}` alignment, functions that return nothing.

---

# 📖 Line-by-line explanation (for complete beginners)

## Three kinds of loops in Rust

| Loop | When to use it | Python |
|---|---|---|
| `loop { }` | Repeat **forever** until `break` (Parts 1 and 2) | `while True:` |
| `while condition { }` | Repeat **while** something is true | `while condition:` |
| `for x in range { }` | Repeat **once for each value** in a list or range | `for x in range(...):` |

## New idea 1: `for` and ranges

```rust
for i in 1..=10 {
    println!("{number:>2} x {i:>2} = {:>4}", number * i);
}
```

| Piece | Meaning |
|---|---|
| `for` | "Repeat the `{ }` block once for each value…" |
| `i` | A new box that holds the **current** value. Round 1: `i = 1`, round 2: `i = 2`… |
| `in` | "…taken from…" |
| `1..=10` | A **range**: 1, 2, 3 … 10. `..=` means **10 is included**. |
| `{ ... }` | The body, run 10 times. |

**`1..=10` vs `1..10`:**

| Range | Values | Python |
|---|---|---|
| `1..=10` | 1 to **10** | `range(1, 11)` |
| `1..10` | 1 to **9** (10 is left out) | `range(1, 10)` |

You don't need `mut` for `i`. Rust creates a fresh `i` each round.

### The new format: `{:>4}`

| Code | Meaning |
|---|---|
| `{number:>2}` | Print `number`, **right-aligned** (`>`) in a space **2** characters wide. |
| `{:>4}` with `number * i` after the comma | Empty `{}` means "use the next value after the text", here the result of `number * i`, in 4 spaces. |

That's why the columns line up:
```
 7 x  9 =   63
 7 x 10 =   70
```

## New idea 2: Functions that give back nothing

```rust
fn multiplication_table(number: u32) {
```

There's **no `->`** here. This function just *does* something (prints) and gives nothing back. Python's equivalent is a function with no `return`.

## New idea 3: `%`, the remainder operator

```rust
if n % 15 == 0 {
    println!("FizzBuzz");
} else if n % 3 == 0 {
    println!("Fizz");
} else if n % 5 == 0 {
    println!("Buzz");
} else {
    println!("{n}");
}
```

`%` gives the **remainder** after division (same as Python):

| Sum | Answer | Why |
|---|---|---|
| `10 % 3` | `1` | 10 = 3×3 + **1** |
| `9 % 3` | `0` | 9 = 3×3 + **0**, so 9 is divisible by 3 |
| `15 % 5` | `0` | divisible by 5 |

So `n % 3 == 0` means "**n is divisible by 3**".

⚠️ **Order matters!** We check `15` (divisible by both 3 and 5) **first**. `if / else if` stops at the **first** true condition. If `n % 3` came first, 15 would print "Fizz" and never reach "FizzBuzz".

## New idea 4: `while`

```rust
let mut count = start;
while count > 0 {
    print!("{count}... ");
    count -= 1;
}
println!("🚀 Liftoff!");
```

| Piece | Meaning |
|---|---|
| `let mut count = start;` | A changeable box starting at the user's number. It **must** be `mut`, because we change it. |
| `while count > 0` | "Keep repeating **while** count is bigger than 0." Checked **before** every round. |
| `print!` | Like `println!` but **without** a new line, so the numbers stay on one line. |
| `count -= 1;` | Short for `count = count - 1`. (Python: `count -= 1`, the same.) |

⚠️ If you forget `count -= 1`, the condition stays true forever. That's an **infinite loop**. Press **Ctrl + C** to stop it.

## New idea 5: `.rev()` (backwards)

```rust
for n in (1..=start).rev() {
    print!("{n}... ");
}
```

| Piece | Meaning |
|---|---|
| `(1..=start)` | The range 1 to start. Brackets are needed so `.rev()` applies to the whole range. |
| `.rev()` | **Reverse** it: start, start-1, … 1. Python: `reversed(range(1, start + 1))` |

Same countdown as the `while` version, but shorter and without a `mut` box. In Rust, `for` is usually preferred when you know the range in advance.

## New idea 6: `return` inside a loop

```rust
fn read_number() -> u32 {
    loop {
        match read_input().parse() {
            Ok(num) => return num,
            Err(_) => println!("Please type a whole number like 7:"),
        }
    }
}
```

| Piece | Meaning |
|---|---|
| `-> u32` | Gives back a whole number. Its type also tells `.parse()` what to make. |
| `loop` | Keep asking… |
| `Ok(num) => return num,` | `return` gives `num` back **and exits the whole function immediately**, which also ends the loop. |
| `Err(_) => println!(...)` | Complain; the loop then asks again. |

This is exactly the "Option 2" helper from the Guessing Game Q&A.

## New idea 7: `match` with blocks `{ }`

```rust
match read_input().as_str() {
    "1" => {
        println!("Which number's table?");
        let number = read_number();
        multiplication_table(number);
    }
    ...
    _ => println!("Please type 1, 2, 3 or 4."),
}
```

When a case needs **several lines**, put them in `{ }`. A one-line case can skip the braces. `_` catches every other input.

## 🔍 Deep dive: `read_input()`, word by word

**Q: If this code is so important, why isn't there a one-liner like Python's `input()`?**

Python's `input()` quietly makes three decisions for you: it creates the text box, it decides what happens if reading fails, and it removes the Enter key. Rust doesn't hide decisions, so our 5 lines spell them out. There *is* a shorter version (Rust 1.62+):

```rust
let input = io::stdin().lines().next().unwrap().unwrap();
```

It's shorter but harder to read (two `unwrap()`s = "crash if something's wrong"). The Rust way is to **write it once as a function**, and then `let choice = read_input();` *is* your one-liner, your homemade `input()`.

```rust
fn read_input() -> String {
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    input.trim().to_string()
}
```

### Line 1: `fn read_input() -> String {`

| Word | Meaning |
|---|---|
| `fn` | "I'm creating a **function**" (Python: `def`). |
| `read_input` | The name we chose (`snake_case`, like Python). |
| `()` | Empty brackets = it takes **no inputs**. |
| `->` | "**gives back**" |
| `String` | It gives back **text**. Python: `def read_input() -> str:` |
| `{` | The body starts here (Python uses `:` + indentation). |

### Line 2: `let mut input = String::new();`

| Word | Meaning |
|---|---|
| `let` | "Create a new box (variable)." |
| `mut` | "…that I'm allowed to **change**." Rust boxes are locked by default, and the next line pours text into it. |
| `input` | The box's name. |
| `=` | "Put this into the box." |
| `String` | Rust's growable text type. |
| `::` | "Look **inside** `String`" for something that belongs to it. |
| `new()` | Make a brand-new, **empty** text. |
| `;` | End of this instruction. |

In plain English: "make an empty, changeable text box." Python: `text = ""`. Rust wants **you** to provide the container, so the keyboard reader fills *your* box.

### Lines 3–5: one instruction split over 3 lines

```rust
io::stdin()
    .read_line(&mut input)
    .expect("Failed to read line");
```

It's one chain, split for readability. Each `.` works on the result of the step before.

| Piece | Meaning |
|---|---|
| `io` | The input/output toolbox, brought in by `use std::io;` at the top. |
| `::stdin()` | "Standard input" = **the keyboard**. Python: `sys.stdin` |
| `.read_line(...)` | Wait until the user presses Enter, then take that line. |
| `&` | **Lend** the box, don't give it away. It stays ours. (Borrowing = Stage 3.) |
| `mut` | "…and you may **write into** it while you borrow it." |
| `input` | Our empty box. If you type `hello`, it now holds `"hello\n"`. The `\n` is the **Enter key**! |
| `.expect("...")` | `read_line` returns a `Result` (`Ok` / `Err`, like Part 1). `Ok` → carry on. `Err` → **crash** with this message. Rust won't let you silently ignore a possible error. |

### Line 6: `input.trim().to_string()`

| Piece | Meaning |
|---|---|
| `.trim()` | Cuts spaces and the Enter key off both ends: `"hello\n"` → `"hello"`. Python: `.strip()` |
| `.to_string()` | Makes a **new, independent** `String` from it. |
| *no `;`* | ⭐ The last line without a semicolon is what the function **gives back**. |

**Why `.to_string()`?** `.trim()` doesn't make new text. It gives a **view** (`&str`) that *looks at* part of `input`. But `input` is destroyed at the closing `}`, and a view of destroyed text is useless, so Rust refuses to compile it. `.to_string()` copies the text onto **your own paper** so it can leave the function.

### Line 7: `}`

The function ends. `input` is cleaned up automatically. Only the returned copy survives.

### The whole journey (you type `  7  ` and press Enter)

| Step | Box holds | What happened |
|---|---|---|
| `String::new()` | `""` | An empty box was made. |
| `.read_line(&mut input)` | `"  7  \n"` | The keyboard filled it, Enter key included. |
| `.expect(...)` | `"  7  \n"` | No error, so we carry on. |
| `.trim()` | view of `"7"` | Spaces and Enter cut off. |
| `.to_string()` | new `"7"` | A copy that can leave the function. |
| returned | `"7"` | Becomes `choice` in `let choice = read_input();` |

**Python equivalent:**
```python
def read_input() -> str:
    return input().strip()
```
Same idea. Rust just makes you *see* the box, the borrowing, the possible error and the copy. 🦀

## Example run

```
Choose an option: 1
Which number's table? abc
Please type a whole number like 7: 7
 7 x  1 =    7
 ...
 7 x 10 =   70

Choose an option: 2
FizzBuzz up to which number? 15
1 2 Fizz 4 Buzz Fizz 7 8 Fizz Buzz 11 Fizz 13 14 FizzBuzz   (one per line)

Choose an option: 3
Count down from? 5
5... 4... 3... 2... 1... 🚀 Liftoff!
5... 4... 3... 2... 1... 🚀 Liftoff again, with for + .rev()!
```

---

## 🏋️ Challenge (try it yourself first!)

1. Ask "up to which number?" for the table too, instead of always stopping at 10.
2. Add a 4th mini program: **sum of 1 to N** using a `for` loop and a `mut total` box. (Check: 1 to 100 = 5050.)
3. Print only the **even** numbers from 1 to 20. Hint: `n % 2 == 0`. Bonus: try `(2..=20).step_by(2)`.
4. 🤔 Try the table with the number `500000000`. What happens, and why? (Hint: `u32` has a maximum value.)
