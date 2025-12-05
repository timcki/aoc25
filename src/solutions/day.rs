pub trait Day: Sized {
    type Parsed;
    fn parse(input: &'static str) -> Self::Parsed;
    fn part1(&self) -> i64;
    fn part2(&self) -> i64;
}

// pub type Grid<T> = Vec<Vec<T>>;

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
