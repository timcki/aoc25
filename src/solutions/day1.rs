use std::fs;

pub struct Day1 {
    data: String,
}

struct Result {
    sum: i32,
    times_crossed: i32,
}

impl Day1 {
    pub fn new(path: &str) -> Self {
        Day1 {
            data: fs::read_to_string(path).expect("failed to read input file"),
        }
    }

    pub fn part1(&self) -> i32 {
        self.data
            .lines()
            .fold(
                Result {
                    sum: 50,
                    times_crossed: 0,
                },
                |mut acc, line| {
                    let n: i32 = line[1..].parse().unwrap();
                    acc.sum += if &line[..1] == "L" { -n } else { n };
                    acc.sum = acc.sum.rem_euclid(100);
                    acc.times_crossed += if acc.sum == 0 { 1 } else { 0 };
                    acc
                },
            )
            .times_crossed
    }

    pub fn part2(&self) -> i32 {
        self.data
            .lines()
            .fold(
                Result {
                    sum: 50,
                    times_crossed: 0,
                },
                |mut acc, line| {
                    let n: i32 = line[1..].parse().unwrap();
                    let old = acc.sum;
                    acc.sum += if &line[..1] == "L" { -n } else { n };
                    acc.times_crossed += (old > 0 && acc.sum < 0) as i32;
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
