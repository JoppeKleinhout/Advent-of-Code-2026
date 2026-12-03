use std::fs::File;
use std::io::{self,BufRead};
use std::path::Path;
use std::usize;
// use std::fmt::Display;

const INPUT: &str = "src/input.txt";

#[derive(Clone, Copy, Debug)]
struct MaxCount{
    index: usize,
    count: u16,
    set: bool
}

impl Default for MaxCount {
    fn default() -> Self {
        Self { index: 0, count: 0, set: false }
    }
}

enum Criterium {
    Least,
    Max
}

fn main() {

    let (count, top_3)= find_max_occurances::<2048, 3>(INPUT);

    println!("The most occuraning indices are: {:?}", top_3.iter().map(|top_i| top_i.index).collect::<Vec<_>>());
    println!("The number of times: {:?}", top_3.iter().map(|top_i| top_i.count).collect::<Vec<_>>());

    let answer = top_3.iter().fold(1, |acc, top_i| acc * top_i.index);
    println!("Answer = {:?} is correct :)", answer);

    
    let least_occurances: [MaxCount; 3] = find_least_occurances(count);

    println!("The least occuraning indices are: {:?}", least_occurances.iter().map(|top_i| top_i.index).collect::<Vec<_>>());
    println!("The number of times: {:?}", least_occurances.iter().map(|top_i| top_i.count).collect::<Vec<_>>());

    let least_answer = least_occurances.iter().fold(1_usize, |acc, this| acc * this.index);
    println!("The least answer = {least_answer}, which is correct, meaning you are a quite genius 💪🏻🔥🚫🧢")
}

fn find_max_occurances<const V: usize, const C: usize>(path: impl AsRef<Path>) -> ([u16; V], [MaxCount; C]) {
    let mut count: [u16; V] = [0; V];

    let top_occurances = io::BufReader::new(File::open(path).unwrap())
            .lines()
            .into_iter()
            .map(|line| {
                line.expect("Failed to read line")
                    .parse::<usize>().expect("Failed to parse number")
        })
        .fold([MaxCount::default();C], |mut top_occurances,  idx| {

            count[idx] += 1;
            let idx_count = count[idx];

            let mut not_yet_in_list = true;
            for top_i in top_occurances.iter_mut().filter(|top_i| top_i.index == idx ) {
                top_i.count = idx_count;
                not_yet_in_list = false;
            }

            let last_is_lower_count = top_occurances.last().unwrap().count < idx_count;
            if not_yet_in_list && last_is_lower_count {
                *top_occurances.last_mut().unwrap() = MaxCount { index: idx, count: idx_count, set: true };
            };

            top_occurances.sort_by_key(|top_i| -1 * top_i.count as i32);

            top_occurances
        });

    (count, top_occurances)
}

fn find_least_occurances<const V: usize, const C: usize>(count: [u16; V]) -> [MaxCount; C] {

    let least_counts = count.iter()
        //  .filter(|idx_count| **idx_count > 0) 
         .fold([u16::MAX; C], |mut least_x, idx_count| {
            
            for least_i in least_x.iter_mut() {
                if idx_count <= least_i {
                    *least_i = *idx_count;
                    break
                }
            };

            least_x.sort();

            least_x
        });

    let least_occurances = count.iter()
         .enumerate()
         .filter(|(idx, idx_count)| **idx_count > 0)
         .fold([MaxCount::default();C], |mut least_x, (idx, idx_count)| {
            let occurance_found = least_counts.iter().any(|count| count == idx_count);

            if occurance_found {
                for least_i in least_x.iter_mut().filter(|this| this.set == false) {
                    *least_i = MaxCount { index: idx, count: *idx_count, set: true };
                    break
                }
                least_x.sort_by_key(|this| this.index);
            }

            least_x
         });

    least_occurances

}