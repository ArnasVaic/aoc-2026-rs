use std::collections::HashMap;

fn main() {
    let read_result = std::fs::read_to_string("inputs/day-1.txt");
    let ids = match read_result {
        Ok(input_text) => parse_ids(&input_text),
        Err(error) => panic!("{error}"),
    };
    let mut freq_pairs: Vec<_> = freq_map(&ids).iter().map(|(&k, &v)| (k, v)).collect();
    freq_pairs.sort_by(|(_, v1), (_, v2)| v2.cmp(v1));

    let ans1 = freq_pairs
        .iter()
        .take(3)
        .map(|(k, _)| *k)
        .reduce(|acc, elem| acc * elem)
        .unwrap_or(1);

    freq_pairs.sort_by(|(_, v1), (_, v2)| v1.cmp(v2));

    let ans2 = freq_pairs
        .iter()
        .take(3)
        .map(|(k, _)| *k)
        .reduce(|acc, elem| acc * elem)
        .unwrap_or(1);

    println!("Day 1, part 1: {ans1}, part 2: {ans2}");
}

fn parse_ids(input: &str) -> Vec<u32> {
    let result = input
        .split('\n')
        .filter(|s| !s.is_empty())
        .map(|s| s.parse::<u32>())
        .collect();

    match result {
        Ok(ids) => ids,
        Err(error) => panic!("{error}"),
    }
}

fn freq_map(ids: &[u32]) -> HashMap<u32, u32> {
    let mut groups = HashMap::new();
    for id in ids {
        *groups.entry(*id).or_insert(0) += 1
    }
    groups
}
