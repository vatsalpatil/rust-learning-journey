//! The rules of the game: rooms, items and what happens when you do something.
//! No keyboard and no printing here: every action gives back text. That's what
//! makes it possible to test the whole game automatically.

use std::collections::HashMap;

// `Hash` and `Eq` let a Room be the key of a HashMap.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Room {
    Beach,
    Cave,
    Forest,
    Hut,
    Lighthouse,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Item {
    Lamp,
    Oil,
    Key,
    Shell,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    North,
    South,
    East,
    West,
}

// Everything the player can do. The text is turned into one of these first
// (`parse`), and only then does the game act on it.
#[derive(Debug, PartialEq)]
pub enum Command {
    Go(Direction),
    Take(Item),
    Use(Item),
    Look,
    Inventory,
    Help,
    Quit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Playing,
    Won,
    Lost,
}

impl Item {
    pub fn name(self) -> &'static str {
        match self {
            Item::Lamp => "lamp",
            Item::Oil => "oil",
            Item::Key => "key",
            Item::Shell => "shell",
        }
    }

    fn from_name(text: &str) -> Option<Item> {
        [Item::Lamp, Item::Oil, Item::Key, Item::Shell].into_iter().find(|item| item.name() == text)
    }
}

impl Command {
    // Result: the Err holds a hint for the player.
    pub fn parse(line: &str) -> Result<Command, String> {
        let line = line.to_lowercase();
        // "take the lamp" should work too, so leave out small words.
        let words: Vec<&str> = line.split_whitespace().filter(|w| !["the", "to", "a"].contains(w)).collect();
        let item = |name: &str| Item::from_name(name).ok_or(format!("There is no \"{name}\" in this story."));

        match words[..] {
            ["north" | "n"] | ["go", "north" | "n"] => Ok(Command::Go(Direction::North)),
            ["south" | "s"] | ["go", "south" | "s"] => Ok(Command::Go(Direction::South)),
            ["east" | "e"] | ["go", "east" | "e"] => Ok(Command::Go(Direction::East)),
            ["west" | "w"] | ["go", "west" | "w"] => Ok(Command::Go(Direction::West)),
            ["take" | "get", name] => Ok(Command::Take(item(name)?)),
            ["use", name] => Ok(Command::Use(item(name)?)),
            ["look" | "l"] => Ok(Command::Look),
            ["inventory" | "i"] => Ok(Command::Inventory),
            ["help"] => Ok(Command::Help),
            ["quit"] => Ok(Command::Quit),
            _ => Err("I don't understand that. Type help for the commands.".to_string()),
        }
    }
}

pub struct Game {
    room: Room,
    bag: Vec<Item>,
    items: HashMap<Room, Vec<Item>>, // which items lie in which room
    lamp_lit: bool,
    door_open: bool,
    turns_left: u32,
    state: State,
}

impl Game {
    pub fn new() -> Self {
        Self {
            room: Room::Beach,
            bag: Vec::new(),
            // An array of pairs becomes a HashMap. Python: dict([...])
            items: HashMap::from([
                (Room::Beach, vec![Item::Shell]),
                (Room::Hut, vec![Item::Lamp]),
                (Room::Forest, vec![Item::Oil]),
                (Room::Cave, vec![Item::Key]),
            ]),
            lamp_lit: false,
            door_open: false,
            turns_left: 20,
            state: State::Playing,
        }
    }

    pub fn state(&self) -> State {
        self.state
    }

    pub fn turns_left(&self) -> u32 {
        self.turns_left
    }

    // The map. `None` = you can't go that way.
    fn exit(&self, direction: Direction) -> Option<Room> {
        use Direction::*; // so we can write North instead of Direction::North
        match (self.room, direction) {
            (Room::Beach, North) => Some(Room::Forest),
            (Room::Beach, East) => Some(Room::Cave),
            (Room::Beach, West) => Some(Room::Lighthouse),
            (Room::Forest, South) => Some(Room::Beach),
            (Room::Forest, East) => Some(Room::Hut),
            (Room::Hut, West) => Some(Room::Forest),
            (Room::Cave, West) => Some(Room::Beach),
            (Room::Lighthouse, East) => Some(Room::Beach),
            _ => None,
        }
    }

    fn is_dark(&self) -> bool {
        self.room == Room::Cave && !self.lamp_lit
    }

    pub fn look(&self) -> String {
        if self.is_dark() {
            return "🕳️  Cave. It's pitch dark. You need a light. The exit is west.".to_string();
        }
        let mut text = match self.room {
            Room::Beach => "🏖️  Beach. A storm is coming and a ship is out there! Forest north, cave east, lighthouse west.",
            Room::Forest => "🌲 Forest. Wind shakes the trees. A hut east, the beach south.",
            Room::Hut => "🛖 Hut. Old fishing nets everywhere. The forest is west.",
            Room::Cave => "🕯️  Cave. Your lamp lights up the wet walls. The exit is west.",
            Room::Lighthouse if self.door_open => "🗼 Lighthouse. The door is open, and the big light is OFF. The beach is east.",
            Room::Lighthouse => "🗼 Lighthouse. The door is locked. The beach is east.",
        }
        .to_string();
        for item in self.items.get(&self.room).into_iter().flatten() {
            text.push_str(&format!("\n   You see: {}", item.name()));
        }
        text
    }

    // Does one command and gives back what the player should read.
    pub fn act(&mut self, command: Command) -> String {
        let (text, costs_a_turn) = match command {
            Command::Look => (self.look(), false),
            Command::Inventory => (self.inventory(), false),
            Command::Help => {
                ("go north/south/east/west (or n/s/e/w), take <item>, use <item>, look, inventory, quit".to_string(), false)
            }
            Command::Quit => {
                self.state = State::Lost;
                ("You sit down and give up.".to_string(), false)
            }
            Command::Go(direction) => match self.exit(direction) {
                Some(room) => {
                    self.room = room;
                    (self.look(), true)
                }
                None => ("You can't go that way.".to_string(), false),
            },
            Command::Take(item) => self.take(item),
            Command::Use(item) => self.use_item(item),
        };

        if costs_a_turn && self.state == State::Playing {
            self.turns_left -= 1;
            if self.turns_left == 0 {
                self.state = State::Lost;
                return format!("{text}\n🌊 The storm arrives. The ship never saw the coast.");
            }
        }
        text
    }

    fn inventory(&self) -> String {
        if self.bag.is_empty() {
            return "🎒 Your bag is empty.".to_string();
        }
        let names: Vec<&str> = self.bag.iter().map(|item| item.name()).collect();
        format!("🎒 You carry: {}", names.join(", "))
    }

    // Gives back the text, and whether it cost a turn.
    fn take(&mut self, item: Item) -> (String, bool) {
        if self.is_dark() {
            return ("You feel around in the dark and find nothing.".to_string(), true);
        }
        // `entry` + `or_default`: the list of this room, or a new empty one.
        let here = self.items.entry(self.room).or_default();
        match here.iter().position(|&i| i == item) {
            Some(index) => {
                self.bag.push(here.remove(index)); // moves from the room into the bag
                (format!("You take the {}.", item.name()), true)
            }
            None => (format!("There's no {} here.", item.name()), false),
        }
    }

    fn use_item(&mut self, item: Item) -> (String, bool) {
        if !self.bag.contains(&item) {
            return (format!("You don't have the {}.", item.name()), false);
        }
        match (item, self.room) {
            (Item::Lamp, _) if self.lamp_lit => ("The lamp is already burning.".to_string(), false),
            (Item::Lamp, _) if self.bag.contains(&Item::Oil) => {
                self.bag.retain(|&i| i != Item::Oil); // the oil is used up
                self.lamp_lit = true;
                let mut text = "🔥 You fill the lamp with oil and light it.".to_string();
                // `self.lamp_lit` just changed, so the cave looks different now.
                if self.room == Room::Cave {
                    text.push_str(&format!("\n{}", self.look()));
                }
                (text, true)
            }
            (Item::Lamp, _) => ("The lamp is empty. It needs oil.".to_string(), false),
            (Item::Key, Room::Lighthouse) if !self.door_open => {
                self.door_open = true;
                if self.lamp_lit {
                    self.state = State::Won;
                    return ("🔑 The door opens! You run up the stairs and light the big lamp.\n🚢 The ship sees the light and turns away from the rocks. You saved everyone!".to_string(), true);
                }
                ("🔑 The door opens.".to_string(), true)
            }
            (Item::Shell, _) => ("🐚 You hear the sea. And... \"oil feeds the lamp, the cave hides the key\".".to_string(), true),
            _ => (format!("The {} is no use here.", item.name()), false),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Plays a list of commands, separated by commas, and gives back the game.
    fn play(commands: &str) -> Game {
        let mut game = Game::new();
        for line in commands.split(',') {
            game.act(Command::parse(line).expect("a valid command"));
        }
        game
    }

    const SOLUTION: &str = "n, take oil, e, take lamp, use lamp, w, s, e, take key, w, w, use key";

    #[test]
    fn the_game_can_be_won() {
        assert_eq!(play(SOLUTION).state(), State::Won);
    }

    #[test]
    fn the_key_is_hidden_in_the_dark() {
        let game = play("e, take key");
        assert!(game.bag.is_empty());
    }

    #[test]
    fn the_lamp_needs_oil() {
        assert!(!play("n, e, take lamp, use lamp").lamp_lit);
    }

    #[test]
    fn the_storm_ends_the_game() {
        assert_eq!(play(&["n", "s"].repeat(10).join(",")).state(), State::Lost);
    }

    #[test]
    fn looking_around_is_free() {
        assert_eq!(play("look, i, help, take key").turns_left(), 20);
    }

    #[test]
    fn small_words_are_ignored() {
        assert_eq!(Command::parse("Take THE lamp"), Ok(Command::Take(Item::Lamp)));
        assert_eq!(Command::parse("go to the north"), Ok(Command::Go(Direction::North)));
        assert!(Command::parse("dance").is_err());
    }
}
