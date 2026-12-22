//! # Bank Account (Part 12): Rusty Bank, rebuilt
//!
//! Part 4 kept names, balances and history in separate lists that had to line up.
//! Here each account is ONE value that looks after its own money.
//! New ideas in this part:
//! - Methods with `&mut self`: the account changes itself.
//! - Private data + public methods = rules nobody can skip.
//! - `Result<(), BankError>`: "it worked" or "it failed, and here is WHY".
//! - Your own error `enum`, and `impl Display` to print it nicely.
//! - Money as whole paise (`u64`), so 0.1 + 0.2 is exactly 0.3.

use std::fmt;
use std::io;

// The module makes the fields private: code outside can't write `account.balance = ...`.
mod bank {
    use super::{BankError, rupees};

    #[derive(Debug)]
    pub struct Account {
        pub name: String,
        balance: u64, // in paise. `u64` can't be negative: an overdraft is impossible
        minimum: u64,
        history: Vec<String>,
    }

    impl Account {
        pub fn new(name: &str, balance: u64, minimum: u64) -> Self {
            Self { name: name.to_string(), balance, minimum, history: Vec::new() }
        }

        // The only way to SEE the balance from outside.
        pub fn balance(&self) -> u64 {
            self.balance
        }

        pub fn history(&self) -> &[String] {
            &self.history
        }

        // `Result<(), BankError>`: Ok(()) = fine (nothing to report), Err(e) = why not.
        pub fn deposit(&mut self, amount: u64) -> Result<(), BankError> {
            if amount == 0 {
                return Err(BankError::ZeroAmount);
            }
            // `checked_add` gives None if the number would get too big for a u64.
            // `.ok_or(...)` turns that None into an Err. `?` leaves early on Err.
            self.balance = self.balance.checked_add(amount).ok_or(BankError::TooLarge)?;
            self.log("Deposit ", amount);
            Ok(())
        }

        pub fn withdraw(&mut self, amount: u64) -> Result<(), BankError> {
            if amount == 0 {
                return Err(BankError::ZeroAmount);
            }
            // `saturating_sub` stops at 0 instead of going below it.
            let available = self.balance.saturating_sub(self.minimum);
            if amount > available {
                return Err(BankError::NotEnough { available });
            }
            self.balance -= amount;
            self.log("Withdraw", amount);
            Ok(())
        }

        // No `pub`: only the account itself writes its history.
        fn log(&mut self, what: &str, amount: u64) {
            self.history.push(format!("{what} {} (balance {})", rupees(amount), rupees(self.balance)));
        }
    }
}
use bank::Account;

// Every way a bank action can fail. `NotEnough` carries extra information.
#[derive(Debug, PartialEq)]
enum BankError {
    ZeroAmount,
    NotEnough { available: u64 },
    TooLarge,
    SameAccount,
    BadAmount,
}

// `Display` is what `{}` uses. Python: `def __str__(self):`
impl fmt::Display for BankError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            BankError::ZeroAmount => write!(f, "the amount must be more than 0"),
            BankError::NotEnough { available } => {
                write!(f, "not enough money, you can take at most {}", rupees(*available))
            }
            BankError::TooLarge => write!(f, "that amount is too large"),
            BankError::SameAccount => write!(f, "pick two different accounts"),
            BankError::BadAmount => write!(f, "type an amount like 500 or 99.50"),
        }
    }
}

// 12345 paise -> "₹123.45". `{:02}` = two digits, filled with zeros: 5 -> "05".
fn rupees(paise: u64) -> String {
    format!("₹{}.{:02}", paise / 100, paise % 100)
}

// "99.5" -> 9950 paise, using whole numbers only.
fn parse_amount(text: &str) -> Result<u64, BankError> {
    let (whole, part) = text.split_once('.').unwrap_or((text, "0"));
    let digits = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit());
    if !digits(whole) || !digits(part) || part.len() > 2 {
        return Err(BankError::BadAmount);
    }
    // `map_err` swaps the parse error for our own error type.
    let whole: u64 = whole.parse().map_err(|_| BankError::TooLarge)?;
    let mut paise: u64 = part.parse().map_err(|_| BankError::BadAmount)?;
    if part.len() == 1 {
        paise *= 10; // ".5" means 50 paise
    }
    whole.checked_mul(100).and_then(|p| p.checked_add(paise)).ok_or(BankError::TooLarge)
}

fn transfer(accounts: &mut [Account], from: usize, to: usize, amount: u64) -> Result<(), BankError> {
    if from == to {
        return Err(BankError::SameAccount);
    }
    accounts[from].withdraw(amount)?; // on Err: stop here, nothing was changed
    if let Err(error) = accounts[to].deposit(amount) {
        // Put the money back, so it never disappears.
        accounts[from].deposit(amount)?;
        return Err(error);
    }
    Ok(())
}

// Finds an account by name ("savings"), ignoring capitals.
fn find(accounts: &[Account], name: &str) -> Option<usize> {
    accounts.iter().position(|a| a.name.eq_ignore_ascii_case(name))
}

fn main() {
    println!("=== 🏦 Rusty Bank 2.0 ===");
    println!("Commands: show | deposit <account> <amount> | withdraw <account> <amount>");
    println!("          transfer <from> <to> <amount> | history <account> | quit");

    let mut accounts = vec![
        Account::new("Savings", 100_000, 50_000), // ₹1000, must keep ₹500
        Account::new("Current", 50_000, 0),
        Account::new("Salary", 250_000, 0),
    ];

    loop {
        let mut line = String::new();
        if io::stdin().read_line(&mut line).expect("Failed to read line") == 0 {
            break;
        }
        let words: Vec<&str> = line.split_whitespace().collect();

        // Matching the whole list of words at once. `[a, b]` = exactly two words.
        match words[..] {
            ["show"] => {
                for a in &accounts {
                    println!("  {:<8} {:>12}", a.name, rupees(a.balance()));
                }
            }
            [action @ ("deposit" | "withdraw"), name, amount] => {
                let Some(i) = find(&accounts, name) else {
                    println!("❌ No account called {name}.");
                    continue;
                };
                // `.and_then` runs the next step only if the amount was Ok.
                let result = parse_amount(amount).and_then(|paise| match action {
                    "deposit" => accounts[i].deposit(paise),
                    _ => accounts[i].withdraw(paise),
                });
                match result {
                    Ok(()) => println!("✅ {}: {}", accounts[i].name, rupees(accounts[i].balance())),
                    Err(error) => println!("❌ Refused: {error}."),
                }
            }
            ["transfer", from, to, amount] => {
                let (Some(f), Some(t)) = (find(&accounts, from), find(&accounts, to)) else {
                    println!("❌ Unknown account.");
                    continue;
                };
                match parse_amount(amount).and_then(|paise| transfer(&mut accounts, f, t, paise)) {
                    Ok(()) => println!("✅ Moved. {}: {}, {}: {}", accounts[f].name, rupees(accounts[f].balance()), accounts[t].name, rupees(accounts[t].balance())),
                    Err(error) => println!("❌ Refused: {error}."),
                }
            }
            ["history", name] => match find(&accounts, name) {
                Some(i) if accounts[i].history().is_empty() => println!("📭 Nothing yet."),
                Some(i) => {
                    for entry in accounts[i].history() {
                        println!("  {entry}");
                    }
                }
                None => println!("❌ No account called {name}."),
            },
            ["quit"] => break,
            _ => println!("I don't understand that. Try: deposit savings 500"),
        }
    }
    println!("👋 Goodbye!");
}
