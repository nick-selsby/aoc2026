struct Forest {
    data: Box<[bool]>,
    size: (usize, usize)
}

impl Forest {
    fn from_input(content: String) -> Forest {
        let rows = content
            .split_whitespace()
            .filter(|x| !x.is_empty())
            .collect::<Box<[&str]>>();

        let size = (rows.first().unwrap().len(), rows.len());
        
        let data: Box<[bool]> = rows
            .iter()
            .map(|x| x.chars().into_iter())
            .flatten()
            .map(|x| x == '#')
            .collect();

        Forest { data, size }
    }

    fn is_tree(&self, x: i32, y: i32) -> bool {
        match x >= 0 && y >= 0 && x < self.size.0 as i32 && y < self.size.1 as i32 {
            true => self.data[x as usize + y as usize * self.size.0],
            false => false
        }
    }

    fn count_squares(&self) -> usize {
        let mut count = 0usize;
        let size = (self.size.0 as i32, self.size.1 as i32);

        for y0 in 0..(size.1 - 1) {
            for x0 in 0..(size.0 - 1) {
                if !self.is_tree(x0, y0) { continue }

                for x1 in (x0 + 1)..size.0 {
                    if !self.is_tree(x1, y0) { continue }

                    let y1 = y0 + (x1 - x0);
                    if self.is_tree(x0, y1) && self.is_tree(x1, y1) {
                        count += 1;
                    }
                }
            }
        }

        count
    }

    fn count_squares_any_rotation(&self) -> usize {
        let mut count = 0usize;
        let size = (self.size.0 as i32, self.size.1 as i32);

        for y0 in 0..(size.1 - 1) {
            for x0 in 0..(size.0 - 1) {
                if !self.is_tree(x0, y0) { continue }
                
                for y1 in y0..size.1 {
                    for x1 in (x0 + 1)..size.0 {
                        if x0 == x1 && y0 == y1 { continue }
                        if !self.is_tree(x1, y1) { continue }

                        if self.is_tree(x0 - (y1 - y0), y0 + (x1 - x0)) && self.is_tree(x1 - (y1 - y0), y1 + (x1 - x0)) {
                            count += 1;
                        }
                    }
                }
            }
        }

        count
    }
}

fn part_1() -> usize {
    let forest = Forest::from_input(std::fs::read_to_string("input.txt").expect("Failed to read input"));
    forest.count_squares()
}

fn part_2() -> usize {
    let forest = Forest::from_input(std::fs::read_to_string("input.txt").expect("Failed to read input"));
    forest.count_squares_any_rotation()
}

fn main() {
    println!("PART 1: {}", part_1());
    println!("PART 2: {}", part_2());
}
