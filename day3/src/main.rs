use std::fmt::Display;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::ops::{Add, Range, RangeInclusive};
use std::io;
use std::io::Write;

const INPUT: &str = "src/input.txt";


// const INPUTS_1: [&str; 4] = ["src/input_1_1.txt", "src/input_1_2.txt", "src/input_1_3.txt", "src/input_1_4.txt"];
// const INPUTS_2: [&str; 4] = ["src/input_2_1.txt", "src/input_2_2.txt", "src/input_2_3.txt", "src/input_2_4.txt"];
// const INPUTS_5: [&str; 1] = ["src/input_5_1.txt"];
// const INPUTS_30: [&str; 1] = ["src/input_30_1.txt"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Point {
    Grass,
    Tree
}

impl Point {
    fn from_char(character: char) -> Self {
        match character {
            '.' => Self::Grass,
            '#' => Self::Tree,
            _ => panic!("Non regocnized key")
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct Square {
    top_left: [usize; 2],
    size:      usize,
    rotation: Rotation
}
impl Square {
    fn new(row: usize, col: usize, size: usize, rotation: Rotation) -> Self {
        Self { top_left: [row, col], size, rotation }
    }
}

struct RotationSteps {
    top_right   : [isize; 2],
    bottom_left : [isize; 2],
    bottom_right: [isize; 2]
}

enum Corner {
    TopRight,
    BottomLeft,
    BottomRight
}

impl Display for Corner {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Corner::TopRight => write!(f, "top_left"),
            Corner::BottomLeft => write!(f, "bottom_left"),
            Corner::BottomRight => write!(f, "bottom_right"),
        }
    }
}

impl RotationSteps {
    fn get_vectors(rotation: Rotation) -> Self {
        match rotation {
            Rotation::Zero => {
                Self { top_right: [1, 0], bottom_left: [0, 1], bottom_right: [1, 1] }
            },
            Rotation::Thirty => {
                Self { top_right: [3, 1], bottom_left: [-1, 3], bottom_right: [2, 4] }
            },
            Rotation::ThirtySomething => {
                Self { top_right: [1, 3], bottom_left: [-3, 1], bottom_right: [-2, 4] }
            },
            Rotation::FourtyFive => {
                Self { top_right: [1, 1], bottom_left: [-1, 1], bottom_right: [0, 2] }
            },
            Rotation::Fifty => {
                Self { top_right: [2, 1], bottom_left: [-1, 2], bottom_right: [1, 3] }
            },
            Rotation::Sixty => {
                Self { top_right: [1, 2], bottom_left: [-2, 1], bottom_right: [-1, 3] }
            },
        }
    }

    fn find_possible_steps_direction(index: usize, matrix_size: usize, step: isize) -> usize {
            let number_steps = if step > 0 {
                (matrix_size -1 - index) / (step as usize)
            } else if step == 0 {
                usize::MAX
            } else {
                index / ((-1 * step) as usize)
            };

            number_steps
        }

    fn get_possible_steps_corner(&self, corner: &Corner, matrix_size: usize, row: usize, col: usize) -> usize {
        let [step_x, step_y] = match corner {
            Corner::TopRight    => self.top_right,
            Corner::BottomLeft  => self.bottom_left,
            Corner::BottomRight => self.bottom_right,
        };

        let steps_in_x  = Self::find_possible_steps_direction(col, matrix_size, step_x);
        let steps_in_y  = Self::find_possible_steps_direction(row, matrix_size, step_y);
        let steps_possible = *[steps_in_x, steps_in_y].iter().min().unwrap();

        steps_possible
    }

    fn get_possible_steps(&self, matrix_size: usize, row: usize, col: usize) -> usize {
        let corners = [Corner::BottomLeft, Corner::BottomRight, Corner::TopRight];

        let max_steps_possible = corners.iter().map(|corner| {
            let max_steps = self.get_possible_steps_corner(corner, matrix_size, row, col);
            max_steps
        }).min().unwrap();

        max_steps_possible
    }

    fn get_corner_location(&self, corner: &Corner, search_scale: isize, row: usize, col: usize) -> [usize; 2] {
        let [step_x, step_y] = match corner {
            Corner::TopRight    => self.top_right,
            Corner::BottomLeft  => self.bottom_left,
            Corner::BottomRight => self.bottom_right,
        };

        let new_x = (col as isize + step_x * search_scale) as usize;
        let new_y = (row as isize + step_y * search_scale) as usize;

        [new_x, new_y]
    }
}

#[derive(Debug, Clone, Copy)]
pub enum Rotation {
    Zero,
    Thirty,
    ThirtySomething,
    FourtyFive,
    Fifty,
    Sixty,
}

impl Display for Rotation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Rotation::Zero       => write!(f, "0 deg"),
            Rotation::Thirty     => write!(f, "30 deg"),
            Rotation::ThirtySomething     => write!(f, "37 deg"),
            Rotation::FourtyFive => write!(f, "45 deg"),
            Rotation::Fifty      => write!(f, "50 deg"),
            Rotation::Sixty      => write!(f, "60 deg"),
        }
    }
}

impl Rotation {
    // fn vector(&self) -> [isize; 2] {
    //     match self {
    //         Rotation::Zero       => [1 ,  0],
    //         Rotation::Thirty     => [3 ,  1],
    //         Rotation::FourtyFive => [1 ,  1],
    //         Rotation::Sixty      => [-1,  3],
    //     }
    // }
}

#[derive(Debug, Clone)]
struct Matrix {
    data: Vec<Vec<Point>>
}

#[derive(Clone, Copy)]
struct Vec2 {
    x: isize,
    y: isize,
}

impl Vec2 {
    fn rotate_90(&self) -> Self {
        Self { x: -self.y, y: self.x }
    }

    fn x(&self) -> usize {
        self.x as usize
    }
    fn y(&self) -> usize {
        self.y as usize
    }
}

impl Vec2 {
    fn new(x: isize, y: isize) -> Self {
        Self { x, y }
    }
}

impl Add for Vec2 {
    type Output = Vec2;

    fn add(self, rhs: Self) -> Self::Output {
        Self {x: self.x + rhs.x, y: self.y + rhs.y}
    }
}

impl Matrix {

    fn check_if_anchor_is_square(&self, row: usize, col: usize, matrix_size: usize) -> Vec<Square> {
        let search_size = matrix_size - if col > row { col } else { row };
        let search_range = Range{start: 1, end: search_size};

        let mut squares_here = Vec::new();

        for search_delta in search_range {
                
            let bottom_left = self.data[row+search_delta][col];
            let bottom_right = self.data[row+search_delta][col+search_delta];
            let top_right = self.data[row][col+search_delta];

            match (bottom_left, bottom_right, top_right) {
                (Point::Tree, Point::Tree, Point::Tree) => {},
                _ => continue
            }

            squares_here.push(Square::new(row, col, search_delta, Rotation::Zero));
        };

        squares_here
    }

    

    fn check_if_anchor_for_rotated(&self, row: usize, col: usize, matrix_size: usize, rotated: bool) -> Vec<Square> {
        let rotations: Vec<Rotation> = if rotated {
            vec![Rotation::Zero, Rotation::Thirty, Rotation::ThirtySomething ,Rotation::FourtyFive, Rotation::Fifty, Rotation::Sixty]
        } else {
            vec![Rotation::Zero]
        };
        // let rotations = [Rotatirotationson::Thirty, Rotation::FourtyFive, Rotation::Sixty];
        let corners = [Corner::BottomLeft, Corner::BottomRight, Corner::TopRight];

        let mut squares_here = Vec::new();

        for rotation in rotations {
            let rotation_vectors = RotationSteps::get_vectors(rotation);
            let max_search_steps = rotation_vectors.get_possible_steps(matrix_size, row, col);
            
            let step_range = RangeInclusive::new(1, max_search_steps as isize);
            print!("Testing at {col}-{row} under rotation {:}, with steps {max_search_steps}: ", rotation);
            for step in step_range {
                let is_square = corners.iter().map(|corner| {
                    let [corner_x, corner_y] = rotation_vectors.get_corner_location(corner, step, row, col);

                    let corner_is_on_tree = self.data[corner_y][corner_x] == Point::Tree;

                    print!(" {:} ({corner_x},{corner_y})={} ", corner, if corner_is_on_tree {"✅"} else {"❌"});

                    corner_is_on_tree
                }).all(|corner_is_tree| corner_is_tree);

                if is_square {
                    print!(" -> valid corner ✅ \n");
                } else {
                    print!(" -> not a corner ❌ \n");
                }

                if is_square { 
                    squares_here.push(Square { top_left: [col, row], size: step as usize, rotation });
                };
            }
            
        }


        squares_here
    }

    fn check_if_anchor_for_rotated_less_sumb(&self, row: usize, col: usize, matrix_size: usize, rotated: bool) -> Vec<Square> {
        
        // let rem_x = matrix_size - col;
        // let rem_y = matrix_size - row;

        let base_vec = Vec2::new(col as isize, row as isize);


        let search_range_x = Range{start: col+ 1, end: matrix_size};

        let mut squares_here = Vec::new();

        for x_search in search_range_x {
        let search_range_y =  if rotated {
            Range{start: row, end: matrix_size}
        } else {
            Range{start: row, end: row+1}
        };
        
            for y_search in search_range_y {

            
            let search_point = self.data[y_search][x_search];
            if search_point == Point::Tree {
                let a = Vec2::new((x_search-col) as isize, (y_search-row) as isize);
                let b = a.rotate_90();

                let lower_left_trail_point = base_vec+b;

                if lower_left_trail_point.y() >= matrix_size || lower_left_trail_point.x() >= matrix_size {
                    continue;
                }

                let lower_left_trail = self.data[lower_left_trail_point.y()][lower_left_trail_point.x()];

                if lower_left_trail == Point::Tree {
                    let lower_right_trail_point = lower_left_trail_point + a;
                    if lower_right_trail_point.y() >= matrix_size || lower_right_trail_point.x() >= matrix_size {
                    continue;
                }
                    let lower_right_trail = self.data[lower_right_trail_point.y()][lower_right_trail_point.x()];
                    if lower_right_trail == Point::Tree {
                        squares_here.push(Square { top_left: [col, row], size: 1, rotation: Rotation::Zero});
                    };
                };
            };
        };}

        squares_here
    
    }


    fn find_squares(&self, include_rotated: bool) -> Vec<Square> {
        let matrix_size: usize = self.data.len();
        let row_loop_range = Range{start: 0, end: matrix_size-1};
        let mut squares = Vec::new();

        for row_index in row_loop_range {
            
            let col_loop_range = Range{start: 0, end: matrix_size-1};
            for col_index in col_loop_range {
                if self.data[row_index][col_index] != Point::Tree {
                    continue;
                }

                // let mut non_rotated_squares = self.check_if_anchor_is_square(row_index, col_index, matrix_size);
                // squares.append(&mut non_rotated_squares);
                
                // if include_rotated {
                    let mut rotated_squares = self.check_if_anchor_for_rotated_less_sumb(row_index, col_index, matrix_size, include_rotated);
                    squares.append(&mut rotated_squares);
                // }
            }
        }

        squares

    }

    fn read_matrix(path: &impl AsRef<Path>) -> Matrix {
        
        let size = BufReader::new(File::open(path).unwrap())
            .lines().count();
        
        let data = BufReader::new(File::open(path).unwrap())
            .lines()
            .map(|line| line.unwrap() )
            .map(|line| {

                if size != line.len() {
                    panic!("Inconsistent lenght of lines");
                }

                line.chars().map(|character| {
                    Point::from_char(character)
                }).collect()

            }).collect();


        // let number_of_cols = BufReader::new(File::open(&path).unwrap())
        //     .lines().into_iter().map(|line| line.unwrap())
        //     .count();

        // println!("number_of_lines = {number_of_lines}, number_of_cols = {number_of_cols}")

        Matrix { data }

    }
}

fn check_inputs(path: impl AsRef<Path>, outcome: usize, rotated: bool) -> (bool, usize, Vec<Square>) {
    let matrix = Matrix::read_matrix(&path);

    let squares = matrix.find_squares(rotated);
    let number_squares = squares.iter().count();

    (number_squares == outcome, number_squares, squares)
}

fn main() {

    let mut validation: Vec<(String, usize)> = Vec::new();

    for input_check in [1, 2] {
        for i in RangeInclusive::new(1, 4) {
            validation.push((format!("src/input_{input_check}_{i}.txt"), input_check));
        }
    }
    validation.push(("src/input_5_1.txt".to_owned(), 5));
    validation.push(("src/input_30_1.txt".to_owned(), 30));

    for case in validation.iter() {
        let (valid, count, squares) = check_inputs(case.0.clone(), case.1, false);
        if !valid {
            panic!("Failure in case {}, outcome ({count}) does not match {}. Found squares: {:?}", case.0, case.1, squares)
        }
    } 

    let matrix = Matrix::read_matrix(&INPUT);

    let squares = matrix.find_squares(false);
    let number_squares = squares.iter().count();

    println!("Number of squares = {number_squares}");

    let mut validation_rot: Vec<(String, usize)> = Vec::new();

    for input_check in [1] {
        for i in RangeInclusive::new(1, 4) {
            validation_rot.push((format!("src/input_rot_{input_check}_{i}.txt"), input_check));
        }
    }
    validation_rot.push(("src/input_rot_6_1.txt".to_owned(), 6));
    validation_rot.push(("src/input_rot_6_2.txt".to_owned(), 6));
    validation_rot.push(("src/input_rot_5_1.txt".to_owned(), 5));
    validation_rot.push(("src/input_rot_196_1.txt".to_owned(), 196));

    for case in validation_rot.iter() {
        let (valid, count, squares) = check_inputs(case.0.clone(), case.1, true);
        if !valid {
            panic!("Failure in case {}, outcome ({count}) does not match {}. Found squares: {:?}", case.0, case.1, squares)
        }
    } 

    let matrix = Matrix::read_matrix(&INPUT);

    let squares = matrix.find_squares(true);
    let number_squares = squares.iter().count();

    println!("Number of squares = {number_squares}");

}
