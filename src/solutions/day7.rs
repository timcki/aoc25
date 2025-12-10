use std::collections::HashMap;

use super::Day;
use crate::day;

day!(Day7, 7, Vec<Vec<char>>);

fn simulate(
    rows_left: &[Vec<char>],
    beam_position: usize,
    cache: &mut HashMap<(usize, usize), i64>,
) -> i64 {
    if rows_left.is_empty() {
        return 1;
    }

    let key = (rows_left.len(), beam_position);
    if let Some(&result) = cache.get(&key) {
        return result;
    }

    let result = if rows_left[0][beam_position] == '^' {
        simulate(&rows_left[1..], beam_position - 1, cache)
            + simulate(&rows_left[1..], beam_position + 1, cache)
    } else {
        simulate(&rows_left[1..], beam_position, cache)
    };

    cache.insert(key, result);
    result
}

impl Day for Day7 {
    type Parsed = Vec<Vec<char>>;

    fn parse(input: &'static str) -> Self::Parsed {
        input.lines().map(|line| line.chars().collect()).collect()
    }

    fn part1(&self) -> i64 {
        let start = self.data[0].len() / 2;
        let mut beams = vec![0; self.data[0].len()];
        beams[start] = 1;
        let mut splits = 0;
        for row in &self.data[1..] {
            for (i, element) in row.iter().enumerate() {
                if *element == '^' && beams[i] == 1 {
                    splits += 1;
                    beams[i] = 0;
                    beams[i - 1] = 1;
                    beams[i + 1] = 1;
                }
            }
        }
        splits
    }

    fn part2(&self) -> i64 {
        let start = self.data[0].len() / 2;
        simulate(&self.data[1..], start, &mut HashMap::new())
    }
}
