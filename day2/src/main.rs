fn byte_to_index(b: u8) -> i32 {
    match b {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => panic!("Unexpected value")
    }
}

fn read_input() -> Box<[u8]>
{
    std::fs::read("input.txt")
        .expect("Failed to read input.txt")
        .into_boxed_slice()
}

fn part_1() -> i32 {
    let input = read_input();
    let mut wrapped_position: i32 = 0;
    let mut total_distance: i32 = 0;

    for b in input {
        let next_wrapped_position = byte_to_index(b);
        let distance_to_next = (next_wrapped_position - wrapped_position - 1).rem_euclid(6) + 1;
        wrapped_position = next_wrapped_position;
        total_distance += distance_to_next;
    }

    total_distance
}

fn part_2() -> i32 {
    let input = read_input();
    let mut wrapped_position: i32 = 0;
    let mut total_distance: i32 = 0;

    let mut counts = [0i32; 6];
    input
        .iter()
        .map(|b| byte_to_index(*b))
        .for_each(|i| counts[i as usize] += 1);

    total_distance += counts[0] * 6;

    for n in (1..6).rev() {
        let count = counts[n as usize];
        if count == 0 { continue; }

        let distance_to_next = (n - wrapped_position).rem_euclid(6);
        wrapped_position = n;
        total_distance += 6 * (count - 1) + distance_to_next;
    }

    total_distance
}

fn main() {
    println!("PART 1: {}", part_1());
    println!("PART 2: {}", part_2());
}
