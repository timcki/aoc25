mod solutions;

use solutions::Day2;

fn main() {
    //let day1 = Day1::new("inputs/1.txt");
    let day = Day2::new("inputs/2.txt");
    println!("Part 1: {}", day.part1());
    println!("Part 2: {}", day.part2());
}
