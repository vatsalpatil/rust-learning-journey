# Social Media Posts

A log of everything I've built and learned, as posted on LinkedIn and X. Newest first. Add a section here for every new part, right after it's posted.

- LinkedIn: Vatsal Patil
- X: https://x.com/VatsalPatil1308
- Code: https://github.com/vatsalpatil/rust-learning-journey

---

## Part 5: Rust Chess ♜

| | |
|---|---|
| **Posted** | 2026-12-17 on [LinkedIn](https://www.linkedin.com/in/vatsal-patil-799330192/recent-activity/all/) ✅ and [X](https://x.com/VatsalPatil1308/status/2133394894983246202) ✅ |
| **Built** | Two-player terminal chess with every rule (check, mate, stalemate, castling, en passant, promotion), coloured board, side panel, `moves e2` hints, undo |
| **Code** | [`src/Chess_Game/`](src/Chess_Game/) |
| **Video** | [`assets/chess_game_demo.mp4`](assets/chess_game_demo.mp4) |
| **Learned** | modules across 5 files, `struct`, `enum` with data, `impl`, `Copy` vs `Clone`, `Option`, closures, legal moves via "try it on a copy", perft tests |
| **Angle** | LinkedIn: series format (Part 1 → 5 recap), takeaway = the terminal's minimum-contrast setting recolouring White's pieces. X: same bug as the hook |

### LinkedIn

```text
🦀 Learning Rust | Part 5: I built chess in the terminal ♜

Part 1 → Guessing Game 🎯
Part 2 → Temperature Converter 🌡️
Part 3 → Loops & FizzBuzz 🔁
Part 4 → Rusty Bank 🏦
Part 5 → I skipped ahead and built something way bigger than I'm "ready" for: a full chess game ♟️

🎮 What I built
Two-player chess with every official rule: check, checkmate, stalemate, castling, en passant and promotion. A coloured board, captured pieces, a move list, undo, and "moves e2" lights up where a piece can go (demo video 👇)

🧠 What I learned
✅ Splitting code into modules: 5 files, each with one job (pieces, board, rules, drawing, game loop)
✅ struct and enum: a Color is White or Black, nothing else. Forget one in a match and it won't compile
✅ Enums can carry data: Command::Move(from, to, promotion)
✅ Option instead of null: an empty square is None, not a crash waiting to happen
✅ Copy vs Clone: a Piece copies for free, a whole Board needs an explicit .clone()
✅ The simplest way to find legal moves: try each move on a copy of the board, and throw away the ones that leave your own king in check
✅ My first tests: 4 "perft" tests count every possible game a few moves deep, and they match the official numbers exactly (197,281 positions after 4 moves)

💡 Biggest takeaway
The hardest bug had nothing to do with Rust.
Half of White's pieces showed up black. The code was right. My terminal has a "minimum contrast" setting that quietly recolours text that's too close in brightness to its background, so it kept "fixing" my white pieces on the light squares 😅
The fix: two shades of blue with the same brightness. Now every piece keeps its colour.

📈 Progress: Part 1 ✅ → 2 ✅ → 3 ✅ → 4 ✅ → 5 ✅ → Part 6 (back to basics: collections) is next!

💻 Code + line-by-line explanations: https://github.com/vatsalpatil/rust-learning-journey

Chess players: should my first computer opponent play random moves, or always grab the biggest piece it can? 👇

#Rust #RustLang #LearningInPublic #100DaysOfCode #Programming #Chess
```

### X

```text
Learning Rust | Part 5 ♜ Terminal chess with every rule: castling, en passant, promotion.

Weirdest bug: half my white pieces showed up black. The code was fine. My terminal was "fixing" low-contrast text 😅

https://github.com/vatsalpatil/rust-learning-journey

#RustLang #LearningInPublic
```

---

## Part 4: Rusty Bank (Simple Banking System) 🏦

| | |
|---|---|
| **Posted** | 2026-12-15 on [LinkedIn](https://www.linkedin.com/in/vatsal-patil-799330192/recent-activity/all/) ✅ and [X](https://x.com/VatsalPatil1308/status/2132550923872526429) ✅ |
| **Built** | Terminal bank: PIN login (3 tries), 3 accounts, deposit, withdraw, transfer, history with balance after each entry, change PIN, ₹2000 daily cash limit, Savings keeps ₹500 |
| **Code** | [`src/Banking_System/`](src/Banking_System/) |
| **Video** | [`assets/banking_system_demo.mp4`](assets/banking_system_demo.mp4) |
| **Learned** | `const` vs `let mut`, arrays vs `Vec`, `usize`, `&mut` + `*`, `bool` returns, match guards, `format!` + `push`, `.iter().enumerate()`, `if`/`else` as a value, first closure |
| **Angle** | LinkedIn: series format (Part 1 → 4 recap, built / learned / takeaway / progress). Takeaway + X hook: "I made the PIN a const, then added Change PIN" |

### LinkedIn

```text
🦀 Learning Rust | Part 4: I built a bank 🏦

Part 1 → Guessing Game 🎯 (input, match)
Part 2 → Temperature Converter 🌡️ (functions)
Part 3 → Loops & FizzBuzz 🔁 (for, while)
Part 4 → my first program that has to protect something: money 💰

🎮 What I built
"Rusty Bank" in the terminal: PIN login (3 tries, then the card is blocked), 3 accounts, deposit, withdraw, transfer, transaction history and Change PIN.
Plus two real bank rules: a ₹2000 daily cash limit, and Savings must always keep ₹500 (demo video 👇)

🧠 What I learned
✅ &mut lets a function change MY data, and it shows right in the function signature. Only 2 of my 9 functions can touch money.
✅ * follows the borrow to the real value. When I left it out, the compiler drew a + exactly where the * should go
✅ Arrays [f64; 3] vs Vec<String>: fixed accounts, growing history
✅ format! + push() to log every transaction with the balance after it
✅ if / else can return a value, so no ternary needed
✅ |c| c.is_ascii_digit(): my first closure, to check a new PIN is 4 digits

💡 Biggest takeaway
I made the PIN a const. Then I added "Change PIN"... and Rust refused. A const can never change, so it had to become let mut pin.
Small thing, but it made me think hard about what in my program is truly fixed and what isn't.

Also: a transfer is just withdraw() + deposit(). Zero new maths.

📈 Progress: Part 1 ✅ → Part 2 ✅ → Part 3 ✅ → Part 4 ✅ → Part 5 (collections) is next!

💻 Code + line-by-line explanations (plus 9 real compiler errors I triggered on purpose): https://github.com/vatsalpatil/rust-learning-journey

What would you add to a terminal bank? I'm saving the best ideas for the Part 11 upgrade with structs 👇

#Rust #RustLang #LearningInPublic #100DaysOfCode #Programming #SoftwareDevelopment
```

### X

```text
Learning Rust | Part 4 🏦 Rusty Bank: 3 accounts, transfers, history, a ₹2000 daily limit.

I made the PIN a const. Then added "Change PIN"... Rust: a const can never change 😅 It became let mut pin.

https://github.com/vatsalpatil/rust-learning-journey

#RustLang #LearningInPublic
```

---

## Part 3: Loops Playground (Multiplication Table & FizzBuzz) 🔁

| | |
|---|---|
| **Posted** | 2026-12-06 on [LinkedIn](https://www.linkedin.com/in/vatsal-patil-799330192/recent-activity/all/) ✅ and [X](https://x.com/VatsalPatil1308/status/2129639016459067844) ✅ |
| **Built** | Terminal menu with 3 mini programs: multiplication table, FizzBuzz, rocket countdown |
| **Code** | [`src/Loops_FizzBuzz/`](src/Loops_FizzBuzz/) |
| **Video** | [`assets/loops_fizzbuzz_demo.mp4`](assets/loops_fizzbuzz_demo.mp4) |
| **Learned** | `for` + ranges (`..=` vs `..`), `while`, `%`, `.rev()`, `print!`, `-=`, `return` in a loop, `{:>4}`, why `read_input()` isn't a one-liner |
| **Angle** | LinkedIn: series format (same sections as edited Part 2, progress line Part 1 → 3). X: the FizzBuzz "check 15 first" trap + no one-line `input()` |

### LinkedIn

```text
🦀 Learning Rust | Part 3: Loops & FizzBuzz 🔁

Part 1 was a Guessing Game 🎯 (variables, input, match).
Part 2 was a Temperature Converter 🌡️ (my own functions).
Now the next stage: making code repeat itself without losing control 🚀

🎮 What I built
A "Loops Playground" in the terminal with 3 mini programs: a times table, FizzBuzz and a rocket countdown (demo video 👇)

🧠 What I learned
✅ Rust has 3 loops: loop (forever until break), while (while something is true) and for (once per value)
✅ 1..=10 includes 10, but 1..10 stops at 9
✅ % answers "is it divisible?", and in FizzBuzz the order matters: check 15 first, or 15 just prints "Fizz"
✅ .rev() counts backwards: for n in (1..=5).rev()
✅ return inside a loop: keep asking until the user types a real number
✅ {:>4} right-aligns numbers so the table lines up

💡 Biggest takeaway
I asked: why doesn't Rust have a one-line input() like Python?
Because reading input can fail, and Rust wants you to see that. So I wrote my own read_input() once, and now that's my one-liner.

📈 Progress: Part 1 ✅ → Part 2 ✅ → Part 3 ✅ → Part 4 (a calculator) is next!

💻 Code + line-by-line explanations: https://github.com/vatsalpatil/rust-learning-journey

Be honest: the first time you wrote FizzBuzz, did you check 15 first? 😄

#Rust #RustLang #LearningInPublic #100DaysOfCode #Programming #SoftwareDevelopment
```

### X

```text
Learning Rust | Part 3 🔁 Loops + FizzBuzz.

The trap: check 15 before 3, or 15 prints "Fizz". if/else if stops at the first match.

Also learned Rust has no one-line input(), so I wrote my own.

https://github.com/vatsalpatil/rust-learning-journey

#RustLang #LearningInPublic
```

---

## Part 2: Temperature Converter 🌡️

| | |
|---|---|
| **Posted** | 2026-12-06 on [LinkedIn](https://www.linkedin.com/feed/update/urn:li:ugcPost:7535356150926610433/) ✅ and [X](https://x.com/VatsalPatil1308/status/2129589980863643983) ✅ |
| **Built** | Terminal menu that converts between °C, °F and K (6 directions), rejects negative Kelvin |
| **Code** | [`src/Temperature_Converter/`](src/Temperature_Converter/) |
| **Video** | [`assets/temperature_converter_demo.mp4`](assets/temperature_converter_demo.mp4) |
| **Learned** | Own functions with parameters and return values, reusing functions, `f64`, `if / else if`, `&&` / `\|\|`, `matches!`, tuples from a `match`, `unreachable!()`, `{:.2}` |
| **Angle** | Series continuation (Part 1 → Part 2 stage), same section layout as Part 1. LinkedIn post edited on 2026-12-06 to this version; X kept the original "mistake story" text |

### LinkedIn

```text
🦀 Learning Rust | Part 2: Temperature Converter 🌡️

Part 1 was a Guessing Game 🎯. It taught me variables, input, and match.
Now I've moved to the next stage of my Rust journey: writing my own functions! 🚀

🎮 What I built
A terminal menu that converts between Celsius, Fahrenheit and Kelvin (6 directions), and it rejects impossible temperatures like -500 K 🥶 (demo video 👇)

🧠 What I learned
✅ Writing my own functions with inputs and a return value
✅ In Rust, the last line without a semicolon is the return value (this one surprised me, coming from Python)
✅ Reusing functions inside functions: F → C → K, so each formula lives in one place
✅ f64 for decimals. Rust won't do celsius * 9; you must write 9.0
✅ if / else if, &&, || and matches! for decisions
✅ A match that returns a tuple (result, "°C", "K"), which turned 6 if-blocks into 1 println!

💡 Biggest takeaway
My first version worked but had a huge line of choice != "1" && choice != "2" && ... 😅
Cleaning it up taught me more Rust than writing it did.

📈 Progress: Part 1 ✅ → Part 2 ✅ → Part 3 (loops & FizzBuzz) is next!

💻 Code + line-by-line explanations: https://github.com/vatsalpatil/rust-learning-journey

What should I build after the basics? Drop your ideas in the comments 👇

#Rust #RustLang #LearningInPublic #100DaysOfCode #Programming #SoftwareDevelopment
```

### X

```text
My first version had this line:

choice != "1" && choice != "2" && ... && choice != "6"

😅 Rust Part 2: a °C/°F/K converter. Refactored it into one match that returns a tuple. 30 lines gone.

https://github.com/vatsalpatil/rust-learning-journey

#RustLang #LearningInPublic
```

---

## Part 1: Guessing Game 🎯

| | |
|---|---|
| **Posted** | 2026-11-29 on LinkedIn ✅ and X ✅ |
| **Built** | Terminal game: guess a secret number from 1 to 100, with "too small / too big" hints |
| **Code** | [`src/Guessing_Game/`](src/Guessing_Game/) |
| **Video** | [`assets/guessing_game_demo.mp4`](assets/guessing_game_demo.mp4) |
| **Learned** | `mut`, stdin with `&mut` references, the `rand` crate, `.trim().parse()` + `match` on `Result`, shadowing, `.cmp()` / `Ordering`, `loop` / `continue` / `break` |

### LinkedIn

```text
🦀 Learning Rust | Part 1: I built a Guessing Game! 🎯

I've started learning Rust, just for fun and out of curiosity. I'll share each step here as I go. 🚀

🎮 What I built
A terminal game: the computer picks a secret number from 1 to 100, and you guess until you get it. After each guess it says "Too small!" or "Too big!" 🎉 (demo video 👇)

🧠 What I learned
✅ Variables are immutable by default. You opt in with mut
✅ Reading user input with io::stdin() and &mut references
✅ Using my first external crate: rand 🎲
✅ .trim().parse() + match on Ok / Err: bad input gets handled instead of crashing the program
✅ Shadowing: reusing guess to go from String to u32
✅ .cmp() and the Ordering enum (Less / Greater / Equal)
✅ loop, continue and break for the game flow

💡 Biggest takeaway
Rust makes you think about errors up front. It felt strict at first, but it made the code more robust than I expected.

💻 Code on GitHub: https://github.com/vatsalpatil/rust-learning-journey

Next up: Part 2. Got suggestions for what I should build next? Drop them in the comments 👇

#Rust #RustLang #LearningInPublic #100DaysOfCode #Programming #SoftwareDevelopment
```

### X

```text
🦀 Learning Rust | Part 1: Guessing Game 🎯

Learning Rust for fun & curiosity. Built a terminal game: guess a number from 1-100.

Learned: mut, Result + match, shadowing, Ordering, loops & my first crate (rand) 🎲

Code: https://github.com/vatsalpatil/rust-learning-journey

#RustLang #LearningInPublic
```
