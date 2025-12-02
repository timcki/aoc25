mod solutions;

use solutions::Day1;

fn main() {
    let day1 = Day1::new("inputs/1.txt");
    println!("Part 1: {}, Part 2: {}", day1.part1(), day1.part2());
}
