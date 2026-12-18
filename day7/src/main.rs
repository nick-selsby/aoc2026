use std::{collections::HashMap, fs::File, io::{self, Write}};

use regex::regex;

#[derive(Debug)]
enum Instruction {
    Exact{decl: String, position: (i32, i32)},
    OffsetFrom{decl: String, from: String, offset: (i32, i32)},
    Between{decl: String, a: String, b: String},
}

fn read_instructions() -> Box<[Instruction]> {
    let re_exact = regex!(r"^([A-Z]+) is at (\d+),(\d+)$");
    let re_offset = regex!(r"^([A-Z]+) is ([\+-]\d+),([\+-]\d+) from ([A-Z]+)$");
    let re_between = regex!(r"^([A-Z]+) is between ([A-Z]+) and ([A-Z]+)$");

    std::fs::read_to_string("input.txt")
        .expect("No input.txt found")
        .split('\n')
        .filter(|s| !s.is_empty())
        .map(|s| {
            if let Some(captures) = re_exact.captures(s) {
                return Instruction::Exact {
                    decl: captures[1].to_owned(),
                    position: (captures[2].parse().unwrap(), captures[3].parse().unwrap()),
                };
            }

            if let Some(captures) = re_offset.captures(s) {
                return Instruction::OffsetFrom {
                    decl: captures[1].to_owned(),
                    from: captures[4].to_owned(),
                    offset: (captures[2].parse().unwrap(), captures[3].parse().unwrap())
                };
            }

            if let Some(captures) = re_between.captures(s) {
                return Instruction::Between {
                    decl: captures[1].to_owned(),
                    a: captures[2].to_owned(),
                    b: captures[3].to_owned(),
                };
            }

            panic!("Invalid instruction")
        })
        .collect()
}

fn solve_instructions<'a>(instructions: &'a [Instruction]) -> HashMap<&'a str, (i32, i32)> {
    let mut map: HashMap<&'a str, (i32, i32)> = HashMap::new();
    let mut count;

    loop {
        count = map.len();

        for i in instructions {
            match i {
                Instruction::Exact { decl, position } => {
                    map.entry(decl).or_insert(*position);
                },
                Instruction::OffsetFrom { decl, from, offset } => {
                    if let Some(from_position) = map.get(from.as_str()).cloned() {
                        map.entry(decl).or_insert_with(|| (
                            from_position.0 + offset.0,
                            from_position.1 + offset.1
                        ));
                    }
                },
                Instruction::Between { decl, a, b } => {
                    match (map.get(a.as_str()).cloned(), map.get(b.as_str()).cloned()) {
                        (Some(a_pos), Some(b_pos)) => {
                            map.entry(decl).or_insert_with(|| (
                                (a_pos.0 + b_pos.0) / 2,
                                (a_pos.1 + b_pos.1) / 2,
                            ));
                        },
                        _ => {}
                    }
                }
            }
        }

        if map.len() == count { break }
    }

    map
}

struct Grid {
    data: Box<[bool]>,
    offset: (i32, i32),
    size: (i32, i32),
}

fn create_grid_from_positions<'a>(map: &HashMap<&'a str, (i32, i32)>) -> Grid {
    let (min, max) = map
        .iter()
        .fold(((i32::MAX, i32::MAX), (i32::MIN, i32::MIN)), |(min, max), (_, &c)| {
            (
                (min.0.min(c.0), min.1.min(c.1)),
                (max.0.max(c.0), max.1.max(c.1)),
            )
        });

    let offset = min;
    let size = (max.0 - min.0 + 1, max.1 - min.1 + 1);
    let mut data = vec![false; (size.0 * size.1) as usize].into_boxed_slice();

    for (_, &(x, y)) in map {
        data[((x - offset.0) + (y - offset.1) * size.0) as usize] = true;
    }

    Grid { data, offset, size }
}

fn part_1() -> String {
    let is = read_instructions();
    let map = solve_instructions(&is);

    let coords = map["SHOVEL"];
    format!("{},{}", coords.0, coords.1)
}

fn main() {
    println!("PART 1: {}", part_1());
}
