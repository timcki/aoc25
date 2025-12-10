use super::Day;
use crate::day;

day!(Day6, 6, Vec<(Vec<u64>, &'static str)>);

impl Day for Day6 {
    type Parsed = Vec<(Vec<u64>, &'static str)>;

    fn parse(input: &'static str) -> Self::Parsed {
        let input = input.trim_end();
        let (num_section, symbol_line) = input.rsplit_once('\n').unwrap();

        let num_cols = symbol_line.split_ascii_whitespace().count();
        let num_rows = num_section.lines().count();

        let mut result: Vec<(Vec<u64>, &'static str)> = Vec::with_capacity(num_cols);
        for _ in 0..num_cols {
            result.push((Vec::with_capacity(num_rows), ""));
        }

        // fill symbols
        for (col, symbol) in symbol_line.split_ascii_whitespace().enumerate() {
            result[col].1 = symbol;
        }

        // fill numbers
        for line in num_section.lines() {
            for (col, num_str) in line.split_ascii_whitespace().enumerate() {
                result[col].0.push(num_str.parse::<u64>().unwrap());
            }
        }

        result
    }

    fn part1(&self) -> i64 {
        self.data.iter().fold(0, |acc, (nums, op)| {
            println!("nums: {:?}, op: {}", nums, op);
            acc + {
                if *op == "+" {
                    nums.iter().sum::<u64>() as i64
                } else {
                    nums.iter().product::<u64>() as i64
                }
            }
        })
    }

    fn part2(&self) -> i64 {
        0
    }
}
