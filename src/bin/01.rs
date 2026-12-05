use std::collections::{BinaryHeap, HashMap};

advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    let nums: Vec<u64> = input
        .lines()
        .map(|line| line.trim().parse::<u64>().unwrap())
        .collect();
    let frequency_map = ordered_frequencies(&nums);

    let most_freq = &frequency_map[&frequency_map.len() - 3..];
    let mut most_freq_sum = 1;
    for num in most_freq {
        most_freq_sum *= num;
    }
    Some(most_freq_sum)
}

pub fn part_two(input: &str) -> Option<u64> {
    let nums: Vec<u64> = input
        .lines()
        .map(|line| line.trim().parse::<u64>().unwrap())
        .collect();
    let frequency_map = ordered_frequencies(&nums);

    let least_freq = &frequency_map[..=2];
    let mut least_freq_sum = 1;
    for num in least_freq {
        least_freq_sum *= num;
    }
    Some(least_freq_sum)
}

fn ordered_frequencies(array: &[u64]) -> Vec<u64> {
    let mut map: HashMap<u64, usize> = HashMap::new();
    for &num in array {
        *map.entry(num).or_default() += 1
    }

    let mut heap = BinaryHeap::new();
    for (num, count) in map {
        heap.push((count, num));
    }

    heap.into_sorted_vec()
        .into_iter()
        .map(|(_, num)| num)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
