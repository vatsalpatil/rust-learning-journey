# Part 4: Simple Banking System 🏦

"Rusty Bank": log in with a PIN (3 tries), then manage **three accounts** (Savings, Current, Salary): check balances, deposit, withdraw, **transfer between accounts**, see your **transaction history** and **change your PIN**.

**Bank rules:** you can withdraw at most **₹2000 cash per day**, and **Savings must always keep ₹500**.

**Run:** `cargo run --bin banking_system` (the starting PIN is `1234`)

**How it works**
1. `login()` gives you 3 tries (`for attempt in 1..=MAX_ATTEMPTS`). Three wrong PINs block the card and the program stops.
2. The three balances live in an **array** `[1000.0, 500.0, 2500.0]`. Index 0 = Savings, 1 = Current, 2 = Salary.
3. `choose_account()` lists the accounts and gives back the index you picked.
4. `deposit` and `withdraw` **borrow** one balance with `&mut` so they can change it. `withdraw` refuses if there isn't enough.
5. **Transfer** = `withdraw` from one account + `deposit` into another (two functions reused).
6. Every successful action is added to a **`Vec<String>`** history with `.push()`, **including the balance after it**, and option 5 prints it.
7. **Rules:** `withdraw` refuses if the balance would drop below the account's minimum (₹500 for Savings). Cash withdrawals also count towards a ₹2000 daily limit.
8. **Change PIN:** type the old PIN, then the new one twice. It must be 4 digits.
9. On exit it shows the number of transactions and the total money across all accounts.

**Learned:** `const`, arrays `[T; N]`, `Vec<String>` + `.push()` + `.len()` + `.is_empty()`, `format!`, `usize` indexes, `&mut balances[i]` and `*` (dereference), functions that return `bool`, `!` (not), `if` guards inside `match`, `parse::<f64>()`, `.iter().enumerate()`, `.chars().all(...)`, `.max()`, `{:<8}` alignment, `continue`, `return` from `main`.

---

# 🗺️ The big picture (read this first)

## The program's flow

```text
 start
   │
   ▼
 login(&pin) ── 3 wrong PINs ──► "🔒 Card blocked!" ──► program ends
   │ correct
   ▼
 create the program's memory: balances, history, withdrawn_today
   │
   ▼
 ┌──────────────── loop (the menu) ◄─────────────────────────────┐
 │ read choice                                                   │
 │  1 → print every balance + cash left today                    │
 │  2 → choose_account → read_amount → deposit → push history    │
 │  3 → choose_account → read_amount → daily limit? → withdraw?  │
 │  4 → choose 2 accounts → read_amount → withdraw? → deposit    │
 │  5 → print history (or "No transactions yet")                 │
 │  6 → old PIN? → valid new PIN? → typed twice? → change it     │
 │  7 → print total → break ─────────────────────────────► end   │
 │  _ → "Please type 1 to 7"                                     │
 └───────────────────────────────────────────────────────────────┘
```

## The program's memory

Everything the bank "knows" is in a few boxes:

| Box | Type | Kind | Why this kind? |
|---|---|---|---|
| `ACCOUNT_NAMES` | `[&str; 3]` | `const` array | The names never change, and every function needs them |
| `MIN_SAVINGS_BALANCE`, `DAILY_LIMIT`, `MAX_ATTEMPTS`, `SAVINGS`, `STARTING_PIN` | numbers / text | `const` | Rules fixed for the whole program, with a readable **name** |
| `pin` | `String` | `let mut` | Must be changeable ("Change PIN") |
| `balances` | `[f64; 3]` | `let mut` array | Always exactly 3 accounts, but the money changes |
| `history` | `Vec<String>` | `let mut` vector | Grows: we don't know how many transactions there'll be |
| `withdrawn_today` | `f64` | `let mut` | Changes with each withdrawal |

The arrays **line up by position** (index):

```text
 index:            0          1          2
 ACCOUNT_NAMES = ["Savings", "Current", "Salary"]
 balances      = [ 1000.0,    500.0,     2500.0  ]
```

So "account number 2 on the menu" = index `1` = `ACCOUNT_NAMES[1]` ("Current") and `balances[1]` (500.0).

## The functions, and who calls whom

| Function | Input | Gives back | Changes anything? |
|---|---|---|---|
| `read_input()` | nothing | the typed text (`String`) | no |
| `read_amount()` | nothing | a positive `f64` | no |
| `choose_account(question)` | the question text | an index `usize` (0–2) | no |
| `login(pin)` | the PIN to check against | `bool` | no |
| `is_valid_pin(text)` | a text | `bool` | no |
| `minimum_balance(account)` | an index | `f64` (500 or 0) | no |
| `deposit(&mut balance, amount)` | **one borrowed balance** + amount | nothing | ✅ the balance |
| `withdraw(&mut balance, amount, minimum)` | **one borrowed balance** + amount + minimum | `bool` | ✅ the balance (only if allowed) |
| `explain_refusal(account, balance)` | an index + a copy of the balance | nothing | no (only prints) |

Notice: **only two functions change anything**, and you can see it in their signatures (`&mut`). In Rust, a function can only change your data if you hand it a `&mut`. That's a big reason Rust programs are easy to reason about.

---

# 📖 Line-by-line explanation (for complete beginners)

## New idea 1: `const`, values that never change

```rust
const STARTING_PIN: &str = "1234";
const MAX_ATTEMPTS: u32 = 3;
const ACCOUNT_NAMES: [&str; 3] = ["Savings", "Current", "Salary"];
const SAVINGS: usize = 0;
const MIN_SAVINGS_BALANCE: f64 = 500.0;
const DAILY_LIMIT: f64 = 2000.0;
```

| Word | Meaning |
|---|---|
| `const` | "A **constant**: this value is fixed forever." Even `mut` can't change it. |
| `MAX_ATTEMPTS` | The name. Constants are written in **CAPITALS** by convention (like Python's `MAX_SIZE = 3`, but Rust *enforces* it). |
| `: &str` | **You must write the type** for a `const`. `&str` = a piece of fixed text. |
| `: u32` | A whole number, no minus. |
| `: [&str; 3]` | An **array** of exactly **3** texts (see idea 2). |

**`const` vs `let`:**

| | `let` | `const` |
|---|---|---|
| Where | Inside a function | Anywhere, usually at the top of the file |
| Type written? | Optional (Rust guesses) | **Required** |
| Can change? | Only with `mut` | **Never** |

Because they're at the top, **every** function can use them. Putting the rules (`500.0`, `2000.0`) in named constants means that if the bank changes a rule, you change **one** line.

`const SAVINGS: usize = 0;` gives the index `0` a **name**. `if account == SAVINGS` is much easier to read than `if account == 0`.

## New idea 2: Arrays, a fixed-size list

```rust
let mut balances: [f64; 3] = [1000.0, 500.0, 2500.0];
```

| Piece | Meaning |
|---|---|
| `[f64; 3]` | The type: "an array of **3** `f64` numbers". Read `;` as "how many". |
| `[1000.0, 500.0, 2500.0]` | The 3 values. Python: `[1000.0, 500.0, 2500.0]` |
| `balances[0]` | The **first** item (1000.0). Counting starts at **0**, like Python. |
| `balances[2]` | The **third** item (2500.0). |
| `balances.len()` | How many items: `3`. Python: `len(balances)` |

⚠️ An array can **never grow or shrink**. 3 accounts stay 3. That's fine here, because the bank always has exactly 3 accounts. (For lists that grow, see idea 8: `Vec`.)

`balances` and `ACCOUNT_NAMES` line up by position:

| Index | `ACCOUNT_NAMES[i]` | `balances[i]` (start) |
|---|---|---|
| 0 | Savings | 1000.00 |
| 1 | Current | 500.00 |
| 2 | Salary | 2500.00 |

## New idea 3: `read_amount()` with an `if` inside `match`

```rust
fn read_amount() -> f64 {
    loop {
        match read_input().parse::<f64>() {
            Ok(amount) if amount.is_finite() && amount > 0.0 => return amount,
            Ok(_) => println!("The amount must be a normal number above 0. Try again:"),
            Err(_) => println!("Please type a number like 500 or 99.50:"),
        }
    }
}
```

| Piece | Meaning |
|---|---|
| `-> f64` | Gives back a decimal number (money can have paise: `99.50`). |
| `.parse::<f64>()` | "Turn the text into an `f64`." The `::<f64>` (nicknamed the **turbofish** 🐟) tells `parse` the type directly. |
| `Ok(amount) if ... && amount > 0.0` | A **match guard**: "it's a number **and** it's bigger than 0". Only then does this arm run. |
| `amount.is_finite()` | "Is it a normal number?" The text `inf` (infinity) is a valid `f64` and is bigger than 0, so without this check you could deposit **₹inf**. (A real bug in the first version, found while building Part 6.) |
| `=> return amount` | Give the amount back and leave the function (Part 3's trick). |
| `Ok(_)` | "A number, but the guard failed" (0, negative, `inf` or `NaN`). |
| `Err(_)` | Not a number at all, like `abc`. |

Rust checks the arms **top to bottom**, so the guarded arm must come first.

## New idea 4: `choose_account()` and `usize`

```rust
fn choose_account(question: &str) -> usize {
    println!("{question}");
    for i in 0..ACCOUNT_NAMES.len() {
        println!("  {}) {}", i + 1, ACCOUNT_NAMES[i]);
    }
    loop {
        match read_input().parse::<usize>() {
            Ok(number) if number >= 1 && number <= ACCOUNT_NAMES.len() => return number - 1,
            _ => println!("Please type a number from 1 to {}:", ACCOUNT_NAMES.len()),
        }
    }
}
```

| Piece | Meaning |
|---|---|
| `question: &str` | The function takes the question text, so we can reuse it: "Deposit into which account?", "Transfer FROM which account?"… |
| `-> usize` | Gives back a **`usize`**: the number type Rust uses for **positions in a list**. Indexing with `[ ]` only works with `usize`. |
| `for i in 0..ACCOUNT_NAMES.len()` | `i` = 0, 1, 2 (`..` stops **before** 3, see Part 3). |
| `i + 1` | Humans count from 1, so we **show** 1, 2, 3. |
| `number >= 1 && number <= ...len()` | The guard: only 1, 2 or 3 is allowed. |
| `return number - 1` | Turn the human number (1–3) back into an index (0–2). |
| `_ =>` | **Anything** else (text, 0, 7…): ask again. |

## New idea 5: `login()` returns `bool`

```rust
fn login(pin: &str) -> bool {
    for attempt in 1..=MAX_ATTEMPTS {
        println!("Enter your PIN (attempt {attempt} of {MAX_ATTEMPTS}):");
        if read_input() == pin {
            return true;
        }
        println!("❌ Wrong PIN.");
    }
    false
}
```

| Piece | Meaning |
|---|---|
| `pin: &str` | The current PIN, **borrowed for reading**. (The PIN can change now, see idea 12, so `login` must be told what it is.) |
| `-> bool` | Gives back `true` or `false` (Python: `True` / `False`, lowercase in Rust). |
| `for attempt in 1..=MAX_ATTEMPTS` | Rounds 1, 2, 3. The `const` sets the limit. |
| `if read_input() == PIN` | Compare what you typed with the PIN. |
| `return true;` | Right PIN: stop everything and give back `true`. |
| `false` *(no `;`)* | Only reached if all 3 rounds failed. |

And in `main`:

```rust
if !login(&pin) {
    println!("🔒 Too many wrong attempts. Card blocked!");
    return;
}
```

`&pin` lends our `String` to `login` as text to read. `!` **flips** true/false: "if login did **not** succeed" (Python: `if not login():`). `return;` leaves `main`, which **ends the whole program**.

## New idea 6 ⭐: Lending one balance with `&mut`, and `*`

A normal function parameter gets a **copy**. If `deposit` changed a copy, the real balance wouldn't change. So we **lend** the real one:

```rust
fn deposit(balance: &mut f64, amount: f64) {
    *balance += amount;
}
```

| Piece | Meaning |
|---|---|
| `balance: &mut f64` | "I'm **borrowing** an `f64`, and I'm **allowed to change** it." Not a copy: it **points to** the real number. |
| `amount: f64` | A normal copy. We only read it. |
| `*balance` | `*` = "**go to** the thing it points to". `balance` is the *arrow*; `*balance` is the *number at the end of the arrow*. |
| `*balance += amount;` | Add `amount` to the **real** balance. |

In `main` we lend **one item** of the array:

```rust
deposit(&mut balances[acc], amount);
```

`&mut balances[acc]` = "lend the balance at position `acc`, and let the function change it". The function doesn't even know there are 3 accounts. It just gets **one** number to change. You've seen `&mut` before: `read_line(&mut input)` borrows your box to **fill** it.

> **Analogy:** a copy is a **photocopy** of your passbook. `&mut` hands over **the real passbook and a pen**.

### 🔬 Under the hood: copy vs borrow, in a picture

```text
 main's memory                          what deposit receives
 ┌───────────────────────────────┐
 │ balances: [1000.0, 500.0, 2500.0] │
 └──────────────▲────────────────┘
                │
   deposit(&mut balances[1], 200.0)  →  balance = ──┘  (an ARROW to 500.0)
                                         amount  = 200.0 (a COPY)

   inside deposit:  *balance += amount;   →  follows the arrow, 500.0 becomes 700.0
```

When `deposit` ends, the arrow is gone, but the change stays, because it was made **at the real place**.

Compare with a copy:

```text
   explain_refusal(1, balances[1])   →  balance = 500.0 (a COPY, a separate box)
```

Changing that copy would change nothing in `main`. That's why `explain_refusal` (which only reads) takes a copy, and `deposit` (which writes) takes `&mut`.

**Rust's safety rule:** while `deposit` holds the `&mut` arrow, **nobody else** may read or change that balance. Only one writer at a time. That's how Rust prevents two pieces of code from changing the same data at once. You'll explore this fully in Stage 3 (Parts 9–10).


## New idea 7: `withdraw` returns `bool`, and the minimum balance rule

```rust
fn minimum_balance(account: usize) -> f64 {
    if account == SAVINGS {
        MIN_SAVINGS_BALANCE
    } else {
        0.0
    }
}

fn withdraw(balance: &mut f64, amount: f64, minimum: f64) -> bool {
    if *balance - amount < minimum {
        return false;
    }
    *balance -= amount;
    true
}
```

| Piece | Meaning |
|---|---|
| `minimum_balance(account)` | "How much must stay in this account?" Savings → ₹500, others → ₹0. |
| `if ... { A } else { B }` with no `;` | In Rust, `if / else` can **give back a value**! The whole `if` is the last line, so its answer is returned. Python: `return A if cond else B` |
| `minimum: f64` | `withdraw` gets the minimum as a third input. |
| `*balance - amount < minimum` | "Would the balance **after** this be below the minimum?" With minimum `0.0` this is the old "not enough money" check. |
| `return false;` | Refuse. The balance is **not** touched. |
| `true` | Otherwise take the money and say yes. |

`main` uses the answer:

```rust
if withdraw(&mut balances[acc], amount, minimum_balance(acc)) {
    println!("✅ Withdrew ...");
    history.push(...);
} else {
    explain_refusal(acc, balances[acc]);
}
```

`explain_refusal` prints the right message. For Savings that's "must keep ₹500, you can take at most ₹X"; for the others it's "not enough money". Inside, `(balance - minimum).max(0.0)` picks the bigger of the two numbers, so it never shows a negative amount.

Example with Savings = ₹1000: withdrawing ₹600 leaves ₹400, which is below ₹500, so it's refused. ₹500 leaves exactly ₹500, so it's allowed.

## New idea 8: `Vec<String>`, a list that grows

```rust
let mut history: Vec<String> = Vec::new();
```

| Piece | Meaning |
|---|---|
| `Vec` | A **vector**: a list that can **grow and shrink**. The closest thing to a Python list. |
| `<String>` | What's inside: `String`s (text). Every item must be the same type. |
| `Vec::new()` | Make a new, **empty** list. Python: `history = []` |
| `mut` | Needed, because we'll add to it. |

**Array vs Vec:**

| | Array `[f64; 3]` | `Vec<String>` |
|---|---|---|
| Size | Fixed forever (3) | Grows as needed |
| Used here for | The 3 balances | The history (we don't know how many transactions there'll be) |

### Adding a line: `format!` + `.push()`

```rust
history.push(format!(
    "Deposit   +₹{amount:.2} → {} (balance ₹{:.2})",
    ACCOUNT_NAMES[acc], balances[acc]
));
```

| Piece | Meaning |
|---|---|
| `format!(...)` | Exactly like `println!`, but instead of **printing** the text, it **gives it back** as a `String`. Python: an f-string `f"Deposit +₹{amount:.2f}"` |
| `history.push(...)` | Add it to the **end** of the list. Python: `history.append(...)` |

We push **only after** an action succeeds, so a failed withdrawal is never recorded. Because we push **after** `deposit` changed the balance, `balances[acc]` is already the **balance after** the transaction, and that's what goes into the history. A long `format!` can be split over several lines, just like a long chain.

### Showing the history: `.is_empty()` and `.enumerate()`

```rust
if history.is_empty() {
    println!("📭 No transactions yet.");
} else {
    for (i, entry) in history.iter().enumerate() {
        println!("  {}. {entry}", i + 1);
    }
}
```

| Piece | Meaning |
|---|---|
| `.is_empty()` | `true` if the list has no items. Python: `if not history:` |
| `.iter()` | "Walk through the items one by one" (without taking them out of the list). |
| `.enumerate()` | Also give the **position**: `(0, first)`, `(1, second)`… Python: `for i, entry in enumerate(history):` |
| `(i, entry)` | Unpacks each pair into two boxes (the tuple trick from Part 2). |
| `history.len()` | How many items, used on exit as the number of transactions. |

## New idea 9: Transfer = reuse two functions

```rust
"4" => {
    let from = choose_account("Transfer FROM which account?");
    let to = choose_account("Transfer TO which account?");
    if from == to {
        println!("❌ Pick two different accounts.");
        continue;
    }
    println!("How much to transfer?");
    let amount = read_amount();
    if withdraw(&mut balances[from], amount, minimum_balance(from)) {
        deposit(&mut balances[to], amount);
        ...
    }
}
```

1. Pick two accounts. Same one twice? `continue` skips straight back to the menu.
2. `withdraw` from the first. If it says `false` (not enough money), nothing happens, so **money is never lost or created**.
3. Only if it worked, `deposit` into the second.

Because `withdraw` checks the minimum, the Savings ₹500 rule **also protects transfers** for free. The daily limit is for **cash**, so it doesn't apply to transfers (the money stays inside the bank).

We wrote **zero** new maths for transfers.

### 🔎 Trace: a transfer, step by step

Start: Savings ₹1000, Current ₹500, Salary ₹2500. You choose **4**, FROM **3** (Salary), TO **2** (Current), amount **300**.

| Step | Code | Result |
|---|---|---|
| 1 | `let from = choose_account(...)` | you type `3` → `from = 2` |
| 2 | `let to = choose_account(...)` | you type `2` → `to = 1` |
| 3 | `if from == to` | `2 == 1`? false → carry on |
| 4 | `let amount = read_amount()` | `amount = 300.0` |
| 5 | `minimum_balance(from)` | `2 == SAVINGS`? no → `0.0` |
| 6 | `withdraw(&mut balances[2], 300.0, 0.0)` | `2500 - 300 < 0`? no → Salary becomes **2200**, gives back `true` |
| 7 | `deposit(&mut balances[1], 300.0)` | Current becomes **800** |
| 8 | `history.push(format!(...))` | adds `Transfer ₹300.00: Salary → Current (balances ₹2200.00 / ₹800.00)` |

Now try FROM **1** (Savings, ₹1000), amount **600**: at step 5, `minimum_balance(0)` = **500**. At step 6, `1000 - 600 = 400 < 500`, so it gives back `false`, **nothing changes**, steps 7–8 are skipped, and `explain_refusal` prints "Savings must keep ₹500.00. You can take at most ₹500.00."
 Small functions that each do **one** thing are easy to combine.

## New idea 10: Neat columns with `{:<8}`

```rust
println!("💰 {:<8} ₹{:>10.2}", ACCOUNT_NAMES[i], balances[i]);
```

| Format | Meaning |
|---|---|
| `{:<8}` | **Left**-align (`<`) in 8 spaces. Part 3's `>` was right-align. |
| `{:>10.2}` | Right-align in 10 spaces **and** 2 decimals. Formats can be combined. |

```
💰 Savings  ₹   1500.00
💰 Current  ₹    300.00
💰 Salary   ₹   1500.00
```

## New idea 11: Total on exit

```rust
let mut total = 0.0;
for balance in balances {
    total += balance;
}
```

`for balance in balances` walks the array **values** directly (no index needed). The `mut total` box adds them up. It's Part 3's "sum of 1 to N" challenge in real life!

## New idea 12: Why the PIN moved from `const` to `let mut`

Before, the PIN was `const PIN: &str = "1234";`. But a `const` can **never** change, so a "Change PIN" option is impossible. So now:

```rust
const STARTING_PIN: &str = "1234";
...
let mut pin = STARTING_PIN.to_string();
```

| Piece | Meaning |
|---|---|
| `STARTING_PIN` | Still a `const`: the PIN you **start** with. |
| `let mut pin` | The **real**, changeable PIN. |
| `.to_string()` | Turns the fixed text `&str` into an owned `String` we're allowed to replace. |

Later, `pin = new_pin;` puts the new PIN in the box. **Rule of thumb:** if something might ever change while the program runs, it's `let mut`, not `const`.

## New idea 13: Change PIN, step by step, and `.chars().all(...)`

```rust
"6" => {
    println!("Enter your current PIN:");
    if read_input() != pin {
        println!("❌ Wrong PIN. PIN not changed.");
        continue;
    }
    println!("Enter a new 4-digit PIN:");
    let new_pin = read_input();
    if !is_valid_pin(&new_pin) {
        println!("❌ A PIN must be exactly 4 digits. PIN not changed.");
        continue;
    }
    println!("Type the new PIN again:");
    if read_input() != new_pin {
        println!("❌ The two PINs don't match. PIN not changed.");
        continue;
    }
    pin = new_pin;
    println!("✅ PIN changed.");
    history.push("PIN changed".to_string());
}
```

Three checks, and each one `continue`s back to the menu if it fails. Only if **all** pass do we reach `pin = new_pin;`. This "check and bail out early" style keeps the happy path at the bottom, without deep nesting.

The PIN check:

```rust
fn is_valid_pin(text: &str) -> bool {
    text.len() == 4 && text.chars().all(|c| c.is_ascii_digit())
}
```

| Piece | Meaning |
|---|---|
| `text.len() == 4` | Exactly 4 characters. |
| `&&` | **And** both must be true. |
| `.chars()` | Walk the text **one character** at a time: `'5'`, `'6'`, `'7'`, `'8'`. |
| `.all(...)` | "Is the test true for **every** character?" Python: `all(...)` |
| `\|c\| c.is_ascii_digit()` | A **closure**: a tiny nameless function. `\|c\|` is its input (one character), and `c.is_ascii_digit()` is its answer: is `c` one of `0`–`9`? Python: `lambda c: c.isdigit()` |

Python equivalent: `len(text) == 4 and all(c.isdigit() for c in text)`. So `"12a4"` fails because `'a'` is not a digit. (Closures get their own part later. For now, read `|c| ...` as "for each `c`, check ...".)

## New idea 14: The daily withdrawal limit

```rust
let mut withdrawn_today: f64 = 0.0;
...
if withdrawn_today + amount > DAILY_LIMIT {
    println!(
        "❌ Daily limit is ₹{DAILY_LIMIT:.2}. You can still withdraw ₹{:.2} today.",
        DAILY_LIMIT - withdrawn_today
    );
    continue;
}
if withdraw(&mut balances[acc], amount, minimum_balance(acc)) {
    withdrawn_today += amount;
    ...
}
```

1. `withdrawn_today` lives **outside** the loop, like `balances` and `history`, so it remembers all withdrawals.
2. **Before** withdrawing: "would this push today's total over ₹2000?" If yes, refuse and say how much is left.
3. Only **after** a successful withdrawal do we add to `withdrawn_today`, so a refused withdrawal doesn't use up the limit.

Here "today" means "this run of the program". A real bank would reset it at midnight using the clock.

## 🧯 Common mistakes, and the REAL compiler errors

I broke the program on purpose in different ways and copied what Rust says. Rust's error messages are famous for being helpful. **Read the `help:` line first**: it usually contains the fix.

### Mistake 1: forgetting `mut`
```rust
let balances: [f64; 3] = [1000.0, 500.0, 2500.0];   // no `mut`
```
```text
error[E0596]: cannot borrow `balances[_]` as mutable, as `balances` is not declared as mutable
327 |     let balances: [f64; 3] = [1000.0, 500.0, 2500.0];
    |         ^^^^^^^^ not mutable
379 |                 deposit(&mut balances[acc], amount);
    |                         ------------------ cannot borrow as mutable
```
**Meaning:** you can't lend something "for changing" if it isn't changeable itself. Rust even lists **every** place that tried. **Fix:** `let mut balances`.

### Mistake 2: forgetting `&mut` when calling
```rust
deposit(balances[acc], amount);
```
```text
error[E0308]: mismatched types
379 |                 deposit(balances[acc], amount);
    |                         ^^^^^^^^^^^^^ expected `&mut f64`, found `f64`
help: consider mutably borrowing here
```
**Meaning:** the function asked for an **arrow** (`&mut f64`), but you handed it a **number** (`f64`). **Fix:** `deposit(&mut balances[acc], amount)`.

### Mistake 3: forgetting `*` inside the function
```rust
balance += amount;   // no `*`
```
```text
error[E0368]: binary assignment operation `+=` cannot be applied to type `&mut f64`
help: `+=` can be used on `f64` if you dereference the left-hand side
251 |     *balance += amount;
    |     +
```
**Meaning:** you tried to add money to the **arrow** instead of the number it points to. The `+` under the code shows **exactly** where to type `*`.

### Mistake 4: trying to change a `const`
```rust
MAX_ATTEMPTS = 5;
```
```text
error[E0070]: invalid left-hand side of assignment
    |                                ------------ ^
    |                                cannot assign to this expression
```
**Meaning:** a `const` is not a box at all. It's a fixed value, so there's nothing to assign to. This is exactly why the PIN had to become `let mut pin`.

### Mistake 5: `500` instead of `500.0`
```rust
const MIN_SAVINGS_BALANCE: f64 = 500;
```
```text
error[E0308]: mismatched types
78 | const MIN_SAVINGS_BALANCE: f64 = 500;
   |                            ---   ^^^ expected `f64`, found integer
help: use a float literal
78 | const MIN_SAVINGS_BALANCE: f64 = 500.0;
```
**Meaning:** Rust never quietly turns a whole number into a decimal. Python would; Rust makes you write `500.0`.

### Mistake 6: removing the `_ =>` arm
```text
error[E0004]: non-exhaustive patterns: `&_` not covered
    = note: `&str` cannot be matched exhaustively, so a wildcard `_` is necessary
```
**Meaning:** the user could type **any** text, and `match` must handle every possibility. `_` is the "everything else" arm.

### Mistake 7: wrong array size
```rust
let mut balances: [f64; 3] = [1000.0, 500.0];   // only 2 values
```
```text
error[E0308]: mismatched types
    |                       --------   ^^^^^^^^^^^^^^^ expected an array with a size of 3, found one with a size of 2
```
**Meaning:** the size is part of an array's **type**. This is why challenge 1 (adding a 4th account) is safe: Rust shows you every place you forgot to update.

### Mistake 8: index out of range
```rust
let _x = ACCOUNT_NAMES[3];   // indexes are 0, 1, 2
```
```text
error: this operation will panic at runtime
    |                                      ^^^^^^^^^^^^^^^^ index out of bounds: the length is 3 but the index is 3
```
**Meaning:** `[3]` is the 4th item, and there are only 3. Rust caught it **before running**. (If the index came from user input, Rust would instead stop the program with a "panic" at that moment, never reading random memory. That's why `choose_account` checks `1..=3` first.)

### Mistake 9: a `;` after the value to return
```rust
} else {
    0.0;      // the `;` turns the value into a statement
}
```
```text
error[E0308]: mismatched types
235 | |         0.0;
    | |            - help: remove this semicolon to return this value
236 | |     }
    | |_____^ expected `f64`, found `()`
```
**Meaning:** with `;`, the branch gives back **nothing**, written `()` (Rust's "empty value", like Python's `None`). The function promised an `f64`. **Fix:** remove the `;`.

---

## 🐍 Python ↔ 🦀 Rust cheat sheet for this part

| Idea | Python | Rust (this program) |
|---|---|---|
| Constant | `DAILY_LIMIT = 2000.0` (just a convention) | `const DAILY_LIMIT: f64 = 2000.0;` (enforced) |
| Fixed list | `balances = [1000.0, 500.0, 2500.0]` | `let mut balances: [f64; 3] = [1000.0, 500.0, 2500.0];` |
| Growing list | `history = []` | `let mut history: Vec<String> = Vec::new();` |
| Add to list | `history.append(x)` | `history.push(x);` |
| Length | `len(history)` | `history.len()` |
| Empty? | `if not history:` | `if history.is_empty()` |
| f-string to a variable | `s = f"₹{amount:.2f}"` | `let s = format!("₹{amount:.2}");` |
| Loop with position | `for i, x in enumerate(history):` | `for (i, x) in history.iter().enumerate()` |
| Not | `if not login(pin):` | `if !login(&pin)` |
| One-line if/else value | `a if cond else b` | `if cond { a } else { b }` |
| Every char is a digit | `all(c.isdigit() for c in t)` | `t.chars().all(\|c\| c.is_ascii_digit())` |
| Lambda | `lambda c: c.isdigit()` | `\|c\| c.is_ascii_digit()` |
| Change a caller's number | not possible; return a new value | pass `&mut x`, write `*x += 1` |

---

## 📚 Glossary

| Word | Meaning |
|---|---|
| **const** | A value fixed at compile time; can never change. |
| **array** `[T; N]` | A list of exactly `N` items of type `T`. Size never changes. |
| **Vec** `Vec<T>` | A list of `T` that can grow and shrink. |
| **index** | A position in a list, starting at 0. Always a `usize`. |
| **usize** | The whole-number type for sizes and positions. |
| **borrow** `&` | Lend a value without giving it away. `&x` = read only. |
| **mutable borrow** `&mut` | Lend a value **with permission to change it**. Only one at a time. |
| **dereference** `*` | Follow a borrow (the "arrow") to the actual value. |
| **bool** | `true` or `false`. |
| **match guard** | An `if` on a match arm: `Ok(x) if x > 0.0 =>`. |
| **expression** | Code that produces a value (`if / else` without `;`, `a + b`). |
| **statement** | Code that does something but produces no value (ends with `;`). |
| **closure** | A tiny nameless function: `\|c\| c.is_ascii_digit()`. |
| **macro** | A name ending in `!` (`println!`, `format!`) that writes code for you. |
| **panic** | Rust stopping the program on purpose because something impossible happened (like index 3 of 3 items). |

---

## Example run

```
=== 🏦 Rusty Bank ===
Enter your PIN (attempt 1 of 3): 1234
🔓 Welcome back!

Enter the choice: 3
Withdraw from which account? 1          (Savings has ₹1000)
How much to withdraw? 600
❌ Refused: Savings must keep ₹500.00. You can take at most ₹500.00.

How much to withdraw? 500
✅ Withdrew ₹500.00 from Savings. New balance: ₹500.00

Enter the choice: 3
Withdraw from which account? 3
How much to withdraw? 1600
❌ Daily limit is ₹2000.00. You can still withdraw ₹1500.00 today.

How much to withdraw? 1500
✅ Withdrew ₹1500.00 from Salary. New balance: ₹1000.00

Enter the choice: 4
Transfer FROM which account? 3
Transfer TO which account? 2
How much to transfer? 300
✅ Moved ₹300.00 from Salary to Current.

Enter the choice: 6
Enter your current PIN: 1234
Enter a new 4-digit PIN: 12a4
❌ A PIN must be exactly 4 digits. PIN not changed.
   ...later: 5678, then 5678 again
✅ PIN changed.

Enter the choice: 1
💰 Savings  ₹    500.00
💰 Current  ₹    800.00
💰 Salary   ₹    700.00
🏧 Cash you can still withdraw today: ₹0.00

Enter the choice: 5
📜 Transaction history:
  1. Withdraw  -₹500.00 ← Savings (balance ₹500.00)
  2. Withdraw  -₹1500.00 ← Salary (balance ₹1000.00)
  3. Transfer   ₹300.00: Salary → Current (balances ₹700.00 / ₹800.00)
  4. PIN changed

Enter the choice: 7
👋 Goodbye! 4 history entries. Total money in all accounts: ₹2000.00
```

Three wrong PINs at login instead:
```
❌ Wrong PIN. (x3)
🔒 Too many wrong attempts. Card blocked!
```

---

## 🏋️ Challenge (try it yourself first!)

1. Add a 4th account, **"Fixed Deposit"**, that you can't withdraw from at all. (Hint: the `3` in two types, both arrays, and `minimum_balance`. The compiler tells you if the arrays don't match.)
2. Make the daily limit also count **transfers out of Savings**.
3. Add "Last 3 transactions" to option 5. (Hint: if `history.len() > 3`, start the loop at `history.len() - 3`.)
4. 🤔 Change the PIN to `5678`, quit and run again. Which PIN works now, and why? (Hint: where does the program keep the new PIN?)
5. 🤔 Deposit `0.1`, then `0.2`. Is the balance exactly what you expect? (Hint: search "floating point 0.1 + 0.2". This is why real banks store money as whole **paise** in an integer.)

> 🔜 In **Part 12** we'll rebuild this bank with a `struct BankAccount` (name + balance + minimum + history in one box) and methods like `savings.withdraw(500.0)`.
