use std::borrow::Borrow;
use std::collections::HashMap;
use std::io;
use std::io::Write;
use std::ops::{Range, RangeInclusive};

const ORDER: &str = "roygbv";

const PROGRAM: &str = "ooboyyvrobrvrbyrbovvorvvryyovvvbyroyooorbvrvvvyobbbbvoobyooyoyvovovbovyrbyrbyoyvroooboobooovovyoorooryovbvyorrvyrvyybbbyboyvvooovybrbyobbybovvrvvroyvbyrryvvyboyyyvyobvrooorryroyrbovrorrorvovobvooyvobyoryyrboyvbyrvyvbvrbybvovoyyyvoorroryrrvvoyryvoyyryvbyvrvobyobbvbovrvroyyoovvvboyoyvvorobvyoobyoyovovbovrbrbyyvvvvbovbbvrrbovvyovyoorrobbvvvryrvvoooooobovvrrvyboobyobrbvrrvrbovryrvborybyvyroovvvrovbybyryoyooorroybyooyyvoyoroooovyvvybvrobvobyvbvoybbboyvbbboybrvryrybooyryrvobrryybvobvyobobvovbbvbvoyovryvooybvbooboovyrroovoyybyyvvyrovobyoobovrbvyoorovbooboroybyvrbbyrobyybyrbobvvooobovbooobrbovorvyrbrbbvooovyyooovvrbrovybvoyvroryborovoroovbbvvobrrybvrobvvrrrobvoobvobovvroyrobvbovoovoyrovoboovyoovrybobrrooyovvrboryrooyyvyrobbovvboorvvrrooyyrvryvbbvbrroyryyyoovyoyyvvboyoybobyvrooyvvoyobooybybvbvoovbbrvyyorybobrvvoyvbrrybvbyobroyvrooyybbrvvbrovyybyvbovoovvbrbyvroovryrbbrbybyyorvoyryrbrorvvyyyrvryvboyoyyyoyvvvbvrvorboooyyvrbrbybyvbovoyryyvorrybvvbovobvbrvyrvoryryyvoovbvyoorrrbbryvvvrovobrvbvrorvbbobyryorvvryvvryoovvbrbvrorbrroyorrbvyvoyrrobrbbobyybboobyoovyvoobrbovyyyrroovyoyrvbr";
// const PROGRAM: &str = "roygbvroygbvroygbv";

#[derive(Debug, Clone, Copy, Eq, Hash, PartialEq)]
enum Position {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet
}

struct InstructionSet {
    keys_left: HashMap<Position, usize>,
}

impl InstructionSet {
    fn new() -> Self {
        let mut keys_left = HashMap::new();
        for key in ORDER.chars().map(|character| Position::from_char(character).unwrap() ) {
            keys_left.insert(key, 0);
        }
        Self { keys_left }
    }

    fn count_instruction(program: &str) -> Self {
        program.chars().fold(Self::new(), |mut counter, character| {
            let key = Position::from_char(character).unwrap();
            *counter.keys_left.get_mut(&key).unwrap() += 1;

            counter
        })
    }

    fn longest_setup(&mut self, starting_position: Position) -> usize {
        let mut number_steps = 0;

        

        let mut current_position = starting_position;
        for _pos in RangeInclusive::new(0, 5){
            
            let instructions = self.keys_left.get(&current_position).unwrap();
            number_steps += instructions * 6;
            *self.keys_left.get_mut(&current_position).unwrap() = 0;

            if self.count_left() == 0 {
                break
            }

            let next_position = self.find_next_furhest(current_position);
            
            number_steps += current_position.number_of_steps_to(next_position) as usize;

            current_position = next_position;
            *self.keys_left.get_mut(&next_position).unwrap() -= 1;

            

        };

        number_steps
    }

    fn find_next_furhest(&self, current_position: Position) -> Position {

        let current_index = current_position.as_number();
        let loop_range = std::ops::Range { start: 0, end: 6 };

        let mut new_location = current_position;

        for trial in loop_range {
            let mut new_index = current_index + 5 - trial;
            if new_index > 5 {
                new_index -= 6;
            }
            let new_trail_location = Position::from_number(new_index as usize);
            
            let count_there = *self.keys_left.get(&new_trail_location).unwrap();
            if count_there > 0 {
                new_location = new_trail_location;
                break
            }
        }

        if new_location == current_position {
            panic!("There are no new better locations")
        }

        new_location
    }

    fn count_left(&self) -> usize {
        self.keys_left.iter().fold(0, |mut acc, (position, count)| {
            acc += count;
            acc
        })
    }
}

impl Position {
    fn number_of_steps_to<U: Borrow<Self>>(&self, to: U) -> isize {
        let index_current = self.as_number();
        let index_destination = to.borrow().as_number();

        let mut delta = index_destination - index_current;
        if delta <= 0 {
            delta += 6;
        }

        delta
    }

    fn as_number(&self) -> isize {
        match self {
            Position::Red    => ORDER.find("r").expect("r not in order") as isize,
            Position::Orange => ORDER.find("o").expect("o not in order") as isize,
            Position::Yellow => ORDER.find("y").expect("y not in order") as isize,
            Position::Green  => ORDER.find("g").expect("g not in order") as isize,
            Position::Blue   => ORDER.find("b").expect("b not in order") as isize,
            Position::Violet => ORDER.find("v").expect("v not in order") as isize,
        }
    }

    fn from_number(number: usize) -> Self {
        let character = ORDER.chars().skip(number).next().expect("Number higher then order");
        Self::from_char(character).unwrap()
    }

    fn from_char(character: char) -> Result<Self, String> {
        match character {
            'r' => Ok(Self::Red),
            'o' => Ok(Self::Orange),
            'y' => Ok(Self::Yellow),
            'g' => Ok(Self::Green),
            'b' => Ok(Self::Blue),
            'v' => Ok(Self::Violet),
            _ => Err(format!("Unregocnized key: {character}"))
    }
    }
}

fn main() -> io::Result<()> {

    // print!("Enter the program: ");
    // io::stdout().flush().expect("Oups");

    // let mut program = String::new();
    // io::stdin().read_line(&mut program)?;
    // program = program.trim_end().to_string();
    // let program_valid = program.trim_end().chars().all(|character| {
    //     if ORDER.contains(character) {
    //         true
    //     } else {
    //         println!("Invalid character '{character}' in program!");
    //         false
    //     }
    // });
    // if !program_valid { panic!("Invalid input") }



    let (n_steps, end_position) = PROGRAM
                    .chars()
                    .map(|input_char| Position::from_char(input_char).unwrap())
                    .fold((0, Position::Red), |(mut n_steps, current_position), next_position| {
                        n_steps += current_position.number_of_steps_to(next_position);

                        (n_steps, next_position)
                    });
    
    println!("End position = {:?}, with {n_steps} steps", end_position);

    let mut instruction_set = InstructionSet::count_instruction(PROGRAM);
    let longest_setup = instruction_set.longest_setup(Position::Red);
    

    println!("longest_setup = {:?}", longest_setup);
    Ok(())
}
