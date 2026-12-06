# Part 2: Temperature Converter 🌡️

A menu program that converts between Celsius, Fahrenheit and Kelvin (6 directions), until you choose Quit.

**Run:** `cargo run --bin temperature_converter`

**How it works**
1. `loop` shows a menu and reads your choice with the helper function `read_input()`.
2. `if / else if` with `matches!` decides: quit, complain about a wrong choice, or continue.
3. The temperature is parsed into an `f64` (a decimal number), using `match` like in Part 1. Negative Kelvin is rejected.
4. Six small conversion functions do the maths. The Kelvin ones **reuse** the others (F → C → K).
5. One `match` gives back a **tuple** `(result, from, to)`, and a single `println!` shows the answer.

**Learned:** writing functions with parameters and return values, reusing functions inside functions, `f64` vs whole numbers, `if / else if / else`, `==`, `!=`, `&&`, `||`, `<`, `matches!`, tuples, `unreachable!()`, formatting decimals with `{:.2}`.

---

# 📖 Line-by-line explanation (for complete beginners)

## New idea 1: Writing your own function

```rust
fn celsius_to_fahrenheit(celsius: f64) -> f64 {
    celsius * 9.0 / 5.0 + 32.0
}
```

| Word | Meaning |
|---|---|
| `fn` | "I am creating a function." |
| `celsius_to_fahrenheit` | The name we chose. |
| `(celsius: f64)` | The **input** (called a *parameter*). When someone uses this function, they must give it a number. Inside, that number is called `celsius`. `: f64` says its type. |
| `-> f64` | The arrow means "**gives back**". This function gives back an `f64`. |
| `celsius * 9.0 / 5.0 + 32.0` | The formula. `*` = multiply, `/` = divide, `+` = add. |
| **No `;` at the end!** | In Rust, the **last line without a semicolon is the value the function gives back**. If you add `;` there, Rust gives an error because nothing would be returned. |

**Python comparison:**
```python
def celsius_to_fahrenheit(celsius: float) -> float:
    return celsius * 9 / 5 + 32
```
In Rust you can write `return ...;` too, but leaving off the `;` on the last line is the normal style.

**Using (calling) it:**
```rust
let result = celsius_to_fahrenheit(temperature);
```
"Run the function with `temperature` as the input, and put the answer in the box `result`."

## New idea 2: Number types `f64` vs `u32`

| Type | What it holds | Example |
|---|---|---|
| `u32` | Whole numbers, no minus (Part 1) | `0`, `42` |
| `i32` | Whole numbers, can be negative | `-10`, `42` |
| `f64` | **Decimal** numbers ("floating point", 64 bits) | `36.6`, `-40.0` |

Temperatures can be negative and have decimals, so we use `f64`.

⚠️ **Rust never mixes types in maths.** `celsius * 9` is an error, because `celsius` is `f64` and `9` is a whole number. That's why we write `9.0`. (Python mixes them automatically; Rust makes you be exact.)

## New idea 3: The `read_input` helper function

```rust
fn read_input() -> String {
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    input.trim().to_string()
}
```

| Part | Meaning |
|---|---|
| `fn read_input()` | A function with **no inputs** (empty `()`). |
| `-> String` | It gives back text. |
| middle lines | The same reading code as Part 1. |
| `input.trim()` | Removes the Enter key. But `trim()` gives back a *view* into the text (a `&str`), not a new `String`. |
| `.to_string()` | Makes a proper, owned `String` from it, so we can give it back. (We'll learn *why* in Stage 3: Ownership.) |
| no `;` | This is the value we return. |

We read input **twice** (the menu choice and the temperature), so writing it once as a function avoids repeating 4 lines. This is the "Option 2" idea from the Guessing Game Q&A.

## New idea 4: `if / else if / else`

```rust
if choice == "3" {
    println!("Goodbye! 👋");
    break;
} else if choice != "1" && choice != "2" {
    println!("Please type 1, 2 or 3.");
    continue;
}
```

| Word | Meaning |
|---|---|
| `if` | "If this is true, run the lines in `{ }`." |
| `choice == "3"` | `==` means "**is equal to?**" (true or false). Remember: one `=` puts a value in a box, two `==` compares. |
| `else if` | "Otherwise, if this other thing is true…" |
| `!=` | "is **not** equal to" |
| `&&` | "**and**": both sides must be true. (Python: `and`. Rust's "or" is `\|\|`, Python's `or`.) |
| `else` | "Otherwise (nothing above was true)…" |

So: if you typed 3, quit. If you typed something that is not 1 and not 2, complain and ask again. Otherwise, carry on.

Note: Rust needs **no brackets** around the condition (like Python), but it **does need `{ }`** around the body (Python uses indentation instead).

## New idea 5: Printing decimals nicely

```rust
println!("{temperature:.1}°C = {result:.1}°F");
```

| Part | Meaning |
|---|---|
| `{temperature}` | Put the value of `temperature` here. You can write the variable name inside `{}` directly. |
| `:.1` | Show only **1 digit** after the decimal point. `37.00000001` shows as `37.0`. |

Python equivalent: `f"{temperature:.1f}°C = {result:.1f}°F"`.

## New idea 6: Reusing functions inside functions

```rust
fn fahrenheit_to_kelvin(fahrenheit: f64) -> f64 {
    celsius_to_kelvin(fahrenheit_to_celsius(fahrenheit))
}
```

Read it **from the inside out**: first `fahrenheit_to_celsius` turns F into C, then `celsius_to_kelvin` turns that C into K. We don't write the formula again, so if it ever has a bug, we fix it in **one** place.

## New idea 7: `matches!` (is it one of these?)

```rust
} else if !matches!(choice.as_str(), "1" | "2" | "3" | "4" | "5" | "6") {
```

| Piece | Meaning |
|---|---|
| `matches!(value, a \| b)` | "Is `value` one of these?" Answers true or false. |
| `\|` | "or" |
| `!` in front | Flips it: "is it **not** one of these?" |
| `choice.as_str()` | Gives a plain text view (`&str`) of the `String`, so it can be compared with `"1"`, `"2"`… |

It replaces the long `choice != "1" && choice != "2" && ...` line.

## New idea 8: `||` (or) and `<` (less than)

```rust
if (choice == "5" || choice == "6") && temperature < 0.0 {
    println!("Kelvin can't be below 0 (absolute zero)!");
    continue;
}
```

"If the input is Kelvin (option 5 **or** 6) **and** it's below zero, complain and ask again." Kelvin can't be negative, because 0 K is absolute zero.

## New idea 9: Tuples, one `match` that gives back 3 values

```rust
let (result, from, to) = match choice.as_str() {
    "1" => (celsius_to_fahrenheit(temperature), "°C", "°F"),
    "3" => (celsius_to_kelvin(temperature), "°C", "K"),
    // ...
    _ => unreachable!(),
};
println!("{temperature:.2}{from} = {result:.2}{to}");
```

| Piece | Meaning |
|---|---|
| `( , , )` | A **tuple**: several values packed together. They can be different types (a number and two texts). Like Python's tuples. |
| `let (result, from, to) =` | **Unpacks** the tuple into 3 boxes, in order. Python: `result, frm, to = ...` |
| `_` | "Any other value." Rust's `match` must cover **every** possible case. |
| `unreachable!()` | "This can never happen" (we already checked the choice). If it ever does, the program crashes, because that would mean a bug. |

Example: choice `"3"` and temperature `0` → `(273.15, "°C", "K")` → prints `0.00°C = 273.15K`.

One line per option and one `println!` replaces six separate `if` blocks.

## The main loop, step by step

1. Show the menu (4 `println!` lines).
2. `let choice = read_input();` puts your typed choice in `choice`.
3. The `if` decides to quit, complain, or continue.
4. `read_input().parse()` reads the temperature and tries to make it an `f64`. `match` handles `Ok` / `Err`, exactly like Part 1.
5. Negative Kelvin is rejected.
6. The tuple `match` picks the function and the units, and one `println!` shows the answer.
7. The loop goes back to step 1.

## Example run

```
Choose an option: 1
Enter the temperature: 100
100.00°C = 212.00°F

Choose an option: 4
Enter the temperature: 32
32.00°F = 273.15K

Choose an option: 5
Enter the temperature: -500
Kelvin can't be below 0 (absolute zero)!

Choose an option: 7
Goodbye! 👋
```

---

## 🏋️ Challenge (try it yourself first!)

1. ✅ Done: added Kelvin (options 3–6), reused functions, and switched to one tuple `match`.
2. Print a message like "🥶 Freezing!" when the result in Celsius is below 0.
3. Try removing `.0` from one number in a formula, run `cargo build`, and read the error. Rust's error message tells you the fix.
