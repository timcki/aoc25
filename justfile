# run a day: just run 3
run day part="":
    cargo run --release -- {{day}} {{if part != "" { "-p " + part } else { "" }}}

# run with test input: just test 3 1
test day part="":
    cargo run --release -- {{day}} -t {{if part != "" { "-p " + part } else { "" }}}

# run all days
all:
    cargo run --release -- --all

# benchmark a day
bench day:
    cargo build --release
    hyperfine './target/release/aoc25 {{day}}'

new day:
    #!/usr/bin/env bash
    set -euo pipefail

    if [[ -f "src/solutions/day{{day}}.rs" ]]; then
        echo "day{{day}}.rs already exists"
        exit 1
    fi

    # create stub file
    cat > src/solutions/day{{day}}.rs << 'RUST'
    use super::Day;
    use crate::day;

    day!(Day{{day}}, {{day}}, Vec<&'static str>);

    impl Day for Day{{day}} {
        type Parsed = Vec<&'static str>;

        fn parse(input: &'static str) -> Self::Parsed {
            input.lines().collect()
        }

        fn part1(&self) -> i64 {
            0
        }

        fn part2(&self) -> i64 {
            0
        }
    }
    RUST

    # patch mod.rs - add module declaration before pub use day::Day
    sed -i '' '/^pub use day::Day;/i\
    pub mod day{{day}};
    ' src/solutions/mod.rs

    # patch mod.rs - add re-export at end
    echo "pub use day{{day}}::Day{{day}};" >> src/solutions/mod.rs

    # patch main.rs - add match arm before fallback
    sed -i '' 's/d => eprintln/{{day}} => run(Day{{day}}::new(args.test), day, args),\
        d => eprintln/' src/main.rs

    # update --all loop range
    sed -i '' 's/for day in 1\.\.=[0-9]*/for day in 1..={{day}}/' src/main.rs

    # create empty input files
    touch inputs/{{day}}.txt inputs/{{day}}.test

    echo "Created day {{day}}"
