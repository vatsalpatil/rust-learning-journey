# Part 12: Bank Account 🏦 (Rusty Bank 2.0)

The bank from [Part 4](../Banking_System/Banking_System_README.md), rebuilt with the tools from the parts in between.

**Run:** `cargo run --bin bank_account`

```text
deposit savings 0.10        withdraw savings 100
transfer salary current 300 history savings        show        quit
```

**Learned:** methods that change data, private fields, `Result` with your own error type, `Display`, `?`, money as whole numbers.

---

## 🔁 Before and after

| | Part 4 | Now |
|---|---|---|
| Data | Separate lists that must line up | One `Account` with everything inside |
| Who checks the rules? | The code in `main` | The account itself |
| "Did it work?" | `bool` | `Result`, which also says **why not** |
| Money | `f64` | Whole paise (`u64`) |
| `0.1 + 0.2` | `0.30000000000000004` | exactly `0.30` |
| Deposit `inf` | Was possible at first! | Can't be typed: only digits are accepted |

Left out here to keep the focus: the PIN and the daily limit.

---

# 📖 The new ideas

## 1. ⭐ Rules nobody can skip

```rust
mod bank {
    pub struct Account {
        pub name: String,
        balance: u64,     // no `pub`: private
        ...
    }
}
```

Code outside the module can't touch `balance`. The only ways in are `deposit` and `withdraw`, and those check the rules. So "Savings keeps ₹500" is true **everywhere**, not only where somebody remembered to check.

## 2. ⭐ `Result<(), BankError>`

```rust
enum BankError {
    ZeroAmount,
    NotEnough { available: u64 },
    TooLarge,
    ...
}
```

| Value | Meaning |
|---|---|
| `Ok(())` | It worked. `()` is "nothing", because there's nothing to give back |
| `Err(BankError::NotEnough { available })` | It failed, and here's how much you **can** take |

A `bool` could only say no. And if you ignore a `Result`, the compiler warns you.

## 3. `impl Display`: how it looks as text

`{}` uses `Display`. We write one message for each error, in one place, and then `println!("Refused: {error}")` works everywhere. Python: `__str__`.

## 4. `?` on a `Result`

```rust
accounts[from].withdraw(amount)?;
```

"If this failed, stop and give my caller the error. Otherwise continue." In `transfer`, that means a refused withdrawal never reaches the deposit.

And if the deposit fails? Then the money is put **back**. Money may never disappear halfway.

## 5. Money in whole paise

`f64` can't store 0.1 exactly. So we store ₹123.45 as `12345` paise and only add the dot when printing. `u64` also has no negative numbers, so an overdraft can't even be written down.

`checked_add` gives `None` when a number gets too big, instead of a wrong answer.

---

## 🧯 A mistake, and the REAL compiler error

```rust
accounts[0].balance = 1;
```
```text
error[E0616]: field `balance` of struct `Account` is private
202 |     accounts[0].balance = 1;
    |                 ^^^^^^^ private field
```
That's the point! Use `deposit` or `withdraw`.

## 🏋️ Challenge

1. Bring back the daily limit from Part 4. Which struct should know about it?
2. Add `open <name>` for a new account.
3. Turn the history into `Vec<Transaction>` with an `enum`, instead of text.

> 🔜 **Part 13:** `enum`, for values that are one of a few options.
