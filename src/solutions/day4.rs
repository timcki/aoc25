use super::Day;
use crate::day;

#[derive(Debug, Clone)]
pub struct Grid {
    data: Vec<u8>,
    stride: usize, // store stride directly instead of computing dim.0 + 2
    dim: (usize, usize),
}

impl Grid {
    fn new(data: Vec<u8>, dim: (usize, usize)) -> Self {
        Grid {
            data,
            stride: dim.0 + 2,
            dim,
        }
    }

    #[inline]
    fn idx(&self, x: usize, y: usize) -> usize {
        y * self.stride + x
    }

    fn get_dim(&self) -> (usize, usize) {
        self.dim
    }

    fn remove_roll(&mut self, x: usize, y: usize) {
        let i = self.idx(x, y);
        self.data[i] = 0;
    }

    fn neighbors_sum(&self, x: usize, y: usize) -> (u8, bool) {
        let i = self.idx(x, y);
        let s = self.stride;
        // direct index arithmetic avoids 8 multiply operations
        let sum = self.data[i - s - 1]
            + self.data[i - s]
            + self.data[i - s + 1]
            + self.data[i - 1]
            + self.data[i + 1]
            + self.data[i + s - 1]
            + self.data[i + s]
            + self.data[i + s + 1];
        (sum, self.data[i] == 1)
    }
}

day!(Day4, 4, Grid);

impl Day for Day4 {
    type Parsed = Grid;

    fn parse(input: &'static str) -> Self::Parsed {
        let mut lines = input.lines().peekable();
        let line_len = lines.peek().map_or(0, |l| l.len());
        let padded = line_len + 2;

        let mut grid: Vec<u8> = Vec::with_capacity(padded * padded);
        grid.resize(padded, 0); // top padding

        for line in lines {
            grid.push(0);
            grid.extend(line.bytes().map(|b| (b == b'@') as u8));
            grid.push(0);
        }
        grid.resize(grid.len() + padded, 0); // bottom padding

        Grid::new(grid, (line_len, line_len))
    }

    fn part1(&self) -> i64 {
        let (w, h) = self.data.get_dim();
        let mut sum = 0i64;
        for y in 1..=h {
            for x in 1..=w {
                let (n, is_roll) = self.data.neighbors_sum(x, y);
                sum += (n < 4 && is_roll) as i64;
            }
        }
        sum
    }

    fn part2(&self) -> i64 {
        let mut data = self.data.clone();
        let (w, h) = data.get_dim();
        let mut sum = 0i64;
        loop {
            let mut removed = 0i64;
            for y in 1..=h {
                for x in 1..=w {
                    let (n, is_roll) = data.neighbors_sum(x, y);
                    if n < 4 && is_roll {
                        data.remove_roll(x, y);
                        removed += 1;
                    }
                }
            }
            if removed == 0 {
                break;
            }
            sum += removed;
        }
        sum
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_idx() {
        let g = Grid {
            data: vec![],
            stride: 6,
            dim: (4, 4),
        };
        assert_eq!(g.idx(1, 1), 7);
        assert_eq!(g.idx(1, 3), 19);
    }
}
