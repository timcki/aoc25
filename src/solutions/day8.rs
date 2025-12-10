use super::Day;
use crate::day;

day!(Day8, 8, Vec<Point>);

pub struct Point {
    x: i64,
    y: i64,
    z: i64,
}

pub struct UnionFind {
    parent: Vec<usize>,
    size: Vec<usize>,
    len: usize,
}

impl UnionFind {
    fn new(size: usize) -> Self {
        UnionFind {
            parent: (0..size).collect(),
            size: vec![1; size],
            len: size,
        }
    }

    fn find(&mut self, x: usize) -> usize {
        if self.parent[x] != x {
            self.parent[x] = self.find(self.parent[x]);
        }
        self.parent[x]
    }

    fn union(&mut self, x: usize, y: usize) {
        let root_x = self.find(x);
        let root_y = self.find(y);
        if root_x == root_y {
            return;
        }
        if self.size[root_x] < self.size[root_y] {
            self.parent[root_x] = root_y;
            self.size[root_y] += self.size[root_x];
        } else if self.size[root_x] > self.size[root_y] {
            self.parent[root_y] = root_x;
            self.size[root_x] += self.size[root_y];
        } else {
            self.parent[root_y] = root_x;
            self.size[root_x] += self.size[root_y];
        }
    }

    fn is_one_tree(&self) -> bool {
        self.size.iter().any(|s| s == &self.len)
    }
}

fn generate_pairs(points: &Vec<Point>) -> Vec<(usize, usize, i64)> {
    let mut pairs = Vec::new();
    for i in 0..points.len() {
        for j in i + 1..points.len() {
            let distance = points[i].distance_squared(&points[j]);
            pairs.push((i, j, distance));
        }
    }
    pairs.sort_by_key(|&(_, _, d)| d);
    pairs
}

impl Point {
    fn new(x: i64, y: i64, z: i64) -> Self {
        Point { x, y, z }
    }

    fn distance_squared(&self, other: &Point) -> i64 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        let dz = self.z - other.z;
        dx * dx + dy * dy + dz * dz
    }
}

impl Day for Day8 {
    type Parsed = Vec<Point>;

    fn parse(input: &'static str) -> Self::Parsed {
        input
            .lines()
            .map(|line| {
                let parts: Vec<&str> = line.split(',').collect();
                Point::new(
                    parts[0].parse().unwrap(),
                    parts[1].parse().unwrap(),
                    parts[2].parse().unwrap(),
                )
            })
            .collect()
    }

    fn part1(&self) -> i64 {
        let mut uf = UnionFind::new(self.data.len());
        for (a, b, _) in generate_pairs(&self.data).iter().take(1000) {
            uf.union(*a, *b);
        }

        let mut sizes: Vec<usize> = (0..self.data.len())
            .filter(|&i| uf.parent[i] == i) // only roots
            .map(|i| uf.size[i])
            .collect();

        sizes.sort_by(|a, b| b.cmp(a));
        (sizes[0] * sizes[1] * sizes[2]) as i64
    }

    fn part2(&self) -> i64 {
        let mut uf = UnionFind::new(self.data.len());
        for (a, b, _) in generate_pairs(&self.data).iter() {
            uf.union(*a, *b);
            if uf.is_one_tree() {
                return self.data[*a].x * self.data[*b].x;
            }
        }
        0
    }
}
