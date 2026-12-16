use std::collections::BTreeSet;

#[derive(Debug, Clone)]
enum Control {
    Append{digit: i32},
    Multiply{multiplier: i32},
    Divide{divisor: i32},
    Replace{x: i32, y: i32},
    Octal,
    Backspace
}

fn read_input() -> Box<[Control]> {
    std::fs::read("input.txt")
        .expect("Failed to read input.txt")
        .split(|b| b.is_ascii_whitespace())
        .filter(|bytes| !bytes.is_empty())
        .map(|bytes: &[u8]| {
            let inner = match bytes {
                [b'[', inner@ .., b']'] => inner,
                _ => panic!("Invalid syntax \"{:?}\"", bytes)
            };

            match inner {
                [ d @ b'0'..=b'9' ] => Control::Append { digit: (*d - b'0') as i32 },
                [ b'*', d @ b'0'..=b'9' ] => Control::Multiply { multiplier: (*d - b'0') as i32 },
                [ b'/', d @ b'0'..=b'9' ] => Control::Divide { divisor: (*d - b'0') as i32 },
                [ a @ b'0'..=b'9', b'-', b'>', b @ b'0'..=b'9' ] => Control::Replace { x: (*a - b'0') as i32, y: (*b - b'0') as i32 },
                b"oct" => Control::Octal,
                b"bksp" => Control::Backspace,
                _ => panic!("Invalid control \"{}\"", str::from_utf8(inner).unwrap())
            }
        })
        .collect()
}

fn combinations<'a, T, const N: usize>(slice: &'a [T]) -> impl Iterator<Item = [&'a T; N]> {
    let mut counter = [0usize; N];
    let mut finished = false;

    std::iter::from_fn(move || {
        if finished {
            return None;
        }

        let result = counter.map(|i| &slice[i]);
        let mut index = 0usize;

        finished = loop {
            if index >= counter.len() {
                break true;
            }

            counter[index] += 1;

            if counter[index] < slice.len() {
                break false;
            }

            counter[index] = 0;
            index += 1;
        };

        Some(result)
    })
}

fn apply_control(value: i32, ctrl: &Control) -> i32 {
    let new_value = match ctrl {
        Control::Append { digit } => value * 10 + digit,
        Control::Multiply { multiplier } => value * multiplier,
        Control::Divide { divisor } => value / divisor,
        Control::Replace { x, y } => format!("{}", value).bytes().map(|b| match (b - b'0') as i32 {
            i if i == *x => *y,
            i => i
        }).fold(0, |a, i| a * 10 + i),
        Control::Octal => format!("{:o}", value)
            .bytes()
            .map(|x| (x - b'0') as i32)
            .fold(0, |a, i| a * 10 + i),
        Control::Backspace => value / 10
    };

    // For part 2
    match new_value {
        10000.. => value,
        _ => new_value
    }
}

fn part_1() -> usize {
    combinations(&read_input())
        .map(|controls: [&Control; 3]| controls
            .iter()
            .cloned()
            .fold(0, apply_control))
        .collect::<BTreeSet<_>>()
        .iter()
        .cloned()
        .sum::<i32>() as usize
}

fn part_2() -> usize {
    fn check(set: &mut BTreeSet<i32>, value: i32, controls: &[Control]) {
        if controls.is_empty() { return }

        for control in controls {
            let new_value: i32 = apply_control(value, control);

            if value != new_value && set.insert(new_value) {
                check(set, new_value, controls);
            }
        }
    }

    let mut set = BTreeSet::new();
    check(&mut set, 0, &read_input());
    set.iter().sum::<i32>() as usize
}

fn main() {
    println!("PART 1: {}", part_1());
    println!("PART 2: {}", part_2());
}
