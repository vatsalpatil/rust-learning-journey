# Social Media Posts

A log of everything I've built and learned, as posted on LinkedIn and X. Newest first. Add a section here for every new part, right after it's posted.

- LinkedIn: Vatsal Patil
- X: https://x.com/VatsalPatil1308
- Code: https://github.com/vatsalpatil/rust-learning-journey

---

## Part 2: Temperature Converter 🌡️

| | |
|---|---|
| **Posted** | 2026-12-06 on [LinkedIn](https://www.linkedin.com/feed/update/urn:li:ugcPost:7535356150926610433/) ✅ and [X](https://x.com/VatsalPatil1308/status/2129589980863643983) ✅ |
| **Built** | Terminal menu that converts between °C, °F and K (6 directions), rejects negative Kelvin |
| **Code** | [`src/Temperature_Converter/`](src/Temperature_Converter/) |
| **Video** | [`assets/temperature_converter_demo.mp4`](assets/temperature_converter_demo.mp4) |
| **Learned** | Own functions with parameters and return values, reusing functions, `f64`, `if / else if`, `&&` / `\|\|`, `matches!`, tuples from a `match`, `unreachable!()`, `{:.2}` |
| **Angle** | Story of a mistake: the ugly `!=` line, then the refactor |

### LinkedIn

```text
My first version of this program had a line I'm a little embarrassed about:

choice != "1" && choice != "2" && choice != "3" && choice != "4" && choice != "5" && choice != "6"

It worked. It was also ugly 😅

Learning Rust | Part 2: a temperature converter 🌡️
°C ↔ °F ↔ K, from a simple terminal menu (demo below).

The fun part wasn't the formulas. It was cleaning up my own code:

→ I wrote my own functions for the first time. In Rust, the last line without a semicolon is the return value. Coming from Python, that one tripped me up.
→ Kelvin conversions reuse the other functions (F → C → K), so each formula lives in one place.
→ That long line became matches!(choice, "1" | "2" | ...).
→ Six separate if-blocks became ONE match that returns a tuple: (result, "°C", "K"). One println! instead of six.
→ And -500 K now gets rejected. Absolute zero is a hard limit 🥶

Also: Rust refuses to do celsius * 9. You have to write 9.0. No silent mixing of decimals and whole numbers. Annoying for 5 minutes, then it makes total sense.

Takeaway: getting it to work is step one. Making it readable is where I actually learned the language.

Code + a line-by-line explanation for beginners: https://github.com/vatsalpatil/rust-learning-journey

Python folks: what was the Rust (or any language) rule that surprised you most?

#Rust #RustLang #LearningInPublic #100DaysOfCode #Programming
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
