use std::fs;

struct Result {
    sum: i32,
    times_crossed: i32,
}

fn main() {
    let content = fs::read_to_string("inputs/1.txt").expect("failed to read input file");
    let res = content.lines().fold(
        Result {
            sum: 50,
            times_crossed: 0,
        },
        |mut acc, line| {
            let n: i32 = line[1..].parse().unwrap();
            let old = acc.sum;
            acc.sum += if &line[..1] == "L" { -n } else { n };
            acc.times_crossed += (old > 0 && acc.sum < 0) as i32
                + if acc.sum == 0 { 1 } else { (acc.sum / 100).abs() };
            acc.sum = acc.sum.rem_euclid(100);
            acc
        },
    );
    println!("result: {}", res.times_crossed);
}
