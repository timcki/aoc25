mod solutions;

use clap::Parser;
use solutions::*;

#[derive(Parser)]
#[command(name = "aoc25")]
#[command(about = "Advent of Code 2025 solutions")]
struct Args {
    /// Day to run (1-25)
    day: Option<u32>,
    /// Run all implemented days
    #[arg(short, long)]
    all: bool,
    /// Run with test input
    #[arg(short, long)]
    test: bool,
    /// Run specific part (1 or 2)
    #[arg(short, long)]
    part: Option<u8>,
}

fn run<D: Day>(d: D, day: u32, args: &Args) {
    let run_part1 = args.part.is_none() || args.part == Some(1);
    let run_part2 = args.part.is_none() || args.part == Some(2);

    let mut results = Vec::new();
    if run_part1 {
        results.push(d.part1().to_string());
    }
    if run_part2 {
        results.push(d.part2().to_string());
    }
    if args.all {
        println!("Day {}: {}", day, results.join(" "));
    } else {
        println!("{}", results.join(" "));
    }
}

fn run_day(day: u32, args: &Args) {
    match day {
        1 => run(Day1::new(args.test), day, args),
        2 => run(Day2::new(args.test), day, args),
        3 => run(Day3::new(args.test), day, args),
        4 => run(Day4::new(args.test), day, args),
        5 => run(Day5::new(args.test), day, args),
        6 => run(Day6::new(args.test), day, args),
        7 => run(Day7::new(args.test), day, args),
        8 => run(Day8::new(args.test), day, args),
        d => eprintln!("Day {} not implemented", d),
    }
}

fn main() {
    let args = Args::parse();

    if args.all {
        for day in 1..=8 {
            run_day(day, &args);
        }
    } else if let Some(day) = args.day {
        run_day(day, &args);
    } else {
        eprintln!("Please specify a day or use --all");
    }
}
