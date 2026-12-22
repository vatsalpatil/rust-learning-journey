//! # Text Adventure: The Dark Lighthouse (Part 21, the final project)
//!
//! A storm is coming, a ship is close to the rocks, and the lighthouse is dark.
//! You have 20 turns to find a way to light it.
//!
//! Almost everything from the earlier parts comes together here:
//! - enums for rooms, items and commands (Parts 5 and 13)
//! - a struct with `&mut self` methods for the game (Parts 11 and 12)
//! - `HashMap`, `Vec`, `Option`, `Result`, closures, iterators (Parts 6 to 16)
//! - two files: `world.rs` has the rules, this file talks to the player (Part 14)
//! - tests that play the whole game (Part 19)

mod world;

use std::io::{self, Write};
use world::{Command, Game, State};

fn main() {
    println!("=== 🗼 The Dark Lighthouse ===");
    println!("Type help for the commands.\n");

    let mut game = Game::new();
    println!("{}", game.look());

    while game.state() == State::Playing {
        print!("\n[{} turns left] > ", game.turns_left());
        // `print!` waits for a full line before showing anything. `flush` shows it now.
        io::stdout().flush().expect("Failed to write");

        let mut line = String::new();
        if io::stdin().read_line(&mut line).expect("Failed to read line") == 0 {
            break; // the input has ended
        }
        match Command::parse(&line) {
            Ok(command) => println!("{}", game.act(command)),
            Err(hint) => println!("{hint}"),
        }
    }

    match game.state() {
        State::Won => println!("\n🏆 YOU WIN, with {} turns to spare!", game.turns_left()),
        _ => println!("\n💀 Game over. Try again!"),
    }
}
