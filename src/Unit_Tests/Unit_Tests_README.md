# Part 19: Unit Tests 🧪

A date checker with 9 tests, plus new tests for three earlier programs.

| Command | What it does |
|---|---|
| `cargo run --bin unit_tests` | Shows the date checker |
| `cargo test --bin unit_tests` | Runs its 9 tests |
| `cargo test` | Runs **all** tests of all parts |

**Tests added to earlier programs:** [Temperature Converter](../Temperature_Converter/) (2), [Banking System](../Banking_System/) (4), [Number Stats](../Number_Stats/) (4).

**Learned:** `#[test]`, `assert!`, `assert_eq!`, `#[cfg(test)]`, `#[should_panic]`, what is worth testing.

---

# 📖 The new ideas

## 1. ⭐ A test is a function with a label

```rust
#[test]
fn centuries_are_special() {
    assert!(!is_leap_year(1900));
    assert!(is_leap_year(2000));
}
```

`cargo test` finds every `#[test]`, runs it, and tells you which ones fail. Nothing to install. Python needs `pytest` for this comfort.

| Check | Fails when |
|---|---|
| `assert!(x)` | `x` is false |
| `assert_eq!(a, b)` | they differ (and it prints both) |
| `assert!(x, "message")` | `x` is false, with your own message |

## 2. `#[cfg(test)] mod tests`

```rust
#[cfg(test)]
mod tests {
    use super::*;
```

- `#[cfg(test)]`: only compile this for `cargo test`. The real program stays small.
- `use super::*`: bring in everything from the file around it, private functions too.

## 3. Testing that something fails

```rust
#[test]
#[should_panic(expected = "empty list")]
fn average_of_nothing_panics() {
    average(&[]);
}
```

This test passes only if the code **does** crash with that message.

## 4. Decimals: never `==`

`0.1 + 0.2 == 0.3` is false. So check that they're **very close**:

```rust
assert!((average(&[0.1, 0.2]) - 0.15).abs() < 1e-9);
```

## 5. ⭐ What to test?

Not everything, but the places where bugs hide:

| Kind | Example here |
|---|---|
| Special cases | The years 1900 and 2000 |
| Edges | Month 0 and month 13, an empty list |
| Bad input | `2023-02-29`, `a-b-c` |
| Things that must always hold | The months of a year add up to 365 or 366 |
| There and back | °C → °F → °C gives the same number |
| Nothing changed | A refused withdrawal leaves the balance alone |

---

## 🧯 A failing test, for real

With the simple rule `year % 4 == 0`, the century test catches the bug:

```text
test centuries ... FAILED

assertion `left == right` failed
  left: Some(29)
 right: Some(28)
```

The program compiles and works for almost every year. The compiler can't know that 1900 wasn't a leap year. That's what tests are for.

## 🏋️ Challenge

1. Break `is_leap_year` on purpose. Which tests fail?
2. Add a test for `count_words` in Part 7.
3. Write the test **first** for a new function `days_between`, then the function.

> 🔜 **Part 20:** a real command-line tool.
