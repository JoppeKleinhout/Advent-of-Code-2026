use std::{
    collections::{HashMap}, fs::File, io::{BufRead, BufReader}
};

const INPUT: &str = "src/input.txt";
const ACTUAL_INPUT: &str = "src/instruction_input.txt";


#[derive(Clone, Copy, Debug)]
enum Operation {
    Append(isize),
    Multiply(isize),
    Division(isize),
    Replace(isize, isize),
    Octal,
    Backspace
}

impl Operation {
    fn valid_values() -> impl Iterator<Item = Self> {
        (0isize..=9).map(Self::Append)
            .chain((0isize..=9).map(Self::Multiply))
            .chain((0isize..=2).map(Self::Division))
            .chain(
                (0isize..=9).flat_map(|a| {
                    (0isize..=9).map(move |b| Self::Replace(a, b))
                })
            )
            .chain([Self::Octal, Self::Backspace])
    }
}

impl Operation {
    fn apply_operation(&self, display: isize, digit_limit: Option<u32>) -> isize {

        let mut new_value = match self {
            Operation::Append(append) => {
                display * 10 + append
            },
            Operation::Multiply(factor) => {
                display * factor
            },
            Operation::Division(divisor) => {
                display / divisor
            },
            Operation::Replace(pattern, replacement) => {
                let display_string = display.to_string();
                let pattern_string = pattern.to_string();
                let replacement_string = replacement.to_string();
                let replaced = display_string.replace(&pattern_string, &replacement_string);
                replaced.parse::<isize>().expect("Replace failed to make a number")
            },
            Operation::Octal => {

                let highest_power_of_8 = if display > 7 {
                    let test_range = std::range::RangeInclusive{start: 1, last: isize::MAX};
                    
                    let mut highest_tracked = isize::MAX;
                    for power in test_range {
                        let power_of_eight = 8_isize.pow(power as u32);
                        if power_of_eight > display { 
                            highest_tracked = power - 1;
                            break;
                        } else {
                            highest_tracked = power
                        }
                    }
                    
                    highest_tracked
                } else {
                    0
                };

                let reduction_phase = std::range::RangeInclusive{start: 0, last: highest_power_of_8};
                
                let (remainder, octal_string) = reduction_phase.iter().rev().fold((display, "".to_string()),|(mut remainder, mut string), power| {
                    let power_of_eight = 8_isize.pow(power as u32);
                    let this_power = remainder.div_euclid(power_of_eight);
                    remainder -= power_of_eight * this_power;
                    string += &this_power.to_string();

                    (remainder, string)
                });
                assert_eq!(remainder, 0, "remainder != 0 -> remainder = {remainder}");

                let new_number = octal_string.parse::<isize>().expect("Octal did not give a proper number");

                new_number
                
            },
            Operation::Backspace => {
                display.div_euclid(10)
            },
        };

        if let Some(max_digits) = digit_limit {
            let max_allowed = 10_isize.pow(max_digits) - 1;
            if new_value > max_allowed {
                new_value = display;
            }
        }

        return new_value;
    }

}

fn parse_instruction(input_string: &str) -> Vec<Operation> {
    let instructions_string = input_string;

            
    let individual_instructions = instructions_string.split("[").map(
        |section| section.trim_matches(|c| c == ']' || c == ' ' ).to_string() ).filter(|section|  section.len() > 0).collect::<Vec<String>>();
    

    let instructions_parsed = individual_instructions.iter().map(|instruction| {
        let length_instruction = instruction.chars().count();
        if length_instruction == 1 {
            return Operation::Append(instruction.parse().expect("Append parse -> not a number"))
        } else if length_instruction == 2 {
            let first_char = instruction.chars().into_iter().next().unwrap();
            let value = instruction.chars().into_iter().skip(1).next().unwrap().to_string().parse::<isize>().expect("Mul or div not a digit");
            if first_char == '/' {
                return Operation::Division(value)
            } else if first_char == '*' {
                return Operation::Multiply(value)
            } else {
                panic!("")
            }
        } else if length_instruction == 3  {
            return Operation::Octal;
        } else if length_instruction == 4 {
            let first_char = instruction.chars().into_iter().next().unwrap();
            if first_char == 'b' {
                return Operation::Backspace;
            } else {
                let pattern = first_char.to_string().parse::<isize>().expect("replace not a digit");
                let replacement = instruction.chars().into_iter().skip(3).next().unwrap().to_string().parse::<isize>().expect("replace not a digit");
                return Operation::Replace(pattern, replacement)
            }
        } else {
            panic!("Unrecognized operation {:?}", instruction)
        }
    }).collect::<Vec<Operation>>();

    instructions_parsed
}

fn main() {

    // let options = vec!['a', 'b', 'c'];
    // let mut options_iter: OptionsSweep<3, _> = OptionsSweep::new(options);
    // for (id, option) in options_iter.enumerate() {
    //     println!("[{:0}] - {:?}", id, option)
    // }

    // panic!();

    let (validation_passed, final_tally) = BufReader::new(File::open(&INPUT).expect("File error :("))
        .lines()
        .map(|line_result| line_result.expect("Line read error"))
        .fold((true, 0), |(mut all_succeeded, mut count), line| {
            let mut split = line.split(": ");
            let validation_value = split.next().expect("Did not find result value").parse::<isize>().expect("Validation value not a number");
            let instructions_string = split.next().expect("No isntructions found");

            
            let individual_instructions = instructions_string.split("[").map(
                |section| section.trim_matches(']').to_string() ).filter(|section|  section.len() > 0).collect::<Vec<String>>();
            

            let instructions_parsed = parse_instruction(instructions_string);

            let final_value= instructions_parsed.iter().fold(0, |display, instruction| {
                let new_display = instruction.apply_operation(display, None);
                return new_display
            } );

            count += final_value;
            if all_succeeded {
                if final_value == validation_value {
                    all_succeeded = true;
                } else {
                    all_succeeded = false;
                }
            }
            return (all_succeeded, count);
        });

    assert_eq!(validation_passed, true, "Validation failed");

    println!("Validation succeded. final_tally = {final_tally}");

    let instruction_string_vec = BufReader::new(File::open(ACTUAL_INPUT).expect("Instruction file not found"))
        .lines().map(|raw_line| raw_line.expect("Failed to read line") ).collect::<Vec<String>>();
    
    let instructions = parse_instruction(&instruction_string_vec[0]);

    println!("instructions are: {:?}", instructions);


    let options_sweep_2 = OptionsSweep::<2, _>::new(instructions.clone()).for_each(|arr| println!("Arr = {:?}", arr));

    let mut hashmap: HashMap<isize, bool> = HashMap::new();

    let options_sweep_1 = OptionsSweep::<1, _>::new(instructions.clone());

    let sum_1 = options_sweep_1.into_iter().fold(0, |mut acc, operations| {
        let value  = operations.iter().fold(0, |acc_op, operation| operation.apply_operation(acc_op, Some(4)));
        hashmap.insert(value, true);
        acc += value;
        acc
    });

    let options_sweep_2 = OptionsSweep::<2, _>::new(instructions.clone());

    let sum_2 = options_sweep_2.into_iter().fold(0, |mut acc, operations| {
        let value  = operations.iter().fold(0, |acc_op, operation| operation.apply_operation(acc_op, Some(4)));
        hashmap.insert(value, true);
        acc += value;
        acc
    });


    let options_sweep_3 = OptionsSweep::<3, _>::new(instructions.clone());

    let sum_3 = options_sweep_3.into_iter().fold(0, |mut acc, operations| {
        let value  = operations.iter().fold(0, |acc_op, operation| operation.apply_operation(acc_op, Some(4)));
        hashmap.insert(value, true);
        acc += value;
        acc
    });

    let options_sweep_4 = OptionsSweep::<4, _>::new(instructions.clone());

    let sum_4 = options_sweep_4.into_iter().fold(0, |mut acc, operations| {
        let value  = operations.iter().fold(0, |acc_op, operation| operation.apply_operation(acc_op, Some(4)));
        hashmap.insert(value, true);
        acc += value;
        acc
    });

    let sum = hashmap.keys().into_iter().fold(0, |mut acc, key| {
        acc += key;
        acc
    });
    let other_sum = sum_1 + sum_2 + sum_3 + sum_4;

    println!("All sum {sum}, other_sum = {other_sum}");
}


struct OptionsSweep<const L: usize, T: Clone> {
    options: Vec<T>,
    option_number: [usize; L],
    is_first: bool,
}

impl<const L: usize, T: Clone> OptionsSweep<L, T> {
    fn new<I: IntoIterator<Item = T>>(provider: I) -> Self {
        let options  = provider.into_iter().collect::<Vec<T>>();
        let option_number = [0; L];
        
        Self { options, option_number, is_first: true }

    }
}

impl<const L: usize, T: Clone> Iterator for OptionsSweep<L, T> {
    type Item = [T; L];

    fn next(&mut self) -> Option<Self::Item> {
        // let new_options = [self.options[0]; L];

        let done = self.option_number.iter_mut().rev().fold(true,|mut increment,option_number| {
            if self.is_first {
                increment = false;
                self.is_first = false;
                return increment
            }

            if increment == false {
                return increment
            } 

            let num_options = self.options.len();

            let is_at_last_option = *option_number == num_options - 1;

            if is_at_last_option {
                increment = true;
                *option_number = 0;
            } else {
                increment = false;
                *option_number += 1;
            }

            increment
        });

        if done {
            return None
        } else {
            let next_item = std::array::from_fn(|i| {
                self.options[self.option_number[i]].clone()
            });
            Some(next_item)
        }
    }
}