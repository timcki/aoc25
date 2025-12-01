use std::fs;

struct Result {
    sum: i32,
    times_crossed: i32,
}

fn split_line(line: &str) -> (&str, i32) {
    let (dir, num) = line.split_at(1);
    (dir, num.parse::<i32>().unwrap())
}

fn main() {
    let content = fs::read_to_string("inputs/1.txt").expect("failed to read input file");
    let res = content.lines().fold(
        Result {
            sum: 50,
            times_crossed: 0,
        },
        |mut acc, line| {
            let (dir, num) = split_line(line);
            acc.times_crossed += match dir {
                "L" => {
                    let old_sum = acc.sum;
                    acc.sum -= num;
                    if old_sum != 0 && acc.sum < 0 { 1 } else { 0 }
                }
                "R" => {
                    acc.sum += num;
                    0
                }
                _ => unreachable!(),
            };
            if acc.sum == 0 {
                acc.times_crossed += 1;
            } else {
                acc.times_crossed += (acc.sum / 100).abs();
            }
            acc.sum = acc.sum.rem_euclid(100);
            acc
        },
    );
    println!("result: {}", res.times_crossed);
}
