//! # Rusty Bank: a simple banking system in Rust (Part 4)
//!
//! ## What the program does
//! 1. Asks for a PIN (3 tries). Three wrong PINs = card blocked, program ends.
//! 2. Shows a menu for THREE accounts (Savings, Current, Salary):
//!    check balances, deposit, withdraw, transfer, transaction history, change PIN, exit.
//! 3. Enforces two bank rules:
//!    - Savings must always keep at least ₹500 (minimum balance).
//!    - You can withdraw at most ₹2000 cash per day (daily limit).
//!
//! ## How the data is organised (the "mental picture")
//! ```text
//!   index:            0          1          2
//!   ACCOUNT_NAMES = ["Savings", "Current", "Salary"]   ← fixed names (const)
//!   balances      = [ 1000.0,    500.0,     2500.0  ]   ← changing money (let mut)
//!   history       = ["Deposit ...", "Withdraw ...", ...] ← grows forever (Vec)
//! ```
//! The two arrays "line up": position 1 is the Current account in BOTH.
//!
//! ## New Rust ideas in this part
//! - `const` vs `let mut`: what can never change vs what may change.
//! - Arrays `[T; N]` (fixed size) vs `Vec<T>` (can grow).
//! - `usize`: the number type for positions (indexes) in a list.
//! - `&mut`: lending a value to a function so the function can change it, and `*` to reach it.
//! - Functions that return `bool`, `!` (not), and `if / else` that gives back a value.
//! - Match guards: `Ok(x) if x > 0.0 => ...`.
//! - `format!`, `.push()`, `.iter().enumerate()`, `.chars().all(|c| ...)` (a closure).
//!
//! Every comment below explains not only WHAT a line does but WHY it's written that way.

// `use` brings a tool into this file so we can write its short name.
// `std` = Rust's standard library (comes with Rust, no install needed).
// `io`  = its Input/Output module. Afterwards we write `io::stdin()`
//         instead of the long `std::io::stdin()`.
// Python equivalent: `import sys`.
use std::io;

// ===========================================================================
// CONSTANTS
// ---------------------------------------------------------------------------
// A `const` is a value baked into the program when it is compiled.
// - It can NEVER change while the program runs (not even with `mut`).
// - Its type MUST be written (Rust won't guess it for a const).
// - It lives outside any function, so EVERY function below can use it.
// - Names are SCREAMING_SNAKE_CASE by convention (Rust warns if you don't).
// Why use them? Magic numbers like `500.0` scattered in the code are hard to
// understand and easy to forget when a rule changes. With a const, the rule has
// a NAME and lives in ONE place.
// ===========================================================================

// The PIN you start with. `&str` = "a borrowed piece of text"; text written in
// quotes directly in the code is always a `&str`.
// This is NOT the PIN we check against later! The real PIN must be changeable
// ("Change PIN" option), and a const can't change. So `main` copies this into a
// `let mut pin` box. (A real bank would never store a PIN in the code, of course.)
const STARTING_PIN: &str = "1234";

// How many PIN guesses you get. `u32` = unsigned (no minus) 32-bit whole number.
// It matches the type of `attempt` in the `for` loop in `login`.
const MAX_ATTEMPTS: u32 = 3;

// An ARRAY: a fixed-size list where every item has the same type.
// `[&str; 3]` reads as "an array of `&str`, exactly 3 of them".
// The `; 3` is part of the TYPE: an array of 3 and an array of 4 are different
// types, so Rust catches it at compile time if `balances` doesn't also have 3.
// Index:                         0          1          2
const ACCOUNT_NAMES: [&str; 3] = ["Savings", "Current", "Salary"];

// A NAME for the index 0. `account == SAVINGS` explains itself;
// `account == 0` makes the reader scroll up to find out what 0 means.
// `usize` because indexes in Rust are always `usize` (see `choose_account`).
const SAVINGS: usize = 0;

// Bank rule 1: Savings must always keep at least this much money.
// `f64` = 64-bit decimal number, the same type as the balances.
// Written as `500.0`, not `500`: Rust never mixes whole numbers and decimals
// silently, so comparing an `f64` with `500` would be a compile error.
const MIN_SAVINGS_BALANCE: f64 = 500.0;

// Bank rule 2: the most cash you can withdraw in one day.
// Here "one day" = one run of the program (we don't read the clock yet).
const DAILY_LIMIT: f64 = 2000.0;

// ===========================================================================
// INPUT HELPERS
// ---------------------------------------------------------------------------
// Small functions that each do ONE job. `main` calls them in one line instead
// of repeating the same 4-5 lines every time it needs input.
// ===========================================================================

// Reads one line from the keyboard and gives it back as clean text.
// `-> String`: this function gives back an owned, growable piece of text.
fn read_input() -> String {
    // An empty, changeable text box. `mut` because `read_line` will fill it.
    let mut input = String::new();

    // `io::stdin()`       → a handle to the keyboard ("standard input").
    // `.read_line(...)`   → wait for Enter, then APPEND the line to our box.
    // `&mut input`        → LEND the box to `read_line`, allowing it to write
    //                       into it. We still own the box afterwards.
    // `.expect("...")`    → `read_line` returns a `Result` (Ok / Err). If it is
    //                       an Err (very rare: e.g. the input stream is closed),
    //                       crash with this message. Rust forces us to decide;
    //                       it will warn if we ignore a possible error.
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");

    // The box now holds e.g. "500\n" (the "\n" is the Enter key).
    // `.trim()`      → cut spaces/Enter from both ends. Gives a VIEW (`&str`)
    //                  into `input`, not new text.
    // `.to_string()` → copy that view into a NEW `String`. Needed because `input`
    //                  is destroyed at the `}` below, and a view into destroyed
    //                  text is not allowed to leave the function.
    // No `;` → this value is what the function gives back.
    input.trim().to_string()
}

// Keeps asking until the user types a money amount bigger than 0.
// `-> f64`: gives back a decimal number, because money can have paise (99.50).
fn read_amount() -> f64 {
    // `loop` = repeat forever. The only way out is the `return` below.
    loop {
        // `read_input()`      → the typed text, e.g. "250.75"
        // `.parse::<f64>()`   → try to turn it into an f64. The `::<f64>` part
        //                       (the "turbofish" 🐟) tells `parse` which type to
        //                       make. It gives back `Result<f64, ...>`:
        //                       Ok(250.75) on success, Err(...) for text like "abc".
        // `match` then checks the arms TOP TO BOTTOM and runs the first that fits.
        match read_input().parse::<f64>() {
            // A MATCH GUARD: "it is Ok, AND the number inside is > 0.0".
            // `amount` is a new box holding the number from inside `Ok(...)`.
            // `return amount` gives the number back AND leaves the function,
            // which also ends the `loop`.
            //
            // Why `.is_finite()`? The text "inf" (infinity) is a VALID f64, and it
            // is bigger than 0. Without this check you could deposit ₹inf!
            Ok(amount) if amount.is_finite() && amount > 0.0 => return amount,

            // Reached only if the guard above failed: it IS a number, but 0,
            // negative, infinite or NaN ("not a number"). `_` = "there's a value here, but I don't need it".
            Ok(_) => println!("The amount must be a normal number above 0. Try again:"),

            // Not a number at all ("abc", "", "5o0"). The loop goes round again.
            Err(_) => println!("Please type a number like 500 or 99.50:"),
        }
        // Rust demands that `match` covers EVERY possibility. Ok-with-guard,
        // Ok-anything-else and Err together cover everything, so it compiles.
    }
}

// Lists the accounts and keeps asking until the user picks a valid one.
// `question: &str` → the caller passes the question text, so this ONE function
//                    serves "Deposit into...", "Transfer FROM..." and so on.
// `-> usize`       → gives back the INDEX (0, 1 or 2). Humans count from 1,
//                    arrays count from 0, so this function translates.
fn choose_account(question: &str) -> usize {
    println!("{question}");

    // `0..ACCOUNT_NAMES.len()` = 0, 1, 2. `..` stops BEFORE the end (3), which is
    // exactly right for indexes: the last valid index is always len - 1.
    for i in 0..ACCOUNT_NAMES.len() {
        // Show `i + 1` (1, 2, 3) to the human; `ACCOUNT_NAMES[i]` reads item i.
        println!("  {}) {}", i + 1, ACCOUNT_NAMES[i]);
    }

    loop {
        // Parse as `usize` directly: negative numbers ("-1") fail to parse,
        // so they land in the `_` arm automatically.
        match read_input().parse::<usize>() {
            // Guard: only 1..=3 allowed. `&&` = both conditions must be true.
            // `number - 1` turns the human number into an index (1 → 0).
            Ok(number) if number >= 1 && number <= ACCOUNT_NAMES.len() => return number - 1,
            // `_` alone = "anything else at all": text, 0, 7, -1...
            _ => println!("Please type a number from 1 to {}:", ACCOUNT_NAMES.len()),
        }
    }
}

// ===========================================================================
// LOGIN AND PIN
// ===========================================================================

// Gives back `true` if the user types the right PIN within MAX_ATTEMPTS tries.
// `pin: &str` → we only need to READ the PIN, so we BORROW it as text.
//               `main` owns the real PIN (a `String`) and lends it with `&pin`.
fn login(pin: &str) -> bool {
    // `1..=MAX_ATTEMPTS` = 1, 2, 3 (`..=` INCLUDES the end, see Part 3).
    for attempt in 1..=MAX_ATTEMPTS {
        // `{attempt}` and `{MAX_ATTEMPTS}` print variables/constants by name.
        println!("Enter your PIN (attempt {attempt} of {MAX_ATTEMPTS}):");

        // `read_input()` gives a `String`, `pin` is a `&str`. Rust lets you
        // compare these two with `==` directly; it compares the letters.
        if read_input() == pin {
            // Correct! `return` leaves the function immediately, so the
            // remaining attempts never run.
            return true;
        }
        println!("❌ Wrong PIN.");
    }
    // We only get here if all rounds of the loop finished without a `return`,
    // i.e. every attempt was wrong. No `;` → this is the value given back.
    false
}

// A valid PIN is exactly 4 characters, and every character is a digit 0-9.
// Returns `bool`, so it reads naturally: `if is_valid_pin(&new_pin) { ... }`.
fn is_valid_pin(text: &str) -> bool {
    // `text.len() == 4`  → exactly 4 characters long (for digits, bytes = characters).
    // `&&`               → AND. If the left side is false, Rust doesn't even
    //                      check the right side ("short-circuit"), like Python's `and`.
    // `.chars()`         → walk the text one character at a time: '5','6','7','8'.
    // `.all(...)`        → true only if the test is true for EVERY character.
    // `|c| c.is_ascii_digit()` → a CLOSURE: a tiny function with no name.
    //                      `|c|` is its input (one character), and
    //                      `c.is_ascii_digit()` its answer (is c in '0'..='9'?).
    //                      Python: `all(c.isdigit() for c in text)`.
    text.len() == 4 && text.chars().all(|c| c.is_ascii_digit())
}

// ===========================================================================
// BANK RULES AND ACTIONS
// ===========================================================================

// How much money must always STAY in this account?
// Savings → ₹500 (the rule). Every other account → ₹0 (just "no overdraft").
fn minimum_balance(account: usize) -> f64 {
    // In Rust, `if / else` is an EXPRESSION: it produces a value.
    // Both branches end WITHOUT `;`, so the whole `if` evaluates to either
    // MIN_SAVINGS_BALANCE or 0.0, and since it's the last thing in the
    // function, that value is returned.
    // Python: `return MIN_SAVINGS_BALANCE if account == SAVINGS else 0.0`
    // Both branches must give the SAME type (here both are f64).
    if account == SAVINGS {
        MIN_SAVINGS_BALANCE
    } else {
        0.0
    }
}

// Adds money to ONE account.
// `balance: &mut f64` → NOT a copy of the number, but a mutable BORROW of the
//                       real number that lives inside `balances` in `main`.
//                       Think: an arrow pointing at the real balance, with
//                       permission to change what it points at.
// `amount: f64`       → a plain copy; we only read it.
// No `-> ...`         → returns nothing; its whole job is the change it makes.
fn deposit(balance: &mut f64, amount: f64) {
    // `balance` is the ARROW; `*balance` is the NUMBER at the end of the arrow.
    // `*` is called "dereferencing" ("follow the reference").
    // `+=` adds in place: `*balance = *balance + amount`.
    // Without `*`, Rust errors: you can't add a number to an arrow.
    *balance += amount;
}

// Takes money out of ONE account, but only if the rules allow it.
// `minimum` → how much must stay behind (from `minimum_balance`).
// `-> bool` → true = done, false = refused. The caller decides what to print.
// Splitting "do it" from "talk about it" keeps this function reusable: the
// transfer option uses it too, with its own messages.
fn withdraw(balance: &mut f64, amount: f64, minimum: f64) -> bool {
    // "Would the balance AFTER taking `amount` be below the minimum?"
    // With minimum = 0.0 this is simply "do you have enough money?".
    if *balance - amount < minimum {
        // Refuse EARLY and leave. The balance is never touched, so a refused
        // withdrawal can't corrupt any money.
        return false;
    }
    // Only reached when the rule passed.
    *balance -= amount;
    true
}

// Explains WHY `withdraw` said no, with the right message for the account.
// `balance: f64` → a COPY is enough here; we only read it, never change it.
fn explain_refusal(account: usize, balance: f64) {
    let minimum = minimum_balance(account);

    // How much could they take? Balance minus what must stay.
    // `.max(0.0)` → "the bigger of this and 0.0". If a balance were ever below
    // the minimum, this shows ₹0.00 instead of a confusing negative number.
    let available = (balance - minimum).max(0.0);

    if minimum > 0.0 {
        // The account has a minimum rule (Savings): mention it.
        // `println!(...)` can be split over lines like any function call.
        println!(
            "❌ Refused: {} must keep ₹{minimum:.2}. You can take at most ₹{available:.2}.",
            ACCOUNT_NAMES[account]
        );
    } else {
        // No special rule, so it was simply not enough money.
        println!("❌ Not enough money in {}. Balance: ₹{balance:.2}", ACCOUNT_NAMES[account]);
    }
}

// ===========================================================================
// MAIN: the program starts here
// ===========================================================================

fn main() {
    println!("=== 🏦 Rusty Bank ===");

    // The REAL, changeable PIN. `.to_string()` copies the fixed `&str` text
    // into a `String` we own, so we are allowed to replace it later.
    // `mut` because option 6 does `pin = new_pin;`.
    let mut pin = STARTING_PIN.to_string();

    // `login(&pin)` → lend the PIN for reading; get back true/false.
    // `!`           → NOT: flips the answer. So this reads:
    //                 "if login did NOT succeed".
    if !login(&pin) {
        println!("🔒 Too many wrong attempts. Card blocked!");
        // `return` inside `main` leaves `main`, and when `main` ends the
        // whole program ends. Nothing below runs.
        return;
    }
    println!("🔓 Welcome back!");

    // ---- The program's MEMORY ---------------------------------------------
    // These boxes are created BEFORE the `loop`, so they survive every round
    // of it. If they were created inside the loop, they would be reset to
    // their starting values every time the menu is shown, and every deposit
    // would be "forgotten".

    // The money. `[f64; 3]` = exactly three decimals.
    // balances[0] = Savings, balances[1] = Current, balances[2] = Salary,
    // lining up with ACCOUNT_NAMES by position.
    let mut balances: [f64; 3] = [1000.0, 500.0, 2500.0];

    // The transaction history. `Vec<String>` = a growable list of texts.
    // We don't know how many transactions there will be, so a fixed-size
    // array won't do. `Vec::new()` starts empty. Python: `history = []`.
    let mut history: Vec<String> = Vec::new();

    // Cash withdrawn so far "today", for the daily limit.
    let mut withdrawn_today: f64 = 0.0;
    // -------------------------------------------------------------------------

    // The main menu loop. Runs until option 7 does `break`.
    loop {
        // "\n" at the start prints an empty line first, for spacing.
        println!("\nChoose an option:");
        println!("  1) Check balances");
        println!("  2) Deposit");
        println!("  3) Withdraw");
        println!("  4) Transfer between accounts");
        println!("  5) Transaction history");
        println!("  6) Change PIN");
        println!("  7) Exit");
        println!("Enter the choice:");

        // `read_input()` gives a `String`. `.as_str()` gives a `&str` view of
        // it, because the patterns "1", "2"... are `&str`, and `match` needs
        // the types to match.
        match read_input().as_str() {
            // ---------------------------------------------------------------
            // 1) CHECK BALANCES
            // ---------------------------------------------------------------
            "1" => {
                for i in 0..balances.len() {
                    // `{:<8}`    → left-align the name in 8 spaces.
                    // `{:>10.2}` → right-align the money in 10 spaces, 2 decimals.
                    // Together they make tidy columns.
                    println!("💰 {:<8} ₹{:>10.2}", ACCOUNT_NAMES[i], balances[i]);
                }
                println!("🏧 Cash you can still withdraw today: ₹{:.2}", DAILY_LIMIT - withdrawn_today);
            }

            // ---------------------------------------------------------------
            // 2) DEPOSIT
            // ---------------------------------------------------------------
            "2" => {
                let acc = choose_account("Deposit into which account?");
                println!("How much to deposit?");
                let amount = read_amount();

                // `&mut balances[acc]` → lend ONLY the one balance at position
                // `acc`, with permission to change it. `deposit` never sees the
                // other accounts, so it can't touch them by mistake.
                deposit(&mut balances[acc], amount);

                println!("✅ Deposited ₹{amount:.2} into {}. New balance: ₹{:.2}", ACCOUNT_NAMES[acc], balances[acc]);

                // `format!` works exactly like `println!`, but instead of
                // printing, it GIVES BACK the text as a `String`.
                // `.push(...)` adds it to the END of the history list.
                // Order matters: we push AFTER `deposit`, so `balances[acc]`
                // already holds the balance after the transaction.
                history.push(format!(
                    "Deposit   +₹{amount:.2} → {} (balance ₹{:.2})",
                    ACCOUNT_NAMES[acc], balances[acc]
                ));
            }

            // ---------------------------------------------------------------
            // 3) WITHDRAW (cash): two rules, checked in order
            // ---------------------------------------------------------------
            "3" => {
                let acc = choose_account("Withdraw from which account?");
                println!("How much to withdraw?");
                let amount = read_amount();

                // Rule 1: the daily cash limit. Check BEFORE touching money.
                if withdrawn_today + amount > DAILY_LIMIT {
                    println!(
                        "❌ Daily limit is ₹{DAILY_LIMIT:.2}. You can still withdraw ₹{:.2} today.",
                        DAILY_LIMIT - withdrawn_today
                    );
                    // `continue` = skip the rest of THIS loop round and go
                    // straight back to the top (the menu).
                    continue;
                }

                // Rule 2 (inside `withdraw`): enough money, and Savings keeps
                // its minimum. `withdraw` both DOES it and ANSWERS "did it work?".
                if withdraw(&mut balances[acc], amount, minimum_balance(acc)) {
                    // Count it towards today's limit ONLY when it really happened,
                    // so a refused withdrawal doesn't use up the limit.
                    withdrawn_today += amount;
                    println!("✅ Withdrew ₹{amount:.2} from {}. New balance: ₹{:.2}", ACCOUNT_NAMES[acc], balances[acc]);
                    history.push(format!(
                        "Withdraw  -₹{amount:.2} ← {} (balance ₹{:.2})",
                        ACCOUNT_NAMES[acc], balances[acc]
                    ));
                } else {
                    // `balances[acc]` (no `&mut`) passes a COPY of the number.
                    explain_refusal(acc, balances[acc]);
                }
            }

            // ---------------------------------------------------------------
            // 4) TRANSFER = withdraw from one + deposit into another
            // ---------------------------------------------------------------
            "4" => {
                let from = choose_account("Transfer FROM which account?");
                let to = choose_account("Transfer TO which account?");
                if from == to {
                    println!("❌ Pick two different accounts.");
                    continue; // back to the menu
                }
                println!("How much to transfer?");
                let amount = read_amount();

                // No new maths: reuse both functions.
                // 1. Try to withdraw. Because `withdraw` checks the minimum, the
                //    Savings ₹500 rule protects transfers automatically.
                // 2. ONLY if that worked, deposit. So money is never created
                //    (deposit without withdraw) or lost (withdraw without deposit).
                // The daily limit is for CASH, and a transfer keeps the money inside
                // the bank, so it isn't checked here.
                if withdraw(&mut balances[from], amount, minimum_balance(from)) {
                    deposit(&mut balances[to], amount);
                    println!("✅ Moved ₹{amount:.2} from {} to {}.", ACCOUNT_NAMES[from], ACCOUNT_NAMES[to]);
                    history.push(format!(
                        "Transfer   ₹{amount:.2}: {} → {} (balances ₹{:.2} / ₹{:.2})",
                        ACCOUNT_NAMES[from], ACCOUNT_NAMES[to], balances[from], balances[to]
                    ));
                } else {
                    explain_refusal(from, balances[from]);
                }
            }

            // ---------------------------------------------------------------
            // 5) TRANSACTION HISTORY
            // ---------------------------------------------------------------
            "5" => {
                // `.is_empty()` → true when the list has no items.
                if history.is_empty() {
                    println!("📭 No transactions yet.");
                } else {
                    println!("📜 Transaction history:");
                    // `.iter()`      → walk the items WITHOUT removing them
                    //                  (we only look; the history stays intact).
                    // `.enumerate()` → pair each item with its position:
                    //                  (0, first), (1, second), ...
                    // `(i, entry)`   → unpack each pair into two boxes.
                    // Python: `for i, entry in enumerate(history):`
                    for (i, entry) in history.iter().enumerate() {
                        println!("  {}. {entry}", i + 1); // show 1-based numbers
                    }
                }
            }

            // ---------------------------------------------------------------
            // 6) CHANGE PIN: three checks, each one bails out early on failure
            // ---------------------------------------------------------------
            "6" => {
                // Check 1: prove you know the current PIN.
                // `!=` = "is not equal to".
                println!("Enter your current PIN:");
                if read_input() != pin {
                    println!("❌ Wrong PIN. PIN not changed.");
                    continue;
                }

                // Check 2: the new PIN must be 4 digits.
                println!("Enter a new 4-digit PIN:");
                let new_pin = read_input();
                // `&new_pin` lends the String as `&str` to the checker.
                if !is_valid_pin(&new_pin) {
                    println!("❌ A PIN must be exactly 4 digits. PIN not changed.");
                    continue;
                }

                // Check 3: typed the same twice (protects against typos).
                println!("Type the new PIN again:");
                if read_input() != new_pin {
                    println!("❌ The two PINs don't match. PIN not changed.");
                    continue;
                }

                // All checks passed. Put the new PIN in the `mut` box.
                // The old String is dropped (freed) automatically.
                // `new_pin` is MOVED into `pin`: from now on `new_pin` can't be
                // used anymore (ownership, Stage 3), and we don't need it.
                pin = new_pin;
                println!("✅ PIN changed.");
                // "PIN changed" is a `&str`; the Vec holds `String`s, so convert.
                history.push("PIN changed".to_string());
            }

            // ---------------------------------------------------------------
            // 7) EXIT
            // ---------------------------------------------------------------
            "7" => {
                // Add up all balances. `0.0` (not `0`) so Rust knows it's an f64.
                let mut total = 0.0;
                // `for balance in balances` walks the VALUES directly, no index.
                // (f64 is a simple Copy type, so the array is copied, not used up.)
                for balance in balances {
                    total += balance;
                }
                println!("👋 Goodbye! {} history entries. Total money in all accounts: ₹{total:.2}", history.len());
                // `break` leaves the `loop`; `main` then ends, and so does the program.
                break;
            }

            // Anything else ("8", "abc", ""): the catch-all. Without `_`,
            // `match` wouldn't compile, because a String can be any text.
            _ => println!("Please type a number from 1 to 7."),
        }
    }
}

// ===========================================================================
// TESTS, added in Part 19. Run: cargo test --bin banking_system
// ===========================================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_withdrawal_takes_the_money() {
        let mut balance = 1000.0;
        assert!(withdraw(&mut balance, 400.0, 500.0));
        assert_eq!(balance, 600.0);
    }

    #[test]
    fn a_refused_withdrawal_changes_nothing() {
        let mut balance = 1000.0;
        assert!(!withdraw(&mut balance, 600.0, 500.0));
        assert_eq!(balance, 1000.0);
    }

    #[test]
    fn only_savings_has_a_minimum() {
        assert_eq!(minimum_balance(SAVINGS), 500.0);
        assert_eq!(minimum_balance(1), 0.0);
    }

    #[test]
    fn a_pin_is_exactly_four_digits() {
        assert!(is_valid_pin("0042"));
        for bad in ["", "123", "12345", "12a4", "-123"] {
            assert!(!is_valid_pin(bad), "{bad} should be refused");
        }
    }
}
