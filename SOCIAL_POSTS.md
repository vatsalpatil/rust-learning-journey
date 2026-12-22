# Social Media Posts

A log of everything I've built and learned, as posted on LinkedIn and X. Newest first. Add a section here for every new part, right after it's posted.

- LinkedIn: Vatsal Patil
- X: https://x.com/VatsalPatil1308
- Code: https://github.com/vatsalpatil/rust-learning-journey

---

## Part 21: The Dark Lighthouse 🗼

| | |
|---|---|
| **Posted** | [LinkedIn](https://www.linkedin.com/in/vatsal-patil-799330192/recent-activity/all/) 2026-12-23 ✅ and [X](https://x.com/VatsalPatil1308/status/2135443751883719105) 2026-12-23 ✅ |
| **Built** | A text adventure: a storm is coming, a ship is close to the rocks, and you have 20 turns to light the lighthouse. One of its tests plays the whole game. |
| **Code** | [`src/Text_Adventure/`](src/Text_Adventure/) |
| **Video** | [`assets/text_adventure_demo.mp4`](assets/text_adventure_demo.mp4) |
| **Learned** | everything together: enums, structs, `HashMap`, modules, `Result`, tests that play the game |
| **Angle** | LinkedIn: series format, takeaway = "Every part ended up in here. The bank taught me structs, the shapes taught me enums, the to-do list taught me modules." X: "The final project: a text adventure. Storm coming, ship near the rocks, lighthouse dark, 20 turns." |

### LinkedIn

```text
🦀 Learning Rust | Part 21: The Dark Lighthouse 🗼

Parts 1-17 → the basics, collections, ownership, my own types
Part 18 → Lifetimes ⏳
Part 19 → Unit Tests 🧪
Part 20 → Mini grep 🔎
Part 21 → the final project 🎉

🎮 What I built
A text adventure. A storm is coming, a ship is close to the rocks, and the lighthouse is dark. You have 20 turns to light it (demo video 👇)

🧠 What I learned
✅ Enums for rooms, items and commands
✅ A HashMap that knows what lies where
✅ Text becomes a Command first, and only then does the game act on it
✅ The rules never print anything, so a test can play the game
✅ One of the tests plays it from start to finish and has to win

💡 Biggest takeaway
Every part ended up in here. The bank taught me structs, the shapes taught me enums, the to-do list taught me modules.
The plan started at "Hello, World!" and ends with a game that tests itself. Small programs, one idea at a time: that worked for me.

📈 Progress: 21 of 21 parts ✅ → the plan is complete 🎓

💻 Code + step-by-step explanations: https://github.com/vatsalpatil/rust-learning-journey

The series is done, but I'm not done with Rust. What should I build next? 👇

#Rust #RustLang #LearningInPublic #100DaysOfCode #Programming #GameDev
```

### X

```text
Learning Rust | Part 21 of 21 🗼

The final project: a text adventure. Storm coming, ship near the rocks, lighthouse dark, 20 turns.

Hello World to a game with a test that wins it. Plan complete 🎓

https://github.com/vatsalpatil/rust-learning-journey

#RustLang #LearningInPublic
```

---

## Part 20: Mini grep 🔎

| | |
|---|---|
| **Posted** | [LinkedIn](https://www.linkedin.com/in/vatsal-patil-799330192/recent-activity/all/) 2026-12-23 ✅ and [X](https://x.com/VatsalPatil1308/status/2135443628076232713) 2026-12-23 ✅ |
| **Built** | A command-line tool that finds lines in files, with `-i`, `-n`, `-v` and `-c`. |
| **Code** | [`src/Mini_Grep/`](src/Mini_Grep/) |
| **Video** | [`assets/mini_grep_demo.mp4`](assets/mini_grep_demo.mp4) |
| **Learned** | command-line arguments, `BufReader`, `eprintln!`, exit codes, `Default`, `impl Iterator` parameter |
| **Angle** | LinkedIn: series format, takeaway = "A program has two outputs, and on screen they look the same." X: "mini_grep -in rust notes.txt" |

### LinkedIn

```text
🦀 Learning Rust | Part 20: Mini grep 🔎

Parts 1-16 → the basics, collections, ownership, my own types
Part 17 → The Largest of Anything 🧬
Part 18 → Lifetimes ⏳
Part 19 → Unit Tests 🧪
Part 20 → a real command-line tool

🎮 What I built
My own small grep: it finds lines in files, with options to ignore case, show line numbers, invert the search or just count (demo video 👇)

🧠 What I learned
✅ Reading arguments and options, including combined ones like -in
✅ BufReader reads line by line, so a huge file doesn't fill the memory
✅ println! is for results, eprintln! is for problems
✅ Exit codes: 0 found, 1 nothing found, 2 something went wrong

💡 Biggest takeaway
A program has two outputs, and on screen they look the same.
But save the results to a file, and the error messages still show up on your screen instead of hiding in your data.

📈 Progress: 20 of 21 parts ✅ → Part 21 is next!

💻 Code + step-by-step explanations: https://github.com/vatsalpatil/rust-learning-journey

Which command-line tool could you not live without? 👇

#Rust #RustLang #LearningInPublic #100DaysOfCode #Programming #CommandLine
```

### X

```text
Learning Rust | Part 20 🔎 I wrote a mini grep.

mini_grep -in rust notes.txt

Ignores case, shows line numbers, handles several files, and even returns the same exit codes as the real one.

One part left.

https://github.com/vatsalpatil/rust-learning-journey

#RustLang #LearningInPublic
```

---

## Part 19: Unit Tests 🧪

| | |
|---|---|
| **Posted** | [LinkedIn](https://www.linkedin.com/in/vatsal-patil-799330192/recent-activity/all/) 2026-12-23 ✅ and [X](https://x.com/VatsalPatil1308/status/2135443524179132779) 2026-12-23 ✅ |
| **Built** | A date checker with 9 tests, plus new tests for the Temperature Converter, the Banking System and Number Stats. |
| **Code** | [`src/Unit_Tests/`](src/Unit_Tests/) |
| **Video** | [`assets/unit_tests_demo.mp4`](assets/unit_tests_demo.mp4) |
| **Learned** | `#[test]`, `assert_eq!`, `#[cfg(test)]`, `#[should_panic]`, tests returning `Result` |
| **Angle** | LinkedIn: series format, takeaway = ""Divisible by 4" is a leap year rule that works for almost every year you'll ever type. Then comes 1900, which wasn't one." X: "year % 4 == 0 is a leap year check that works for almost every year." |

### LinkedIn

```text
🦀 Learning Rust | Part 19: Unit Tests 🧪

Parts 1-15 → the basics, collections, ownership, my own types
Part 16 → Student Grades from a CSV 🎓
Part 17 → The Largest of Anything 🧬
Part 18 → Lifetimes ⏳
Part 19 → proof instead of hope

🎮 What I built
A date checker with 9 tests, plus new tests for three of my older programs. One command, cargo test, now checks everything (demo video 👇)

🧠 What I learned
✅ #[test] on a function, and that's it. Nothing to install
✅ assert_eq! shows both values when it fails
✅ #[should_panic]: a test that passes only if the code crashes
✅ Decimals: never ==, always "close enough"

💡 Biggest takeaway
"Divisible by 4" is a leap year rule that works for almost every year you'll ever type. Then comes 1900, which wasn't one.
The compiler can't know that. A test can.
So I test the edges: 1900, 2000, month 13, the empty list.

📈 Progress: 19 of 21 parts ✅ → Part 20 is next!

💻 Code + step-by-step explanations: https://github.com/vatsalpatil/rust-learning-journey

Tests first, tests after, or tests "soon"? 👇

#Rust #RustLang #LearningInPublic #100DaysOfCode #Programming #Testing
```

### X

```text
Learning Rust | Part 19 🧪

year % 4 == 0 is a leap year check that works for almost every year.

Then a test asks about 1900.

34 tests across all my Rust programs now, and one command runs them all.

https://github.com/vatsalpatil/rust-learning-journey

#RustLang #LearningInPublic
```

---

## Part 18: Lifetimes ⏳

| | |
|---|---|
| **Posted** | [LinkedIn](https://www.linkedin.com/in/vatsal-patil-799330192/recent-activity/all/) 2026-12-23 ✅ and [X](https://x.com/VatsalPatil1308/status/2135443422240727521) 2026-12-23 ✅ |
| **Built** | Five small experiments with `'a`, the strangest-looking thing in Rust. |
| **Code** | [`src/Lifetimes_Lab/`](src/Lifetimes_Lab/) |
| **Video** | [`assets/lifetimes_lab_demo.mp4`](assets/lifetimes_lab_demo.mp4) |
| **Learned** | lifetimes `'a`, elision, structs that borrow, `'static` |
| **Angle** | LinkedIn: series format, takeaway = "fn longer(x: &str, y: &str) -> &str" X: "fn longer(x: &str, y: &str) -> &str" |

### LinkedIn

```text
🦀 Learning Rust | Part 18: Lifetimes ⏳

Parts 1-14 → the basics, collections, ownership, my own types
Part 15 → To-Do List, saved to a file 💾
Part 16 → Student Grades from a CSV 🎓
Part 17 → The Largest of Anything 🧬
Part 18 → the famous 'a

🎮 What I built
Five small experiments with lifetimes, the strangest-looking syntax in Rust (demo video 👇)

🧠 What I learned
✅ Every borrow has a lifetime: how long the thing it points to still exists
✅ 'a doesn't keep anything alive. It's only a label that says what belongs together
✅ Most of the time Rust fills it in for you
✅ A struct that borrows text can't outlive that text

💡 Biggest takeaway
fn longer(x: &str, y: &str) -> &str
Looks fine, right? But which one does it give back, x or y? The compiler can't know, so it asks. And its error message contains the complete fix.
'a is my answer to a fair question.

📈 Progress: 18 of 21 parts ✅ → Part 19 is next!

💻 Code + step-by-step explanations: https://github.com/vatsalpatil/rust-learning-journey

Which piece of syntax, in any language, scared you until you understood it? 👇

#Rust #RustLang #LearningInPublic #100DaysOfCode #Programming #Coding
```

### X

```text
Learning Rust | Part 18 ⏳ Lifetimes.

fn longer(x: &str, y: &str) -> &str

Rust: "does it give back x or y?"

That's all 'a is. The answer to a fair question.

https://github.com/vatsalpatil/rust-learning-journey

#RustLang #LearningInPublic
```

---

## Part 17: The Largest of Anything 🧬

| | |
|---|---|
| **Posted** | [LinkedIn](https://www.linkedin.com/in/vatsal-patil-799330192/recent-activity/all/) 2026-12-23 ✅ and [X](https://x.com/VatsalPatil1308/status/2135443316980511079) 2026-12-23 ✅ |
| **Built** | One function that finds the largest item in any list: numbers, letters, words or your own types. |
| **Code** | [`src/Largest_Finder/`](src/Largest_Finder/) |
| **Video** | [`assets/largest_finder_demo.mp4`](assets/largest_finder_demo.mp4) |
| **Learned** | generics `<T>`, trait bounds, `where`, own `trait`, default methods, `&dyn Trait` |
| **Angle** | LinkedIn: series format, takeaway = "In Python, a function takes anything, and you find out at runtime whether that was a good idea." X: "largest(&[3, 42, 7])" |

### LinkedIn

```text
🦀 Learning Rust | Part 17: The Largest of Anything 🧬

Parts 1-13 → the basics, collections, ownership
Part 14 → To-Do List ✅
Part 15 → To-Do List, saved to a file 💾
Part 16 → Student Grades from a CSV 🎓
Part 17 → generics and traits

🎮 What I built
One function that finds the largest item in any list: numbers, decimals, letters, words, even cities by population (demo video 👇)

🧠 What I learned
✅ <T> is a placeholder: write the code once, use it for many types
✅ T: PartialOrd means "any type, as long as it can be compared"
✅ A trait is a promise: this type has these methods
✅ &dyn Trait puts a city and a planet in the same list

💡 Biggest takeaway
In Python, a function takes anything, and you find out at runtime whether that was a good idea.
In Rust, I have to write down what I need from a type. Forget it, and the error message shows the exact words to add.

📈 Progress: 17 of 21 parts ✅ → Part 18 is next!

💻 Code + step-by-step explanations: https://github.com/vatsalpatil/rust-learning-journey

Do you prefer Python's "just try it" or Rust's "prove it first"? 👇

#Rust #RustLang #LearningInPublic #100DaysOfCode #Programming #Python
```

### X

```text
Learning Rust | Part 17 🧬

largest(&[3, 42, 7])
largest(&['r', 'u', 's', 't'])
largest(&["apple", "pear", "fig"])

One function. The only rule: T has to be comparable.

https://github.com/vatsalpatil/rust-learning-journey

#RustLang #LearningInPublic
```

---

## Part 16: Student Grades from a CSV 🎓

| | |
|---|---|
| **Posted** | [LinkedIn](https://www.linkedin.com/in/vatsal-patil-799330192/recent-activity/all/) 2026-12-23 ✅ and [X](https://x.com/VatsalPatil1308/status/2135443211275665902) 2026-12-23 ✅ |
| **Built** | Reads a CSV file, reports broken rows, and prints a ranking and statistics per subject. |
| **Code** | [`src/Student_Grades/`](src/Student_Grades/) |
| **Video** | [`assets/student_grades_demo.mp4`](assets/student_grades_demo.mp4) |
| **Learned** | iterator chains, closures, laziness, collecting into `Result`, `.all()`, `.max_by()` |
| **Angle** | LinkedIn: series format, takeaway = "pandas turns an empty cell into NaN and quietly leaves it out of the average." X: "students → filter (average 85+) → map (just the name) → collect" |

### LinkedIn

```text
🦀 Learning Rust | Part 16: Student Grades from a CSV 🎓

Parts 1-12 → the basics, collections, ownership
Part 13 → Traffic Light & Shapes 🚦
Part 14 → To-Do List ✅
Part 15 → To-Do List, saved to a file 💾
Part 16 → the closest I've come to pandas

🎮 What I built
Reads a CSV with grades, reports the broken rows, and prints a ranking plus the average and best student for each subject (demo video 👇)

🧠 What I learned
✅ Iterator chains: .iter().filter().map().collect() reads like a recipe
✅ They're lazy: nothing happens until you ask for the result
✅ Collecting into a Result: one bad cell and you get the error instead of half a row
✅ .all(), .count() and .max_by() instead of hand-written loops

💡 Biggest takeaway
pandas turns an empty cell into NaN and quietly leaves it out of the average.
Here I had to decide what happens. So the program says: "Skipped Elif: "" is not a grade from 0 to 100".
More work, but I know exactly what my numbers are based on.

📈 Progress: 16 of 21 parts ✅ → Part 17 is next!

💻 Code + step-by-step explanations: https://github.com/vatsalpatil/rust-learning-journey

Missing values: drop the row, fill it in, or stop everything? 👇

#Rust #RustLang #LearningInPublic #100DaysOfCode #Programming #DataAnalysis
```

### X

```text
Learning Rust | Part 16 🎓 CSV grades without pandas.

students → filter (average 85+) → map (just the name) → collect

Pretty close to Python, and nothing runs until collect().

https://github.com/vatsalpatil/rust-learning-journey

#RustLang #LearningInPublic
```

---

## Part 15: To-Do List, saved to a file 💾

| | |
|---|---|
| **Posted** | [LinkedIn](https://www.linkedin.com/in/vatsal-patil-799330192/recent-activity/all/) 2026-12-23 ✅ and [X](https://x.com/VatsalPatil1308/status/2135443106522955831) 2026-12-23 ✅ |
| **Built** | The same list, but it's still there after you quit. |
| **Code** | [`src/Todo_File/`](src/Todo_File/) |
| **Video** | [`assets/todo_file_demo.mp4`](assets/todo_file_demo.mp4) |
| **Learned** | `std::fs`, `?` on `Result`, own error type, `impl From`, `ExitCode`, `env::args` |
| **Angle** | LinkedIn: series format, takeaway = "What should happen if the file has a line my program doesn't understand?" X: "The hard question wasn't how to save. It was: what if a line in the file makes no sense?" |

### LinkedIn

```text
🦀 Learning Rust | Part 15: To-Do List, saved to a file 💾

Parts 1-11 → the basics, collections, ownership
Part 12 → Rusty Bank 2.0 🏦
Part 13 → Traffic Light & Shapes 🚦
Part 14 → To-Do List ✅
Part 15 → now it remembers

🎮 What I built
The same to-do list, but it's saved in a plain text file. Quit, start it again, and everything is still there (demo video 👇)

🧠 What I learned
✅ Reading and writing files with std::fs
✅ ?: if this failed, stop here and tell whoever called me
✅ My own error type for two kinds of trouble: the file, or a line I can't read
✅ From: how ? turns one kind of error into another

💡 Biggest takeaway
What should happen if the file has a line my program doesn't understand?
Skipping it sounds friendly. But the next save would erase that line forever. So it stops and tells you the line number instead.
When in doubt, don't destroy someone's data.

📈 Progress: 15 of 21 parts ✅ → Part 16 is next!

💻 Code + step-by-step explanations: https://github.com/vatsalpatil/rust-learning-journey

What's the worst way a program ever lost your work? 👇

#Rust #RustLang #LearningInPublic #100DaysOfCode #Programming #Coding
```

### X

```text
Learning Rust | Part 15 💾 My to-do list survives a restart now.

The hard question wasn't how to save. It was: what if a line in the file makes no sense?

Skip it, and the next save deletes it forever. So: stop and say so.

https://github.com/vatsalpatil/rust-learning-journey

#RustLang #LearningInPublic
```

---

## Part 14: To-Do List ✅

| | |
|---|---|
| **Posted** | [LinkedIn](https://www.linkedin.com/in/vatsal-patil-799330192/recent-activity/all/) 2026-12-23 ✅ and [X](https://x.com/VatsalPatil1308/status/2135442999412973797) 2026-12-23 ✅ |
| **Built** | A to-do list split over three files that each have one job. |
| **Code** | [`src/Todo_List/`](src/Todo_List/) |
| **Video** | [`assets/todo_list_demo.mp4`](assets/todo_list_demo.mp4) |
| **Learned** | modules in separate files, `pub` vs private, `.retain()`, `.get_mut()`, `.checked_sub()` |
| **Angle** | LinkedIn: series format, takeaway = "The file with the list never prints anything." X: "1. what one task is" |

### LinkedIn

```text
🦀 Learning Rust | Part 14: To-Do List ✅

Parts 1-10 → the basics, collections
Part 11 → Rectangle Calculator 📐
Part 12 → Rusty Bank 2.0 🏦
Part 13 → Traffic Light & Shapes 🚦
Part 14 → one program, three files

🎮 What I built
A to-do list, split up so that every file has one job: what a task is, what you can do with a list, and what the user sees (demo video 👇)

🧠 What I learned
✅ "mod task;" means: there's a file called task, and it's part of this program
✅ Everything is private until you write pub
✅ checked_sub and get_mut: "done 0" gives a message instead of a crash
✅ .retain() keeps only what passes a test

💡 Biggest takeaway
The file with the list never prints anything.
It gives text back, and another file decides how to show it. So I could put a website in front of it without touching a single line.

📈 Progress: 14 of 21 parts ✅ → Part 15 is next!

💻 Code + step-by-step explanations: https://github.com/vatsalpatil/rust-learning-journey

One big file or many small ones: where's your limit? 👇

#Rust #RustLang #LearningInPublic #100DaysOfCode #Programming #CleanCode
```

### X

```text
Learning Rust | Part 14 ✅ A to-do list in three files:

1. what one task is
2. what you can do with many
3. what you see on screen

Python's _private is a polite request. Rust's is a locked door.

https://github.com/vatsalpatil/rust-learning-journey

#RustLang #LearningInPublic
```

---

## Part 13: Traffic Light & Shapes 🚦

| | |
|---|---|
| **Posted** | [LinkedIn](https://www.linkedin.com/in/vatsal-patil-799330192/recent-activity/all/) 2026-12-23 ✅ and [X](https://x.com/VatsalPatil1308/status/2135442899932492069) 2026-12-23 ✅ |
| **Built** | A traffic light that knows what comes next, and shapes that each carry their own measurements. |
| **Code** | [`src/Shapes/`](src/Shapes/) |
| **Video** | [`assets/shapes_demo.mp4`](assets/shapes_demo.mp4) |
| **Learned** | `enum` with data, exhaustive `match`, `..` in patterns, `Option` as an enum |
| **Angle** | LinkedIn: series format, takeaway = "I deleted the yellow light from one match, on purpose." X: "I removed yellow from my traffic light code to see what happens." |

### LinkedIn

```text
🦀 Learning Rust | Part 13: Traffic Light & Shapes 🚦

Parts 1-9 → the basics, collections
Part 10 → Text Tools ✂️
Part 11 → Rectangle Calculator 📐
Part 12 → Rusty Bank 2.0 🏦
Part 13 → enums

🎮 What I built
A traffic light that knows what comes next, and shapes that each carry their own measurements (demo video 👇)

🧠 What I learned
✅ enum: a value that is exactly one of a fixed list
✅ Each option can carry its own data: a circle has a radius, a triangle has three sides
✅ match has to cover every option
✅ Option was a normal enum all along: Some or None. No magic

💡 Biggest takeaway
I deleted the yellow light from one match, on purpose.
Rust: "pattern Light::Yellow not covered".
It knew every option, and exactly which one was missing. If I add a new light one day, it'll show me every place that needs an update.

📈 Progress: 13 of 21 parts ✅ → Part 14 is next!

💻 Code + step-by-step explanations: https://github.com/vatsalpatil/rust-learning-journey

What would you model as an enum in your own work? Order status? Payment type? 👇

#Rust #RustLang #LearningInPublic #100DaysOfCode #Programming #CleanCode
```

### X

```text
Learning Rust | Part 13 🚦

I removed yellow from my traffic light code to see what happens.

"pattern `Light::Yellow` not covered"

The compiler refuses to ship a broken traffic light. Good.

https://github.com/vatsalpatil/rust-learning-journey

#RustLang #LearningInPublic
```

---

## Part 12: Rusty Bank 2.0 🏦

| | |
|---|---|
| **Posted** | [LinkedIn](https://www.linkedin.com/in/vatsal-patil-799330192/recent-activity/all/) 2026-12-23 ✅ and [X](https://x.com/VatsalPatil1308/status/2135442798916862365) 2026-12-23 ✅ |
| **Built** | The bank from Part 4, rebuilt: each account protects its own money, every refusal says why, and money is stored in whole paise. |
| **Code** | [`src/Bank_Account/`](src/Bank_Account/) |
| **Video** | [`assets/bank_account_demo.mp4`](assets/bank_account_demo.mp4) |
| **Learned** | private fields, `Result` + own error `enum`, `impl Display`, `?`, `map_err`, `checked_add`, money as `u64` paise |
| **Angle** | LinkedIn: series format, takeaway = "Never store money as a decimal number." X: "Old: 0.1 + 0.2 = 0.30000000000000004" |

### LinkedIn

```text
🦀 Learning Rust | Part 12: Rusty Bank 2.0 🏦

Parts 1-8 → the basics, collections
Part 9 → Ownership Playground 🔑
Part 10 → Text Tools ✂️
Part 11 → Rectangle Calculator 📐
Part 12 → the bank from Part 4, rebuilt

🎮 What I built
Rusty Bank 2.0. In Part 4, names, balances and history were separate lists that had to line up. Now every account is one thing that guards its own money (demo video 👇)

🧠 What I learned
✅ Private fields: nobody can write account.balance = 1000000
✅ Result instead of true/false: it doesn't just refuse, it says why
✅ My own error enum, with a readable message for each case
✅ ? passes a problem on, so a failed withdrawal never reaches the deposit

💡 Biggest takeaway
Never store money as a decimal number.
0.1 + 0.2 is 0.30000000000000004. So the new bank counts whole paise, and ₹0.10 + ₹0.20 is exactly ₹0.30.

📈 Progress: 12 of 21 parts ✅ → Part 13 is next!

💻 Code + step-by-step explanations: https://github.com/vatsalpatil/rust-learning-journey

Have you ever reopened your own old code and wanted to rewrite all of it? 👇

#Rust #RustLang #LearningInPublic #100DaysOfCode #Programming #SoftwareEngineering
```

### X

```text
Learning Rust | Part 12 🏦 I rebuilt my bank from Part 4.

Old: 0.1 + 0.2 = 0.30000000000000004
New: counts whole paise, so it's exactly 0.30

And when it says no, it now tells you why.

https://github.com/vatsalpatil/rust-learning-journey

#RustLang #LearningInPublic
```

---

## Part 11: Rectangle Calculator 📐

| | |
|---|---|
| **Posted** | [LinkedIn](https://www.linkedin.com/in/vatsal-patil-799330192/recent-activity/all/) 2026-12-23 ✅ and [X](https://x.com/VatsalPatil1308/status/2135442696944927172) 2026-12-22 ✅ |
| **Built** | Type two rectangles: area, perimeter, and whether one fits inside the other. |
| **Code** | [`src/Rectangle_Calculator/`](src/Rectangle_Calculator/) |
| **Video** | [`assets/rectangle_calculator_demo.mp4`](assets/rectangle_calculator_demo.mp4) |
| **Learned** | `struct`, `impl`, `&self`/`&mut self`, `Self`, constructor returning `Option`, `#[derive]`, slice patterns |
| **Angle** | LinkedIn: series format, takeaway = "My constructor can say no." X: "My favourite idea so far: a constructor that can say no." |

### LinkedIn

```text
🦀 Learning Rust | Part 11: Rectangle Calculator 📐

Parts 1-7 → the basics
Part 8 → Shopping List 🛒
Part 9 → Ownership Playground 🔑
Part 10 → Text Tools ✂️
Part 11 → my own types, step by step

🎮 What I built
Type in two rectangles and see their area, their perimeter, and whether one fits inside the other (turning is allowed) (demo video 👇)

🧠 What I learned
✅ struct: values that belong together get one name
✅ impl: the methods live right next to the data
✅ &self only looks, &mut self changes. You can see it in the first line of every method
✅ #[derive(...)]: printing, copying and comparing for free

💡 Biggest takeaway
My constructor can say no.
Rectangle::new(-3, 4) returns None. So a rectangle with a negative side can't exist anywhere in the program, and no other function has to check for it again.

📈 Progress: 11 of 21 parts ✅ → Part 12 is next!

💻 Code + step-by-step explanations: https://github.com/vatsalpatil/rust-learning-journey

Do you validate data once at the door, or everywhere, just to be safe? 👇

#Rust #RustLang #LearningInPublic #100DaysOfCode #Programming #CleanCode
```

### X

```text
Learning Rust | Part 11 📐

My favourite idea so far: a constructor that can say no.

Rectangle::new(-3.0, 4.0) gives None. A broken rectangle can't exist, so nothing else has to check for one.

https://github.com/vatsalpatil/rust-learning-journey

#RustLang #LearningInPublic
```

---

## Part 10: Text Tools ✂️

| | |
|---|---|
| **Posted** | [LinkedIn](https://www.linkedin.com/in/vatsal-patil-799330192/recent-activity/all/) 2026-12-23 ✅ and [X](https://x.com/VatsalPatil1308/status/2135442592984859062) 2026-12-22 ✅ |
| **Built** | Type a sentence and get its first and longest word, both kinds of reversal, a palindrome check and more. Works with accents and emoji. |
| **Code** | [`src/Text_Tools/`](src/Text_Tools/) |
| **Video** | [`assets/text_tools_demo.mp4`](assets/text_tools_demo.mp4) |
| **Learned** | string slices, returning `&str`, bytes vs `.chars()`, `.collect()`, `&mut String` |
| **Angle** | LinkedIn: series format, takeaway = "Why no text[0]? Because é takes 2 bytes and 🦀 takes 4. So "the first one" is a real question: the first byte or the first character?" X: ""cafe" is 4 bytes" |

### LinkedIn

```text
🦀 Learning Rust | Part 10: Text Tools ✂️

Parts 1-6 → the basics
Part 7 → Word Counter 🔤
Part 8 → Shopping List 🛒
Part 9 → Ownership Playground 🔑
Part 10 → borrowing pieces of text

🎮 What I built
Type a sentence and get its first word, longest word, two kinds of reversal and a palindrome check. "never odd or even" passes 😉 (demo video 👇)

🧠 What I learned
✅ A function can return &str: a window into the text you gave it. Nothing is copied
✅ If the answer is new text (like a reversed sentence), return a String
✅ &mut String lets a function change your text directly
✅ text[0] doesn't exist in Rust

💡 Biggest takeaway
Why no text[0]? Because é takes 2 bytes and 🦀 takes 4. So "the first one" is a real question: the first byte or the first character?
And ß in capitals is SS. One letter becomes two!

📈 Progress: 10 of 21 parts ✅ → Part 11 is next!

💻 Code + step-by-step explanations: https://github.com/vatsalpatil/rust-learning-journey

What's your favourite palindrome? 👇

#Rust #RustLang #LearningInPublic #100DaysOfCode #Programming #Unicode
```

### X

```text
Learning Rust | Part 10 ✂️ Text is weirder than I thought.

"cafe" is 4 bytes
"café" is 5
🦀 alone is 4
and ß in capitals is SS

No wonder Rust won't let me write text[0].

https://github.com/vatsalpatil/rust-learning-journey

#RustLang #LearningInPublic
```

---

## Part 9: Ownership Playground 🔑

| | |
|---|---|
| **Posted** | [LinkedIn](https://www.linkedin.com/in/vatsal-patil-799330192/recent-activity/all/) 2026-12-23 ✅ and [X](https://x.com/VatsalPatil1308/status/2135442481210880154) 2026-12-22 ✅ |
| **Built** | Seven small experiments with ownership, the idea that makes Rust different. The code has lines marked `ERROR:` that you can switch on to meet the compiler. |
| **Code** | [`src/Ownership_Playground/`](src/Ownership_Playground/) |
| **Video** | [`assets/ownership_playground_demo.mp4`](assets/ownership_playground_demo.mp4) |
| **Learned** | ownership, move, `Copy` vs `.clone()`, `&` vs `&mut` rules, scope, `Drop` |
| **Angle** | LinkedIn: series format, takeaway = "In Python, two names can point at the same thing and nobody minds." X: "let a = String::from("pizza");" |

### LinkedIn

```text
🦀 Learning Rust | Part 9: Ownership Playground 🔑

Parts 1-5 → the basics
Part 6 → Number Stats 📊
Part 7 → Word Counter 🔤
Part 8 → Shopping List 🛒
Part 9 → the big one: ownership

🎮 What I built
Seven small experiments about who owns a value. One of them prints a message at the exact moment a value is freed, so you can watch it happen (demo video 👇)

🧠 What I learned
✅ Every value has exactly one owner
✅ let b = a moves a String. After that, a is gone
✅ Numbers are simply copied, a String needs an explicit .clone()
✅ & lends a value, so you keep it
✅ Many readers OR one writer, never both at once

💡 Biggest takeaway
In Python, two names can point at the same thing and nobody minds.
In Rust, I gave my pizza to b, and a has nothing left to eat 🍕
That's how Rust cleans up memory without a garbage collector: it always knows who's responsible.

📈 Progress: 9 of 21 parts ✅ → Part 10 is next!

💻 Code + step-by-step explanations: https://github.com/vatsalpatil/rust-learning-journey

Rust people: how did you explain ownership to yourself the first time? 👇

#Rust #RustLang #LearningInPublic #100DaysOfCode #Programming #Python
```

### X

```text
Learning Rust | Part 9 🔑 Ownership.

let a = String::from("pizza");
let b = a;
println!("{a}");

Python: pizza 🍕
Rust: that's b's pizza now.

It won't even compile.

https://github.com/vatsalpatil/rust-learning-journey

#RustLang #LearningInPublic
```

---

## Part 8: Shopping List 🛒

| | |
|---|---|
| **Posted** | [LinkedIn](https://www.linkedin.com/in/vatsal-patil-799330192/recent-activity/all/) 2026-12-23 ✅ and [X](https://x.com/VatsalPatil1308/status/2135442376290398373) 2026-12-22 ✅ |
| **Built** | A shopping list you control with typed commands: `add milk`, `remove 2`, `remove milk`, `sort`, `show`. |
| **Code** | [`src/Shopping_List/`](src/Shopping_List/) |
| **Video** | [`assets/shopping_list_demo.mp4`](assets/shopping_list_demo.mp4) |
| **Learned** | `.split_once()`, `.position()`, `if let`, `while let`, matching a tuple, `.remove()`, end of input |
| **Angle** | LinkedIn: series format, takeaway = "items.push(rest) doesn't compile. The list wants to own its text, and "rest" is only a view of the line I typed. Without that error, the list would point at text that's already gone." X: "Nice trick: match on two things at once. "add milk" adds milk. Just "add" gets a polite "add what?"" |

### LinkedIn

```text
🦀 Learning Rust | Part 8: Shopping List 🛒

Parts 1-4 → guessing game to bank
Part 5 → Terminal Chess ♜
Part 6 → Number Stats 📊
Part 7 → Word Counter 🔤
Part 8 → no more numbered menus, now I type commands

🎮 What I built
A shopping list with real commands: "add brown bread", "remove 2", "remove milk", "sort". It also notices that Milk and milk are the same thing (demo video 👇)

🧠 What I learned
✅ split_once(' ') cuts "add brown bread" into a command and the rest
✅ if let: when you only care about the case where there IS a value
✅ while let: keep looping as long as there's something to read
✅ match on two values at once, so "add" with nothing behind it gets its own answer

💡 Biggest takeaway
items.push(rest) doesn't compile. The list wants to own its text, and "rest" is only a view of the line I typed. Without that error, the list would point at text that's already gone.
.to_string() makes a copy it can keep.

📈 Progress: 8 of 21 parts ✅ → Part 9 is next!

💻 Code + step-by-step explanations: https://github.com/vatsalpatil/rust-learning-journey

What do you type into a program first: "help", or random things until it breaks? 👇

#Rust #RustLang #LearningInPublic #100DaysOfCode #Programming #Coding
```

### X

```text
Learning Rust | Part 8 🛒 A shopping list with typed commands.

Nice trick: match on two things at once. "add milk" adds milk. Just "add" gets a polite "add what?"

https://github.com/vatsalpatil/rust-learning-journey

#RustLang #LearningInPublic
```

---

## Part 7: Word Counter 🔤

| | |
|---|---|
| **Posted** | [LinkedIn](https://www.linkedin.com/in/vatsal-patil-799330192/recent-activity/all/) 2026-12-23 ✅ and [X](https://x.com/VatsalPatil1308/status/2135442265892061504) 2026-12-22 ✅ |
| **Built** | Paste some text and see how often each word appears, most used first. Then look up any word. |
| **Code** | [`src/Word_Counter/`](src/Word_Counter/) |
| **Video** | [`assets/word_counter_demo.mp4`](assets/word_counter_demo.mp4) |
| **Learned** | `HashMap`, `.entry().or_insert()`, `String` vs `&str`, `.trim_matches()`, `.sort_by().then()` |
| **Angle** | LinkedIn: series format, takeaway = "That one counting line looks scary, but it reads like a sentence:" X: "The line that finally made HashMap click:" |

### LinkedIn

```text
🦀 Learning Rust | Part 7: Word Counter 🔤

Parts 1-3 → guessing game to loops
Part 4 → Rusty Bank 🏦
Part 5 → Terminal Chess ♜
Part 6 → Number Stats 📊
Part 7 → my first HashMap

🎮 What I built
Paste any text and see which words you use most, with little bars. Then look up any word (demo video 👇)

🧠 What I learned
✅ HashMap is Rust's dict: a key, a value, no order
✅ The counting line: *counts.entry(word).or_insert(0) += 1
✅ String owns its text, &str only looks at it
✅ Sorting by two rules: most frequent first, then A to Z

💡 Biggest takeaway
That one counting line looks scary, but it reads like a sentence:
"Go to this word's spot. Empty? Put a 0 there. Now add 1."
Python's version looks the word up twice. This one does it once.

📈 Progress: 7 of 21 parts ✅ → Part 8 is next!

💻 Code + step-by-step explanations: https://github.com/vatsalpatil/rust-learning-journey

Which word do you think you overuse the most in messages? 👇

#Rust #RustLang #LearningInPublic #100DaysOfCode #Programming #Python
```

### X

```text
Learning Rust | Part 7 🔤

The line that finally made HashMap click:

*counts.entry(word).or_insert(0) += 1;

"Go to this word's spot. Empty? Put a 0. Add 1."

https://github.com/vatsalpatil/rust-learning-journey

#RustLang #LearningInPublic
```

---

## Part 6: Number Stats 📊

| | |
|---|---|
| **Posted** | [LinkedIn](https://www.linkedin.com/in/vatsal-patil-799330192/recent-activity/all/) 2026-12-23 ✅ and [X](https://x.com/VatsalPatil1308/status/2135442146492838334) 2026-12-22 ✅ |
| **Built** | Type numbers one at a time and get their statistics. |
| **Code** | [`src/Number_Stats/`](src/Number_Stats/) |
| **Video** | [`assets/number_stats_demo.mp4`](assets/number_stats_demo.mp4) |
| **Learned** | `Vec` methods, slices `&[f64]` vs `&mut Vec`, `for &n in`, `Option` + `?` + `let else`, `.to_vec()`, `.sort_by` + `total_cmp`, `as`, `.is_finite()` |
| **Angle** | LinkedIn: series format, takeaway = ""inf" and "NaN" are valid numbers when you parse text in Rust." X: "Along the way I found out that my Rust bank from Part 4 accepted a deposit of ₹inf. Infinite money glitch, now patched 😅" |

### LinkedIn

```text
🦀 Learning Rust | Part 6: Number Stats 📊

Parts 1-2 → guessing game, converter
Part 3 → Loops & FizzBuzz 🔁
Part 4 → Rusty Bank 🏦
Part 5 → Terminal Chess ♜
Part 6 → back to basics after chess, with my home turf: numbers

🎮 What I built
A tiny version of pandas' describe() in the terminal. Type in numbers and get the count, mean, standard deviation, quartiles and a text histogram (demo video 👇)

🧠 What I learned
✅ Slices (&[f64]): a function can look at my list without taking it
✅ Option: the average of an empty list is None, not a crash and not a silent wrong number
✅ Sorting decimals: .sort() refuses, because NaN has no place in an order. total_cmp fixes it
✅ "as": Rust never mixes number types by itself, not even usize and f64

💡 Biggest takeaway
"inf" and "NaN" are valid numbers when you parse text in Rust.
While building this I realised my bank from Part 4 would happily accept a deposit of ₹inf 😅 One .is_finite() check later, it doesn't.

📈 Progress: 6 of 21 parts ✅ → Part 7 is next!

💻 Code + step-by-step explanations: https://github.com/vatsalpatil/rust-learning-journey

Data people: what's the first thing you check when a new dataset lands on your desk? 👇

#Rust #RustLang #LearningInPublic #100DaysOfCode #Programming #DataAnalysis
```

### X

```text
Learning Rust | Part 6 📊 I rebuilt a tiny pandas describe().

Along the way I found out that my Rust bank from Part 4 accepted a deposit of ₹inf. Infinite money glitch, now patched 😅

https://github.com/vatsalpatil/rust-learning-journey

#RustLang #LearningInPublic
```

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
