use super::Day;
use crate::day;

day!(Day1, 1, Vec<&'static str>);

struct Result {
    sum: i64,
    times_crossed: i64,
}

impl Day for Day1 {
    type Parsed = Vec<&'static str>;

    fn parse(input: &'static str) -> Self::Parsed {
        input.lines().collect()
    }

    fn part1(&self) -> i64 {
        self.data
            .iter()
            .fold(
                Result {
                    sum: 50,
                    times_crossed: 0,
                },
                |mut acc, line| {
                    let n = line[1..].parse::<i64>().unwrap();
                    acc.sum += if &line[..1] == "L" { -n } else { n };
                    acc.sum = acc.sum.rem_euclid(100);
                    acc.times_crossed += if acc.sum == 0 { 1 } else { 0 };
                    acc
                },
            )
            .times_crossed
    }

    fn part2(&self) -> i64 {
        self.data
            .iter()
            .fold(
                Result {
                    sum: 50,
                    times_crossed: 0,
                },
                |mut acc, line| {
                    let n = line[1..].parse::<i64>().unwrap();
                    let old = acc.sum;
                    acc.sum += if &line[..1] == "L" { -n } else { n };
                    acc.times_crossed += (old > 0 && acc.sum < 0) as i64;
                    acc.times_crossed += if acc.sum == 0 {
                        1
                    } else {
                        (acc.sum / 100).abs()
                    };
                    acc.sum = acc.sum.rem_euclid(100);
                    acc
                },
            )
            .times_crossed
    }
}
