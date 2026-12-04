use std::fmt;

struct ForestMap {
    trees: Vec<bool>,
    width: usize,
    height: usize,
}

impl ForestMap {
    fn has_tree(&self, row: usize, col: usize) -> bool {
        row < self.width && col < self.height && self.trees[row * self.width + col]
    }

    fn has_square(&self, row: usize, col: usize, size: usize) -> bool {
        self.has_tree(row, col)
            && self.has_tree(row, col + size)
            && self.has_tree(row + size, col)
            && self.has_tree(row + size, col + size)
    }
}

impl fmt::Debug for ForestMap {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in 0..self.height {
            let rb = row * self.width;
            let re = rb + self.width;
            for tree in &self.trees[rb..re] {
                write!(f, "{}", if *tree { '#' } else { '.' })?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

fn find_squares(fm: &ForestMap) -> usize {
    let mut squares = 0;
    for row in 0..fm.height {
        for col in 0..fm.width {
            for corner in (col + 1)..fm.width {
                if fm.has_square(row, col, corner - col) {
                    squares += 1;
                }
            }
        }
    }
    squares
}

fn main() {
    let read_result = std::fs::read_to_string("inputs/day-3.txt");
    let fm = match read_result {
        Ok(input_text) => parse_forest(&input_text),
        Err(error) => panic!("{error}"),
    };
    let sq = find_squares(&fm);
    print!("Day 3, Part 1: {sq}");
}

fn parse_forest(input_text: &str) -> ForestMap {
    let grid: Vec<Vec<bool>> = input_text
        .split("\n")
        .into_iter()
        .filter(|&l| l != "")
        .map(|l| {
            l.trim()
                .split("")
                .filter(|&c| c != " " && c != "")
                .map(|c| match c {
                    "#" => true,
                    "." => false,
                    _ => panic!("Unexpected substring '{c}'"),
                })
                .collect()
        })
        .collect();

    let width = grid[0].len();
    let height = grid.len();

    assert!(width > 0);
    assert!(height > 0);
    assert!(grid.iter().all(|row| row.len() == width));

    ForestMap {
        trees: grid.iter().flatten().copied().collect(),
        width: width,
        height: height,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_squares_mini_1() {
        let fm = parse_forest(&format!(
            "#...#\n
            .....\n
            .....\n
            .....\n
            #...#"
        ));

        assert_eq!(find_squares(&fm), 1);
    }

    #[test]
    fn test_find_squares_mini_2() {
        let fm = parse_forest(&format!(
            "\
            .#..#\n
            .....\n
            .....\n
            .#..#\n
            ....."
        ));

        assert_eq!(find_squares(&fm), 1);
    }

    #[test]
    fn test_find_squares_mini_3() {
        let fm = parse_forest(&format!(
            "\
            .....\n
            .....\n
            .##..\n
            .##..\n
            ....."
        ));

        assert_eq!(find_squares(&fm), 1);
    }

    #[test]
    fn test_find_squares_mini_4() {
        let fm = parse_forest(&format!(
            "\
            #.###\n
            .##.#\n
            ##.##\n
            .#.#.\n
            .##.#"
        ));

        assert_eq!(find_squares(&fm), 1);
    }

    #[test]
    fn test_find_squares_mini_5() {
        let fm = parse_forest(&format!(
            "\
            #..#\n
            .##.\n
            .##.\n
            #..#"
        ));

        assert_eq!(find_squares(&fm), 2);
    }

    #[test]
    fn test_find_squares_mini_6() {
        let fm = parse_forest(&format!(
            "\
            #...#\n
            .....\n
            ..#.#\n
            .....\n
            #.#.#"
        ));

        assert_eq!(find_squares(&fm), 2);
    }

    #[test]
    fn test_find_squares_mini_7() {
        let fm = parse_forest(&format!(
            "\
            #...#..\n
            .......\n
            ..#...#\n
            .......\n
            #...#..\n
            .......\n
            ..#...#"
        ));

        assert_eq!(find_squares(&fm), 2);
    }

    #[test]
    fn test_find_squares_mini_8() {
        let fm = parse_forest(&format!(
            "\
            .##..\n
            .##.#\n
            .....\n
            #.##.\n
            ..##."
        ));

        assert_eq!(find_squares(&fm), 2);
    }

    #[test]
    fn test_find_squares_mini_9() {
        let fm = parse_forest(&format!(
            "\
            #.#.#\n
            .....\n
            #.#.#\n
            .....\n
            #.#.#"
        ));

        assert_eq!(find_squares(&fm), 5);
    }

    #[test]
    fn test_find_squares_mini_10() {
        let fm = parse_forest(&format!(
            "\
            #####\n
            #####\n
            #####\n
            #####\n
            #####"
        ));

        assert_eq!(find_squares(&fm), 30);
    }
}
