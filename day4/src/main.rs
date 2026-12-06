use core::range::RangeInclusive;
use std::collections::{HashMap, hash_map};
use std::fs::File;
use std::io::{BufReader, BufRead};
use std::marker::PhantomData;
use std::ops::Rem;
use std::path::Path;

use crate::Encode::{Orange, Violet};

const INPUT: &str = "src/input.txt";
const INPUT_VALIDATE: &str = "src/input_validate.txt";


#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Encode {
    Wildcard,
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Encode {
    fn to_u8(&self) -> u8 {
        match self {
            Encode::Wildcard => 0,
            Encode::Red      => 1,
            Encode::Orange   => 2,
            Encode::Yellow   => 3,
            Encode::Green    => 4,
            Encode::Blue     => 5,
            Encode::Violet   => 6,
        }
    }

    fn from_u8(number: u8) -> Self {
        match number {
            0 => Encode::Wildcard,
            1 => Encode::Red,
            2 => Encode::Orange,
            3 => Encode::Yellow,
            4 => Encode::Green,
            5 => Encode::Blue,
            6 => Encode::Violet,
            _ => panic!("Wrong input number {number}")

        }
    }

    fn from_char(char: char) -> Self {
        match char {
            '?' => Encode::Wildcard,
            'r' => Encode::Red,
            'o' => Encode::Orange,
            'y' => Encode::Yellow,
            'g' => Encode::Green,
            'b' => Encode::Blue,
            'v' => Encode::Violet,
            _ => panic!("Wrong input char {char}")
        }
    }

    fn increment(&self) -> Self {
        match self {
            Encode::Wildcard => Encode::Red,
            Encode::Red => Encode::Orange,
            Encode::Orange => Encode::Yellow,
            Encode::Yellow => Encode::Green,
            Encode::Green => Encode::Blue,
            Encode::Blue => Encode::Violet,
            Encode::Violet => Encode::Wildcard,
        }
    }
}

#[derive(Clone, Copy)]
struct Counter {
    wildcard: isize,
    red: isize,
    orange: isize,
    yellow: isize,
    green: isize,
    blue: isize,
    violet: isize,
}

impl Counter {
    fn new() -> Self {
        Self { wildcard: 0, red: 0, orange: 0, yellow: 0, green: 0, blue: 0, violet: 0 }
    }

    fn as_slice(&self) -> [isize; 6] {
        [self.red, self.orange, self.yellow, self.green, self.blue, self.violet]
    }

    fn keys(&self) -> [Encode; 6] {
        [Encode::Red, Encode::Orange, Encode::Yellow, Encode::Green, Encode::Blue, Encode::Violet]
    }

    fn count_total(&self) -> isize {
        self.as_slice().iter().sum()
    }

    fn count_unique(&self) -> isize {
        self.as_slice().iter().map(|val| if *val > 0 {1} else {0}).sum::<isize>()
    }

    fn first_unique(&self) -> Encode {

        for (value, key) in std::iter::zip(self.as_slice(), self.keys()) {
            if value > 0 {
                return key
            }
        }

        panic!("No uniques")
    }

    fn increment_count(&mut self, kind: &Encode) -> isize {
        let current_value = self.find_value(kind);
        let new_value = current_value + 1;
        self.write_value(kind, new_value);

        return new_value
    }

    fn decrament_count(&mut self, kind: &Encode) -> isize {
        let current_value = self.find_value(kind);
        let new_value = current_value - 1;
        self.write_value(kind, new_value);

        return new_value
    }

    fn find_value(&self, kind: &Encode) -> isize {
        match kind {
            Encode::Wildcard => self.wildcard,
            Encode::Red => self.red,
            Encode::Orange => self.orange,
            Encode::Yellow =>self.yellow,
            Encode::Green => self.green,
            Encode::Blue => self.blue,
            Encode::Violet => self.violet,
        }
    }

    fn write_value(&mut self, kind: &Encode, value: isize) {
        let self_ref = self.mut_ref(kind);
        *self_ref = value;
    }

    fn mut_ref<'a>(&'a mut self, kind: &Encode) -> &'a mut isize {
        match kind {
            Encode::Wildcard => &mut self.wildcard,
            Encode::Red => &mut self.red,
            Encode::Orange => &mut self.orange,
            Encode::Yellow =>&mut self.yellow,
            Encode::Green => &mut self.green,
            Encode::Blue => &mut self.blue,
            Encode::Violet => &mut self.violet,
        }
    }

    fn new_from_vec(encoded_barcode: &Vec<Encode>) -> Self {
        let mut new = Self::new();

        for value in encoded_barcode {
            new.increment_count(&value);
        }

        new
    }

    fn try_solutions(&self, window: &Vec<Encode>, input_barcode: &Vec<Encode>, window_counter: Self) -> Option<Pattern> {
        // 1, 1, 1, 1
        // 1, 1, 1, 2
        // 1, 1, 2, 2
        // 1, 2, 2, 2
        // 2, 2, 2, 2

        // let num_options = 6;

        

        let mut keys_to_use = Vec::new();

        for (_, key) in std::iter::zip(self.as_slice(), self.keys())
                                                .filter(|(count, key)| *key != Encode::Wildcard && *count > 0) {
            keys_to_use.push(key);
        }
        let n_unique_keys = keys_to_use.len();
        let num_wildcards = window_counter.find_value(&Encode::Wildcard);

        let mut options = vec![0; num_wildcards as usize];

        // println!("Finding solution for {:?}, using view: {:?}", input_barcode, window);

        let mut working = true;

        while working {

            let mut options_iterator = options.iter();

            let new_trial: Vec<Encode> = window.iter()
                .map(|value| {
                    if *value != Encode::Wildcard {
                        value.clone()
                    } else {
                        keys_to_use[*options_iterator.next().unwrap()]
                    }
                }).collect();

            let all_keys_present = keys_to_use.iter().all(|key| new_trial.contains(key));
                
                
            // println!("new_trial = {:?}, keys_to_use = {:?}, all_keys_present = {all_keys_present}", new_trial, keys_to_use);

            if all_keys_present {
                let mut pattern = Pattern::new(&new_trial, input_barcode);
                let (long_enough, valid_pattern) = pattern.validate_barcode();
                if long_enough && valid_pattern {
                    // println!("valid pattern = {:?}", new_trial);
                    // working = false;
                    return Some(pattern)
                }
            }

            let overflow = options.iter_mut().rev().fold(1, |mut acc, value| {
                let overflow = *value + acc >= n_unique_keys;
                if overflow {
                    *value = 0;
                    acc = 1;
                } else {
                    *value += acc;
                    acc = 0;
                };
                acc
            });
            if overflow == 1 {
                working = false;
            }

        }

        return None
    }

    fn create_all_random(&self, window: &Vec<Encode>) -> Vec<Encode> {
        // 1, 2, 3
        // 1, 1, 3
        // 2, 2, 3
        // 2, 1, 3
        // let options = Vec::new();
        // for index = 1:3 {
        //   for option1  = 1:3 { for option1  = 1:3 { for option1  = 1:3 {
        //      lsit[index] = vec![option1, option2, option3] -> [1, 1], [1, 2], [2,1] [2,2]
        //  }
        // }
        //
        //

        // 1, 2, 3, 4, 5
        // 1, 2, 3, 5, 4
        // 1, 2, 4, 3, 5
        // 1, 2, 4, 5, 3
        // 1, 2, 5, 4, 3

        let num_wildcards = self.find_value(&Encode::Wildcard);

        let mut window_copy = self.clone();

        let mut keys_to_use = Vec::new();

        for (value, key) in std::iter::zip(self.as_slice(), self.keys()) {
            keys_to_use.push(key);
        }

        let mut keys_already_in_use = Vec::new();

        for key in window.iter().filter(|key| **key != Encode::Wildcard) {
            if !keys_already_in_use.contains(key) {
                keys_already_in_use.push(*key);
            }
        }

        let there_are_no_options = keys_to_use.len() as isize - keys_already_in_use.len() as isize == num_wildcards;
        if there_are_no_options {
            
        }

        todo!()
    }
}

#[derive(Debug, Clone)]
struct Pattern {
    instruction: Vec<Encode>,
    input_barcode: Vec<Encode>,
    recreated_barcode: Vec<Encode>,
    cost: usize,
}

impl Pattern {
    fn new(instruction: &Vec<Encode>, input_barcode: &Vec<Encode>) -> Self {
        let recreated_barcode = Self::recreate_barcode(instruction, input_barcode);
        Self { instruction: instruction.clone(), input_barcode: input_barcode.clone(), recreated_barcode, cost: 0 }
    }

    fn recreate_barcode(instruction: &Vec<Encode>, input_barcode: &Vec<Encode>) -> Vec<Encode> {
        let barcode_target_lenght = input_barcode.len();
        let instruction_length = instruction.len();
        let instruction_repeats = barcode_target_lenght.div_ceil(instruction_length);

        let mut recreated_barcode = instruction.clone(); 
        recreated_barcode = recreated_barcode.repeat(instruction_repeats);
        recreated_barcode.truncate(barcode_target_lenght);

        // println!("instruction = {:?}, input_barcode = {:?}, instruction_repeats = {instruction_repeats}, recreated_barcode = {:?}", instruction, input_barcode, recreated_barcode);
        recreated_barcode

    }

    fn validate_barcode(&mut self) -> (bool, bool) {
        let equal_lenght = self.recreated_barcode.len() == self.input_barcode.len();

        let valid = std::iter::zip(&self.recreated_barcode, &self.input_barcode).all(
            |(recreated, input)| {
                let valid_point = recreated == input || *input == Encode::Wildcard;
                // println!("valid_point = recreated == input -> {:?} == {:?}", recreated, input);
                valid_point
            }
        );



        self.cost = self.instruction.len();

        // println!("Valiation: recreated_barcode = {:?}, input_barcode = {:?}, equal_lenght = {equal_lenght}, valid = {valid}", self.recreated_barcode, self.input_barcode);

        return (equal_lenght, valid)
    }
}

fn find_pattern(barcode: String) -> Option<Pattern> {
        let barcode = barcode.split(',').next().unwrap();

        let intial_length = barcode.len();

        let encoded_barcode: Vec<Encode> = barcode.chars().map(|char| {
            Encode::from_char(char)
        }).collect();

        let counter = Counter::new_from_vec(&encoded_barcode);
        let unique_values = counter.count_unique();
        let n_wildcards = counter.find_value(&Encode::Wildcard);
        
        if unique_values == 0 {
            let unique = Encode::Red;
            let pattern = Pattern::new(&vec![unique], &encoded_barcode);
            println!("[UNIQUE VALUES 1] pattern = {:?}", pattern);
            return Some(pattern)
        }

        // if unique_values == 1 { // Not needed long term
        //     let unique = counter.first_unique();
        //     let pattern = Pattern::new(&vec![unique], &encoded_barcode);
        //     println!("[UNIQUE VALUES 1] pattern = {:?}", pattern);
        //     return Some(pattern)
        // }
        
        // if n_wildcards == 0 {
        //     let pattern = Pattern::new(&vec![Encode::Red], &encoded_barcode);
        //     println!("[NO WILDCARDS] pattern = {:?}", pattern);
        //     return Some(pattern)
        // }
        
        // let double_barcode = encoded_barcode.repeat(2);

        let min_window_size = counter.count_unique();
        let max_window_size = intial_length;
        let window_range = std::ops::RangeInclusive::new(min_window_size as usize, max_window_size);

        // let solution: Pattern;

        for window_size in window_range {
            // let (index_window, max_in_view) = encoded_barcode.windows(window_size).enumerate().fold( (0_usize, 0),|(mut index_max, mut max_unique_view), (idx, window)| {
            //     let window_counter = Counter::new_from_vec(&window.to_vec());

            //     let uniques_in_window = window_counter.count_unique();
            //     if uniques_in_window > max_unique_view {
            //         max_unique_view = uniques_in_window;
            //         index_max = idx;
            //     }

            //     (index_max, max_unique_view)
            // });

            println!("Attempting window size {:?} of {:?}", window_size, max_window_size);

            let first_window = encoded_barcode.windows(window_size).next().unwrap().to_vec();

            let window_counter = Counter::new_from_vec(&first_window);

            // assert_eq!(window_counter.count_unique(), max_in_view, "Counts do no match, {} vs {}", window_counter.count_unique(), max_in_view);

            let unique_options_count = window_size as isize - window_counter.count_unique();
            let unique_options = RangeInclusive{start: 1, last: unique_options_count};
            let unique_options_sum = unique_options.iter().fold(1, |acc, value| acc * value);

            // println!("Barcode: {:?}, Best window: {:?}, unique_options_sum = {unique_options_sum}, maybe better {}", barcode, first_window, 2_u32.pow(unique_options_count as u32));
            
            let attempted_solution = counter.try_solutions(&first_window, &encoded_barcode, window_counter);

            if let Some(succesful_solution) = attempted_solution {
                return Some(succesful_solution)
            } 
        }

        return None
        
    }

fn easier(barcode: String) -> usize {

    let stride_range = RangeInclusive{start: 1, last: barcode.chars().count()};
    
    for stride in stride_range {
        let mut valid_stride = false;
        let offset_range = RangeInclusive{start: 0, last: barcode.chars().count()-1};
        for offset in offset_range {
        // let offset = 1;
        let mut index = offset;
        let mut last_key = ' ';

        let first_char = barcode.chars().skip(offset).next().unwrap();

        valid_stride = barcode.chars().skip(offset).step_by(stride).all(|key| {
            index += 1 * stride;
            last_key = key;
            key == first_char || key == '?' || first_char == '?'
        });
        if !valid_stride {
            println!("Gave up on stride+offset {stride}+{offset}, first_char = {first_char}, found at index ({index}) = {:?}", last_key);
            break;
        }
        }
        if valid_stride {

            println!("Juiste stride is {stride}");
            return stride
        } else {
            
        }

    }

    return 0

    // todo!()
}

fn main() {

    let string = BufReader::new(File::open(&INPUT).unwrap())
        .lines()
        .map(|line_res| line_res.unwrap())
        .collect::<String>();

    // let patterns: Vec<Option<Pattern>> = vec![find_pattern(string)];
    let pattern = easier(string);

    println!("returned: {pattern}");

    // let mut success = 0;
    // let mut fail = 0;
    // let mut cost = 0;
    // for pattern_opt in patterns {
        
    //     if let Some(pattern) = pattern_opt {
    //         let mut pattern_cloned = pattern.clone();
    //         pattern_cloned.validate_barcode();
    //         success += 1;
    //         cost += pattern_cloned.cost;
    //         println!("[{success} - {fail}, cost = {}] ✅ for {:?}, with solution: {:?}, instruction = {:?}", pattern_cloned.cost, pattern_cloned.input_barcode, pattern_cloned.instruction, pattern_cloned.instruction)
    //     } else {
    //         fail += 1;
    //         println!("[{success} - {fail}] ❌")
    //     }
    // }

    // println!("Cost = {:?}", cost)
    // let print_valid = false;

    // println!("   [❓ ❌  ✅]");
    // let (unregocnized, invalid, correct) = BufReader::new(File::open(&INPUT).unwrap())
    //     .lines()
    //     .map(|line_res| line_res.unwrap())
    //     .fold((0, 0, 0), |(mut unrec, mut invalid, mut correct ), raw_barcode| {
            
    //         let mut pattern_match = PatternMatch::load_barcode(&raw_barcode);

    //         let (pattern_found, parsed_barcode) = pattern_match.find_pattern();

    //         let instruction = pattern_match.instruction.clone();
    //         let number_instructions = pattern_match.number_instructions;
    //         let cut_last = pattern_match.cut_last;
    //         let parsed_barcode_token_count = parsed_barcode.len();


    //         if pattern_found {
    //             pattern_match.write_instruction();
                
    //             // rec += 1;
    //             let barcode = pattern_match.write_recovered_barcode();

    //             match pattern_match.validate() {
    //                 Ok(validated_pattern) => {
    //                     correct += 1;
    //                     if print_valid {
    //                         println!("✅ [{unrec},  {invalid},  {correct}] {raw_barcode} -> {:}", barcode);
    //                         println!("parsed_barcode_token_count = {parsed_barcode_token_count}, parsed_barcode == {:?}", parsed_barcode);
    //                         println!("self.instruction = {:}, self.number_instructions = {:}, self.cut_last= {:}", validated_pattern.instruction, validated_pattern.number_instructions, validated_pattern.cut_last)
    //                     }
    //                 },  
    //                 Err(error) => {
    //                     invalid += 1;
    //                     println!("❌ [{unrec},  {invalid},  {correct}] {raw_barcode} -> {:}, validation failed: {:}", barcode, error);
    //                     println!("parsed_barcode_token_count = {parsed_barcode_token_count}, parsed_barcode == {:?}", parsed_barcode);
    //                     println!("self.instruction = {:}, self.number_instructions = {:}, self.cut_last= {:}", instruction, number_instructions, cut_last);
    //                 },
    //             };
                
                
                
    //         } else {
    //             unrec += 1;
    //             println!("❓ [{unrec},  {invalid},  {correct}] {raw_barcode} -> ");
    //             println!("parsed_barcode_token_count = {parsed_barcode_token_count}, parsed_barcode == {:?}", parsed_barcode);
    //             println!("self.instruction = {:}, self.number_instructions = {:}, self.cut_last= {:}", instruction, number_instructions, cut_last);
    //         }

            


    //         (unrec, invalid, correct)
    //     });

    // println!(""); 
    // println!("Total - ❓ unregocnized : {unregocnized}");
    // println!("      - ❌ invalid      : {invalid}");
    // println!("      - ✅ correct      : {correct}");
    // println!("");

    // println!("   [❓ ❌  ✅]");
    // let (unregocnized, invalid, correct) = BufReader::new(File::open(&INPUT_VALIDATE).unwrap())
    //     .lines()
    //     .map(|line_res| line_res.unwrap())
    //     .fold((0, 0, 0), |(mut unrec, mut invalid, mut correct ), raw_barcode| {
            
    //         let mut pattern_match = PatternMatch::load_barcode_with_validation(&raw_barcode);

    //         let (pattern_found, parsed_barcode) = pattern_match.find_pattern();

    //         if pattern_found {
    //             pattern_match.write_instruction();
                
    //             // rec += 1;
                

    //             match pattern_match.validate() {
    //                 Ok(validated_pattern) => {
    //                     correct += 1;
    //                     println!("✅ [{unrec},  {invalid},  {correct}] {raw_barcode} -> {:?}", validated_pattern.write_recovered_barcode())
    //                 },  
    //                 Err(error) => {
    //                     invalid += 1;
    //                     println!("✅ [{unrec},  {invalid},  {correct}] {raw_barcode} -> Validation failed: {:}", error);
    //                 },
    //             };
                
                
                
    //         } else {
    //             unrec += 1;
    //             println!("❌ [{unrec},  {invalid},  {correct}] {raw_barcode} -> ");
    //         }

            


    //         (unrec, invalid, correct)
    //     });

    // println!("");
    // println!("VALIDATION");   
    // println!("Total - ❓ unregocnized : {unregocnized}");
    // println!("      - ❌ invalid      : {invalid}");
    // println!("      - ✅ correct      : {correct}");
    // println!("");
}


// enum Pattern {
//     Unkown,
//     WildcardsOnly,
//     SingleSection(String),    
//     EasyRepeat(String)
// }

// #[derive(Debug, Clone)]
// enum Token {
//     Wildcards(usize),
//     Sequence(String),
// }

// trait PatternTrait {}

// struct Solved {}
// struct UnSolved{}

// impl PatternTrait for Solved {}
// impl PatternTrait for UnSolved {}

// struct PatternMatch<S: PatternTrait> {
//     input_barcode: String,
//     number_instructions: usize,
//     instruction: String,
//     cut_last: usize,
//     pattern: Pattern,
//     validation: Option<Box<PatternMatch<Solved>>>,
//     solved: PhantomData<S>
// }

// #[derive(Debug, Clone)]
// enum BarcodeError {
//     LengthNotCorrect(usize, usize),
//     IncompatibleBarcode(Vec<bool>, String, String),
//     ValidationFailInstructionCount(usize, usize),
//     ValidationFailInstruction(Vec<bool>, String, String),
// }

// impl std::fmt::Display for BarcodeError {
//     fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
//         match self {
//             BarcodeError::LengthNotCorrect(recoverd_length, input_lenght) => write!(f, "recovered barcode length {recoverd_length}, does not match input length {input_lenght}"),
//             BarcodeError::IncompatibleBarcode(correct_entries, recovered_barcode, input_barcode) => {
//                 write!(f, "The recoverd barcode ({recovered_barcode}) is not compatible with the input_barcode ({input_barcode}). Locations: {:?}", correct_entries.iter().map(|correct| if *correct {"✅"} else {"❌"}).collect::<String>())
//             },
//             BarcodeError::ValidationFailInstructionCount(recoverd_length, validation_lenght) => write!(f, "recovered barcode length {recoverd_length}, does not match validation length {validation_lenght}"),
//             BarcodeError::ValidationFailInstruction(correct_entries, recovered_instruction, validation_instruction) => {
//                 write!(f, "The recoverd instruction ({recovered_instruction}) is not compatible with the validation instruction ({validation_instruction}). Locations: {:?}", correct_entries.iter().map(|correct| if *correct {"✅"} else {"❌"}).collect::<String>())
//             },
//                     }
//     }
// }

// impl PatternMatch<UnSolved> {
//     fn load_barcode(barcode: &str) -> Self {
//         Self { 
//             input_barcode: barcode.to_string(), 
//             number_instructions: 0,
//             instruction: String::new(), 
//             cut_last: 0, 
//             validation: None,
//             pattern: Pattern::Unkown,
//             solved: PhantomData
//         }
//     }

//     fn load_barcode_with_validation(barcode: &str) -> Self {

//         let mut sections= barcode.split(",");
//         let input = sections.next().expect("No barcode given in validation case");
//         let instruction = sections.next().expect("No Pattern given in validation case").to_owned();
//         let number_instructions = sections.next().expect("No instruction count given in validation case").parse::<usize>().expect("Validation instructions not a number");

//         let mut main = Self::load_barcode(input);

//         main.add_validation(PatternMatch::<Solved> { 
//                 input_barcode: input.to_owned(), 
//                 number_instructions,
//                 instruction, 
//                 cut_last: 0, 
//                 pattern: Pattern::Unkown,
//                 validation: None,
//                 solved: PhantomData
//             });

//         main
//         }

//     fn add_validation(&mut self, validation: PatternMatch<Solved>) -> &mut Self {

//         self.validation = Some(Box::new(validation));

//         self
//     }

//     fn parse_token(previous_token_opt: &Option<Token>, current_token_opt: &Option<Token>, parsed_barcode: &mut Vec<Token>) -> Option<Token> {
//         match (previous_token_opt, current_token_opt) {
//             (None, None) => panic!("uncreachable"),
//             (None, Some(_)) => return current_token_opt.clone(),
//             (Some(previous_token), None) => {
//                 parsed_barcode.push(previous_token.clone());
//                 return None
//             },
//             (Some(previous_token), Some(current_token)) => return Some(Self::parse_token_tree(previous_token, current_token, parsed_barcode)),
//         }
//     }

//  fn parse_token_tree(previous_token: &Token, current_token: &Token, parsed_barcode: &mut Vec<Token>) -> Token {
//         match (previous_token.clone(), current_token) {
//             (Token::Wildcards(acc), Token::Wildcards(_)) => {
//                 return Token::Wildcards(acc+1)
//             },
//             (Token::Wildcards(_), Token::Sequence(_)) => {
//                 parsed_barcode.push(previous_token.clone());
//                 return current_token.clone()
//             },
//             (Token::Sequence(_), Token::Wildcards(_)) => {
//                 parsed_barcode.push(previous_token.clone());
//                 return current_token.clone()
//             },
//             (Token::Sequence(old), Token::Sequence(new)) => {
//                 let new_string = old + new;
//                 return Token::Sequence(new_string)
//             },
//         }
//     }

//     fn find_pattern(&mut self) -> (bool, Vec<Token>) {
//         let barcode = self.input_barcode.clone();

//         let mut parsed_barcode = Vec::new();

//         let last: Option<Token> = barcode.chars().fold(None, |mut previous, character| {
//             let current_token = match character {
//                 '?' => Token::Wildcards(1),
//                 _ => Token::Sequence(character.to_string())
//             };

//             return Self::parse_token(&previous, &Some(current_token), &mut parsed_barcode)
//         });

//         Self::parse_token(&last, &None, &mut parsed_barcode);

//         // let mut portions_iterator = barcode.split("?").filter_map(|section| {
//         //     let length = section.len();
//         //     if length > 0 {
//         //         Some(section)
//         //     } else {
//         //         None
//         //     }
//         // });

//         let parsed_barcode_token_count = parsed_barcode.len();
//         // println!("parsed_barcode_token_count = {parsed_barcode_token_count}, parsed_barcode == {:?}", parsed_barcode);

//         if parsed_barcode_token_count == 1 {
//             match &parsed_barcode[0] {
//                 Token::Wildcards(_) => {
//                     self.pattern = Pattern::WildcardsOnly;
//                     return (true, parsed_barcode)
//                 },
//                 Token::Sequence(string) => {
//                     self.pattern = Pattern::SingleSection(string.to_owned());
//                     return (true, parsed_barcode)
//                 },
//             }
//         }

//         let count_wildcards = parsed_barcode.iter().filter(|token| {
//             if let Token::Wildcards(_) = token {
//                 true
//             } else {
//                 false 
//             }
//         } ).count();
//         let count_sequence = parsed_barcode_token_count - count_wildcards;

//         let only_one_sequence = count_sequence == 1;
//         if only_one_sequence {
//             let mut wildcard_lengths = vec![];
//             let mut sequence_text = "".to_owned();
//             let mut sequence_index = usize::MAX;

//             for (index, token) in parsed_barcode.iter().enumerate() {
//                 match token {
//                     Token::Wildcards(length) => wildcard_lengths.push((index, length)),
//                     Token::Sequence(string) => {
//                         sequence_text = string.clone();
//                         sequence_index = index
//                     },
//                 }
//             }
            
//             let sequence_length = sequence_text.len();

//             let fit_pattern = wildcard_lengths[0].1.rem(sequence_length) == 0 && wildcard_lengths[0].0 == 0; 
//             let alternative_pattern = wildcard_lengths[0].0 == 1;

//             if fit_pattern || alternative_pattern {
//                 self.pattern = Pattern::SingleSection(sequence_text.to_owned());
//                 return  (true, parsed_barcode);
//             }

//             let condition_sequence_flip =  wildcard_lengths[0].1.rem(2) == 1 && sequence_length == 2;
//             if condition_sequence_flip {
//                 let mut flipped = sequence_text;
//                 flipped = flipped.chars().into_iter().rev().collect();
//                 self.pattern = Pattern::SingleSection(flipped);
//                 return (true, parsed_barcode)
                
//             }

//             // panic!("Items left with 3 options")
//             // if wildcard_lengths[0].


//         }

//         let only_one_wildcard = count_wildcards == 1;
//         if only_one_wildcard {
//             let mut wildcard_length = 0_usize;
//             let mut sequence_texts = Vec::new();
//             let mut sequence_indices = Vec::new();
//             let mut sequence_lengths = Vec::new();

//             for (index, token) in parsed_barcode.iter().enumerate() {
//                 match token {
//                     Token::Wildcards(length) => wildcard_length = *length,
//                     Token::Sequence(string) => {
//                         sequence_texts.push(string.clone());
//                         sequence_indices.push(index);
//                         sequence_lengths.push(string.len());
//                     },
//                 }
//             }

//             let trivial_placement = sequence_indices[0] == 0 && count_sequence == 1;
//             if trivial_placement {
//                 self.pattern = Pattern::SingleSection(sequence_texts[0].clone());
//                 return (true, parsed_barcode)
//             }

//             let middle_wildcard = sequence_indices[0] == 0 && count_sequence == 2;
//             if middle_wildcard {
//                 let sequences_equal_length = sequence_lengths[0] == sequence_lengths[1];
//                 let sequences_equal = sequence_texts[0] == sequence_texts[1];
//                 if sequences_equal {

//                 }
//             }
//         }
        

//         // let n_sections = portions_iterator.clone().count();
//         // let only_wildcards = n_sections == 0;
//         // let one_section = n_sections == 1;

//         // if only_wildcards {
//         //     self.pattern = Pattern::WildcardsOnly;
//         //     return true
//         // } 

//         // if one_section  {
//         //     let section = portions_iterator.next().unwrap();
//         //     self.pattern = Pattern::SingleSection(section.to_owned());
//         //         return true

//         // }

//         self.pattern = Pattern::Unkown;
//         return (false, parsed_barcode)
//     }

//     fn write_instruction(&mut self)  {
//         match &self.pattern {
//             Pattern::Unkown => return,
//             Pattern::WildcardsOnly => {
//                 self.set_instructions("q");
//             },
//             Pattern::SingleSection(string) => {
//                 self.set_instructions(string.clone());
//             },
//             Pattern::EasyRepeat(string) => {
//                 self.set_instructions(string.clone());
//             }
//         }
//     }

//     fn set_instructions(&mut self, instruction: impl Into<String>) {
        
//         self.instruction = instruction.into();
//         self.number_instructions = self.instruction.chars().count();
//         let repeats = self.input_barcode.chars().count().div_ceil(self.instruction.chars().count());
//         self.cut_last = self.number_instructions * repeats - self.input_barcode.chars().count();
        
//     }

//     fn validate(self) -> Result<PatternMatch<Solved>, BarcodeError> {

//         let recovered_barcode = self.write_recovered_barcode();
        
//         let lengths_differ = recovered_barcode.len() != self.input_barcode.len();

//         if lengths_differ {
//             return Err(BarcodeError::LengthNotCorrect(recovered_barcode.len(), self.input_barcode.len()))
//         }

//         let barcode_validation: Vec<bool> = std::iter::zip(recovered_barcode.chars(), self.input_barcode.chars()).into_iter().map(|(recovered, input)| {
//             match (input == '?', recovered == input) {
//                 (true, _) => true,
//                 (_, true) => true,
//                 _ => false
//             }
//         }).collect();
        
//         let valid_barcode = barcode_validation.iter().all(|correct | *correct);

//         if !valid_barcode {
//             return Err(BarcodeError::IncompatibleBarcode(barcode_validation, recovered_barcode, self.input_barcode))
//         }

//         if let Some(validation) = &self.validation {
//             let right_number_instructions = self.number_instructions == validation.number_instructions;

//             if !right_number_instructions {
//                 return Err(BarcodeError::ValidationFailInstructionCount(self.number_instructions, validation.number_instructions))
//             }

//             let correct_instructions: Vec<bool> = std::iter::zip(self.instruction.chars(), validation.instruction.chars()).into_iter().map(|(recovered, input)| {
//             match (input == '*', recovered == input) {
//                 (true, _) => true,
//                 (_, true) => true,
//                 _ => false
//             }
//             }).collect();

//             let valid_instruction = correct_instructions.iter().all(|correct | *correct);

//             if !valid_instruction {
//                 return Err(BarcodeError::ValidationFailInstruction(correct_instructions, validation.instruction.clone(), validation.instruction.clone()))
//             }
//         }

//         Ok(PatternMatch::<Solved> {
//             input_barcode: self.input_barcode,
//             number_instructions: self.number_instructions,
//             instruction: self.instruction,
//             cut_last: self.cut_last,
//             pattern: self.pattern,
//             validation: self.validation,
//             solved: PhantomData,
//         })
//     }
// }

// impl<S:PatternTrait> PatternMatch<S> {
//     fn write_recovered_barcode(&self) -> String {
//         let number_repeats = self.input_barcode.len().div_ceil(self.number_instructions);

//         let instruction_repeats = std::ops::RangeInclusive::new(1, number_repeats);

//         let mut recovered_barcode = instruction_repeats.into_iter().fold("".to_string(), |mut barcode, i| {
//             barcode += &self.instruction;

//             barcode
//         });

//         recovered_barcode.truncate(self.input_barcode.len());

//         recovered_barcode
//     }
// }