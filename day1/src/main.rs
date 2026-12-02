use std::{collections::BTreeMap, ops::AddAssign};

fn read_input() -> Box<[u16]>
{
    std::fs::read_to_string("input.txt")
        .expect("Failed to read input.txt")
        .split("\n")
        .filter(|s| !s.is_empty())
        .map(|s| s.parse::<u16>().expect("Bad input format"))
        .collect()
}

fn main() {
    let input = read_input();
    let mut counts_map: BTreeMap<u16, u32> = BTreeMap::new();
    input.iter().for_each(|n| counts_map.entry(*n).or_insert(0).add_assign(1));
    let mut counts: Box<[(u16, u16)]> = counts_map.iter().map(|(n, m)| (*n, *m as u16)).collect();
    counts.select_nth_unstable_by(2, |a, b| a.1.cmp(&b.1));
    let output = counts[..3].iter().map(|a| a.0 as u64).fold(1, |a, e| a * e);
    println!("OUTPUT: {}", output);
}
