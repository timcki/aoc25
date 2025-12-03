// pub trait Day {
//     type Parsed;
//     fn parse(input: &str) -> Self::Parsed;
//     fn part1(data: &Self::Parsed) -> i64;
//     fn part2(data: &Self::Parsed) -> i64;
// }

// #[macro_export]
// macro_rules! day {
//     ($name:ident, $num:literal) => {
//         pub struct $name;

//         impl $name {
//             pub fn run(test: bool) -> (i64, i64) {
//                 let raw = if test {
//                     include_str!(concat!("../../inputs/", $num, ".test"))
//                 } else {
//                     include_str!(concat!("../../inputs/", $num, ".txt"))
//                 };
//                 let parsed = <Self as Day>::parse(raw);
//                 (<Self as Day>::part1(&parsed), <Self as Day>::part2(&parsed))
//             }
//         }
//     };
// }

pub trait Day: Sized {
    type Parsed;
    fn parse(input: &'static str) -> Self::Parsed;
    fn part1(&self) -> i64;
    fn part2(&self) -> i64;
}

#[macro_export]
macro_rules! day {
    ($name:ident, $num:literal, $parsed:ty) => {
        pub struct $name {
            data: $parsed,
        }

        impl $name {
            pub fn new(test: bool) -> Self {
                let raw = if test {
                    include_str!(concat!("../../inputs/", $num, ".test"))
                } else {
                    include_str!(concat!("../../inputs/", $num, ".txt"))
                };
                Self {
                    data: <Self as Day>::parse(raw),
                }
            }
        }
    };
}

// day!(Day2, "2", Vec<(i64, i64)>);

// impl Day for Day2 {
//     type Parsed = Vec<(i64, i64)>;
//     fn parse(input: &str) -> Self::Parsed { /* ... */
//     }
//     fn part1(&self) -> i64 { /* uses self.data */
//     }
//     fn part2(&self) -> i64 { /* uses self.data */
//     }
// }
