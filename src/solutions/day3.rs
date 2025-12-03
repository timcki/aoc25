use super::Day;
use crate::day;

day!(Day3, 3, Vec<&'static str>);

fn find_joltage(n: &str) -> i64 {
    let (max1, max2) = n
        .as_bytes()
        .iter()
        .enumerate()
        .fold((0, 0), |acc, (i, &d)| {
            if i < n.len() - 1 && d > acc.0 {
                (d, b'0')
            } else {
                (acc.0, d.max(acc.1))
            }
        });
    ((max1 - b'0') * 10 + (max2 - b'0')) as i64
}

fn find_override_joltage(n: &str) -> i64 {
    let digits = n
        .as_bytes()
        .iter()
        .enumerate()
        .fold([0u8; 12], |mut acc, (i, &d)| {
            for j in 0..12 {
                // if there's enough digits left to construct a full number
                if i < n.len() - (11 - j) && d > acc[j] {
                    acc[j] = d;
                    for k in j + 1..12 {
                        acc[k] = b'0';
                    }
                    break;
                }
            }
            acc
        });
    digits
        .iter()
        .fold(0, |acc, &d| acc * 10 + (d - b'0') as i64)
}

impl Day for Day3 {
    type Parsed = Vec<&'static str>;

    fn parse(input: &'static str) -> Self::Parsed {
        input.lines().collect()
    }

    fn part1(&self) -> i64 {
        self.data.iter().map(|&x| find_joltage(x)).sum()
    }

    fn part2(&self) -> i64 {
        self.data.iter().map(|&x| find_override_joltage(x)).sum()
    }
}
