use super::Day;
use crate::day;

pub struct Ranges {
    // the vec is sorted based on the start of the range, overlapping ranges are merged
    // ranges are (start, end) (non-inclusive for end)
    ranges: Vec<(u64, u64)>,
    nums: Vec<u64>,
}

// (1, 5); (3, 4)
// (1,5); (8; 10)
// (1, 4]; (5, 6)

impl Ranges {
    fn new() -> Self {
        Self {
            ranges: Vec::with_capacity(175),
            nums: Vec::with_capacity(1000),
        }
    }

    // (1-5), (8-10), (50-150)
    // + (11-15)
    // + (14-40)
    // + (35, 65)
    // + (4, 200)
    //
    // (11-15) i = 2
    //
    //
    fn add_range(&mut self, new_r: (u64, u64)) {
        let (mut start, mut end) = (new_r.0, new_r.1 + 1);

        if self.ranges.is_empty() {
            self.ranges.push((start, end));
            return;
        }

        // find all overlapping/adjacent ranges and merge them
        let mut first_overlap = self.ranges.len();
        let mut last_overlap = 0;
        let mut found_overlap = false;

        for (idx, &(s, e)) in self.ranges.iter().enumerate() {
            // ranges overlap/touch if: start <= e && end >= s
            if start <= e && end >= s {
                if !found_overlap {
                    first_overlap = idx;
                    found_overlap = true;
                }
                last_overlap = idx;
                start = start.min(s);
                end = end.max(e);
            }
        }

        if found_overlap {
            // replace first overlapping range with merged, remove rest
            self.ranges[first_overlap] = (start, end);
            if last_overlap > first_overlap {
                self.ranges.drain((first_overlap + 1)..=last_overlap);
            }
        } else {
            // no overlap, insert at correct position
            let i = self.ranges.partition_point(|r| r.0 < start);
            self.ranges.insert(i, (start, end));
        }
    }

    fn in_range(&self, num: u64) -> bool {
        self.ranges
            .iter()
            .any(|&(start, end)| start <= num && num < end)
    }
}

day!(Day5, 5, Ranges);

impl Day for Day5 {
    type Parsed = Ranges;

    fn parse(input: &'static str) -> Self::Parsed {
        let mut ranges = Ranges::new();
        let (rn, nums) = input.split_once("\n\n").unwrap();
        rn.lines().into_iter().for_each(|r| {
            let (start, end) = r.split_once('-').unwrap();
            ranges.add_range((start.parse().unwrap(), end.parse().unwrap()));
        });
        ranges.nums = nums.lines().map(|n| n.parse().unwrap()).collect();
        ranges
    }

    fn part1(&self) -> i64 {
        self.data
            .nums
            .iter()
            .filter(|&&num| self.data.in_range(num))
            .count() as i64
    }

    fn part2(&self) -> i64 {
        self.data
            .ranges
            .iter()
            .map(|&(start, end)| end - start)
            .sum::<u64>() as i64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_single_range() {
        let mut r = Ranges::new();
        r.add_range((5, 10));
        assert_eq!(r.ranges, vec![(5, 11)]); // end is exclusive
    }

    #[test]
    fn test_add_disjoint_ranges_in_order() {
        let mut r = Ranges::new();
        r.add_range((1, 5));
        r.add_range((10, 15));
        assert_eq!(r.ranges, vec![(1, 6), (10, 16)]);
    }

    #[test]
    fn test_add_disjoint_ranges_out_of_order() {
        let mut r = Ranges::new();
        r.add_range((10, 15));
        r.add_range((1, 5));
        assert_eq!(r.ranges, vec![(1, 6), (10, 16)]);
    }

    #[test]
    fn test_merge_adjacent_right() {
        let mut r = Ranges::new();
        r.add_range((1, 5));
        r.add_range((6, 10)); // adjacent (5+1 == 6)
        assert_eq!(r.ranges, vec![(1, 11)]);
    }

    #[test]
    fn test_merge_adjacent_left() {
        let mut r = Ranges::new();
        r.add_range((6, 10));
        r.add_range((1, 5));
        assert_eq!(r.ranges, vec![(1, 11)]);
    }

    #[test]
    fn test_merge_overlapping() {
        let mut r = Ranges::new();
        r.add_range((1, 10));
        r.add_range((5, 15));
        assert_eq!(r.ranges, vec![(1, 16)]);
    }

    #[test]
    fn test_merge_contained() {
        let mut r = Ranges::new();
        r.add_range((1, 20));
        r.add_range((5, 10)); // fully inside
        assert_eq!(r.ranges, vec![(1, 21)]);
    }

    #[test]
    fn test_merge_multiple_ranges() {
        let mut r = Ranges::new();
        r.add_range((1, 5));
        r.add_range((10, 15));
        r.add_range((20, 25));
        r.add_range((4, 21)); // spans all three
        assert_eq!(r.ranges, vec![(1, 26)]);
    }
}
