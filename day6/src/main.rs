use std::collections::{BTreeMap, HashSet};

fn read_instructions() -> Box<[(i32, Box<[i32]>)]> {
    std::fs::read_to_string("input.txt")
        .expect("Failed to read input.txt")
        .split_whitespace()
        .filter(|s| !s.is_empty())
        .map(|s| s.split_once('-').expect("Invalid input syntax"))
        .map(|(id, conn_str)| (
            id.parse().expect("Invalid number"),
            conn_str.split(',').map(|s| s.parse().expect("Invalid number")).collect()
        ))
        .collect()
}

fn read_full_map() -> BTreeMap<i32, Vec<i32>> {
    let instructions = read_instructions();
    let mut map: BTreeMap<i32, Vec<i32>> = BTreeMap::new();

    for (id, conn_list) in &instructions {
        map
            .entry(*id)
            .or_default()
            .extend_from_slice(conn_list);

        conn_list.iter().for_each(|other| {
            map
                .entry(*other)
                .or_default()
                .push(*id);
        });
    }

    map
}

fn create_grid_no_orientation() -> (Box<[i32]>, usize) {
    let map = read_full_map();
    let width = map.len().isqrt();

    let mut seen_values = HashSet::<i32>::new();
    let mut grid = vec![0; width*width].into_boxed_slice();

    // Corner
    let mut value = map
        .iter()
        .filter_map(|(id, c)| match c.len() {
            2 => Some(*id),
            _ => None
        })
        .next()
        .unwrap();

    let mut last_value_1 = -1;
    let mut last_value_2 = -1;
    let mut index = 0;

    let mut traverse = |index: &mut usize, index_diff: isize, count: usize| {
        for i in 0..count {
            grid[*index] = value;
            seen_values.insert(value);
            *index = ((*index as isize) + index_diff) as usize;
            
            //value
            let next = map
                .get(&value)
                .unwrap()
                .iter()
                .filter(|t| !seen_values.contains(&t))
                .filter(|t| {
                    let neighbours = map
                        .get(t)
                        .unwrap();
                    
                    // HACK FIX for 2nd num after corner
                    if neighbours.contains(&last_value_2) { return false }

                    neighbours
                        .iter()
                        .filter(|t| !seen_values.contains(t))
                        .count() <= 2
                })
                .next()
                .unwrap()
                .clone();

            last_value_2 = last_value_1;
            last_value_1 = value;
            value = next;
        }
    };

    for side_length in (4..=40).rev().step_by(2) {
        traverse(&mut index, 1, side_length);
        traverse(&mut index, width as isize, side_length);
        traverse(&mut index, -1, side_length);
        traverse(&mut index, -(width as isize), side_length);
    
        index += width + 1;   
    }

    // Algo doesn't like the last part so do it manually
    traverse(&mut index, 1, 2);
    traverse(&mut index, width as isize, 2);
    traverse(&mut index, -1, 2);
    traverse(&mut index, -(width as isize), 1);

    grid[index] = value;
    grid[index + 1] = map
        .get(&value)
        .unwrap()
        .iter()
        .filter(|t| !seen_values.contains(&t))
        .next()
        .unwrap()
        .clone();

    (grid, width)
}

fn old_part_1() -> usize {
    let map = read_full_map();
    let map_width = map.len().isqrt();

    let mut current_tile = map
        .iter()
        .filter_map(|(id, c)| match c.len() {
            2 => Some(*id),
            _ => None
        })
        .next()
        .expect("No corners on the map?");

    let mut last_tile = current_tile;

    // Is this convoluted or what? There's probably a much easier solution :)
    // STRATEGY: To move to the center we move along the edge 20 spaces, and then 
    // down the middle 20 spaces. We can move along the edge checking neighbour counts.
    // Only move to a neighbour if it has 3 neighbours and it wasn't the tile we just visited

    for _ in 0..map_width/2 {
        let next = map
            .get(&current_tile)
            .unwrap()
            .iter()
            .cloned()
            .filter(|t| *t != last_tile)
            .filter(|t| map.get(t).unwrap().len() == 3)
            .next()
            .unwrap();

        last_tile = current_tile;
        current_tile = next;
    }

    let mut adjacent_tile = last_tile;

    // Adjacent tile acts as a "guide rope" that lets us make it to the center
    // Check our current neighbours t, and their neighbours u and THEIR neighbours v.
    // If v is the current adjacent tile, we can move to t and mark u as the next adjacent tile

    for _ in 0..map_width/2 {
        let (next, next_adjacent) = map
            .get(&current_tile)
            .unwrap()
            .iter()
            .cloned()
            .filter(|t| *t != last_tile && *t != adjacent_tile)
            .filter_map(|u| { map
                .get(&u)
                .unwrap()
                .iter()
                .filter(|v| **v != current_tile)
                .filter(|v| { map
                    .get(v)
                    .unwrap()
                    .contains(&adjacent_tile)
                })
                .next()
                .and_then(|v| Some((u, *v)))
            })
            .next()
            .unwrap();

        last_tile = current_tile;
        current_tile = next;
        adjacent_tile = next_adjacent;
    }

    current_tile as usize
}

fn part_1() -> usize {
    let (grid, width) = create_grid_no_orientation();
    grid[width/2 * (width + 1)] as usize
}

fn part_2() -> String {
    let (grid, width) = create_grid_no_orientation();
    
    const IN_COORDS: [(i32, i32); 3] = [
        (47, 30),
        (29, 59),
        (56, 35),
    ];

    let mut our_coords: [(i32, i32); 3] = [
        (0, 0),
        (0, 0),
        (0, 0),
    ];

    let mut target_coords: (i32, i32) = (0, 0);

    for (index, n) in grid.iter().enumerate() {
        match n {
            1..=3 => our_coords[(*n - 1) as usize] = ((index % width) as i32, (index / width) as i32),
            2026 => target_coords = ((index % width) as i32, (index / width) as i32),
            _ => {}
        }
    }

    let x_fac = match our_coords[1].0 - our_coords[0].0 {
        -18 => (1, 0),
        18 => (-1, 0),
        29 => (0, 1),
        -29 => (0, -1),
        _ => panic!("Invalid grid or bad logic")
    };

    let y_fac = match our_coords[1].1 - our_coords[0].1 {
        -18 => (1, 0),
        18 => (-1, 0),
        29 => (0, 1),
        -29 => (0, -1),
        _ => panic!("Invalid grid or bad logic")
    };

    let diff = (target_coords.0 - our_coords[0].0, target_coords.1 - our_coords[0].1);

    let final_diff = (
        IN_COORDS[0].0 + diff.0 * x_fac.0 + diff.1 * y_fac.0,
        IN_COORDS[0].1 + diff.0 * x_fac.1 + diff.1 * y_fac.1,
    );

    format!("{},{}", final_diff.0, final_diff.1)
}

fn main() {
    println!("(OLD METHOD) PART 1: {}", old_part_1());
    println!("PART 1: {}", part_1());
    println!("PART 2: {}", part_2());
}
