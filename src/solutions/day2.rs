use std::fs;

pub struct Day2 {
    data: String,
}

fn divisors_desc(n: usize) -> impl Iterator<Item = usize> {
    (1..n).rev().filter(move |&i| n % i == 0)
}

fn invalid_id(id: &i64) -> bool {
    let str_id = id.to_string();
    if str_id.len() % 2 != 0 {
        return false;
    }
    let (left, right) = str_id.split_at(str_id.len() / 2);
    left == right
}

fn new_invalid_id(id: &i64) -> bool {
    let str_id = id.to_string();
    for div in divisors_desc(str_id.len()) {
        let chars = str_id.chars().collect::<Vec<char>>();
        let seqs = chars.chunks(div).collect::<Vec<_>>();
        if seqs.iter().all(|&seq| seq == seqs[0]) {
            return true;
        }
    }
    false
}

impl Day2 {
    pub fn new(path: &str) -> Self {
        Self {
            data: fs::read_to_string(path).expect("failed to read input file"),
        }
    }

    pub fn part1(&self) -> i64 {
        self.data.split(',').fold(0, |acc, range| {
            let (n1, n2) = range.split_once('-').unwrap();
            println!("Range: {}-{}", n1, n2);
            let (n1, n2) = (n1.parse::<i64>().unwrap(), n2.parse::<i64>().unwrap());
            println!("Range: {}-{}", n1, n2);
            (n1..=n2).filter(|x| invalid_id(x)).sum::<i64>() + acc
        })
    }

    pub fn part2(&self) -> i64 {
        self.data.split(',').fold(0, |acc, range| {
            let (n1, n2) = range.split_once('-').unwrap();
            println!("Range: {}-{}", n1, n2);
            let (n1, n2) = (n1.parse::<i64>().unwrap(), n2.parse::<i64>().unwrap());
            println!("Range: {}-{}", n1, n2);
            (n1..=n2).filter(|x| new_invalid_id(x)).sum::<i64>() + acc
        })
    }
}
