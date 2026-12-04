#[derive(Debug, Clone, Copy, PartialEq)]
enum BarColor {
    R, O, Y, G, B, V
}

impl BarColor {
    fn from_char(c: char) -> Option<Option<BarColor>> {
        match c {
            'r' => Some(Some(BarColor::R)),
            'o' => Some(Some(BarColor::O)),
            'y' => Some(Some(BarColor::Y)),
            'g' => Some(Some(BarColor::G)),
            'b' => Some(Some(BarColor::B)),
            'v' => Some(Some(BarColor::V)),
            '?' => Some(None),
            _ => None
        }
    }
}

struct Barcode {
    colors: Box<[Option<BarColor>]>
}

impl Barcode {
    fn from_string(s: &str) -> Barcode {
        Barcode {
            colors: s
                .chars()
                .filter_map(|c| BarColor::from_char(c))
                .collect()
        }
    }

    fn calc_min_instructions(&self) -> usize {
        for n in 1.. {
            let mut instructions: Vec<Option<BarColor>> = vec![None; n];

            let matched = self.colors
                .iter()
                .enumerate()
                .all(|(i, color)| {
                    let i = i % instructions.len();
                    let instruction = &mut instructions[i];
                    match instruction {
                        None => { *instruction = *color; true },
                        _ => *instruction == *color || *color == None,
                    }
                });
                
            if matched { return n }
        }

        unreachable!()
    }
}

fn read_input() -> Box<[Barcode]> {
    std::fs::read_to_string("input.txt")
        .expect("Failed to read input")
        .split_whitespace()
        .filter(|s| !s.is_empty())
        .map(|s| Barcode::from_string(s))
        .collect()
}

fn read_input_single_barcode() -> Barcode {
    Barcode::from_string(
        std::fs::read_to_string("input.txt")
            .expect("Failed to read input")
            .as_str())
}

fn part_1() -> usize {
    let codes = read_input();
    codes
        .iter()
        .map(|b| b.calc_min_instructions())
        .sum()
}

fn part_2() -> usize {
    read_input_single_barcode().calc_min_instructions()
}

fn main() {
    println!("PART 1: {}", part_1());
    println!("PART 2: {}", part_2());
}
