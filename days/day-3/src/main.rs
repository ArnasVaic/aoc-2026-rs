use std::fmt;

struct ForestMap {
    trees: Vec<bool>,
    width: i32,
    height: i32,
}

impl ForestMap {
    fn has_tree(&self, row: i32, col: i32) -> bool {
        row >= 0
            && row < self.width
            && col >= 0
            && col < self.height
            && self.trees[(row * self.width + col) as usize]
    }

    fn has_grid_aligned_square(&self, row: i32, col: i32, size: i32) -> bool {
        self.has_tree(row, col)
            && self.has_tree(row, col + size)
            && self.has_tree(row + size, col)
            && self.has_tree(row + size, col + size)
    }

    fn bottom_square_corners(tl: (i32, i32), tr: (i32, i32)) -> ((i32, i32), (i32, i32)) {
        // This method assumes Forest plane orientation (row down, col right)
        // Forest map rows/cols
        // + - >
        // |   c
        // v r
        //
        // Given parameters must be
        // top left corner (tl)
        // top right corner (tr)
        //
        // Offset vector from TL -> TR (TR - TL)
        let tltr = (tr.0 - tl.0, tr.1 - tl.1);
        //
        // 90 degree turn clockwise (in forest orientation)
        // (r, c) -> (c, -r)
        let tlbl = (tltr.1, -tltr.0);
        // TLBL = BL - TL ~ BL = TL + TLBL
        let bl = (tl.0 + tlbl.0, tl.1 + tlbl.1);
        // BR = BL + BL -> BR (BL -> BR = TL -> TR)
        let br = (bl.0 + tltr.0, bl.1 + tltr.1);
        (bl, br)
    }

    fn has_rotated_square(&self, tl: (i32, i32), tr: (i32, i32)) -> bool {
        let (bl, br) = ForestMap::bottom_square_corners(tl, tr);
        let tl_tree = self.has_tree(tl.0, tl.1);
        let tr_tree = self.has_tree(tr.0, tr.1);
        let bl_tree = self.has_tree(bl.0, bl.1);
        let br_tree = self.has_tree(br.0, br.1);
        tl_tree && tr_tree && bl_tree && br_tree
    }

    fn grid_aligned_square_cnt(&self) -> usize {
        let mut squares = 0;
        for row in 0..self.height {
            for col in 0..self.width {
                for corner in (col + 1)..self.width {
                    if self.has_grid_aligned_square(row, col, corner - col) {
                        squares += 1;
                    }
                }
            }
        }
        squares
    }

    fn rotated_square_cnt(&self) -> usize {
        let mut squares = 0;
        // Last column cannot have a square
        for row in 0..(self.height - 1) {
            // Skip last row, can't have squares
            for col in 0..(self.width - 1) {
                if !self.has_tree(row, col) {
                    // No top left corner here
                    continue;
                }
                // When looking for a top right corner
                // It must be in the I quadrant (but not x = 0)
                // to be considered to be the top right corner
                for tl_row in 0..(row + 1) {
                    for tl_col in (col + 1)..self.width {
                        if self.has_rotated_square((row, col), (tl_row, tl_col)) {
                            squares += 1;
                        }
                    }
                }
            }
        }
        squares
    }
}

impl fmt::Debug for ForestMap {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in 0..self.height {
            let rb = row * self.width;
            let re = rb + self.width;
            for tree in &self.trees[rb as usize..re as usize] {
                write!(f, "{}", if *tree { '#' } else { '.' })?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

fn main() {
    let read_result = std::fs::read_to_string("inputs/day-3.txt");
    let fm = match read_result {
        Ok(input_text) => parse_forest(&input_text),
        Err(error) => panic!("{error}"),
    };
    let aligned_squares = fm.grid_aligned_square_cnt();
    let rotated_squares = fm.rotated_square_cnt();
    println!("Day 3, Part 1: {aligned_squares}, Part 2: {rotated_squares}");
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
        width: width as i32,
        height: height as i32,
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

        assert_eq!(fm.grid_aligned_square_cnt(), 1);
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

        assert_eq!(fm.grid_aligned_square_cnt(), 1);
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

        assert_eq!(fm.grid_aligned_square_cnt(), 1);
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

        assert_eq!(fm.grid_aligned_square_cnt(), 1);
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

        assert_eq!(fm.grid_aligned_square_cnt(), 2);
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

        assert_eq!(fm.grid_aligned_square_cnt(), 2);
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

        assert_eq!(fm.grid_aligned_square_cnt(), 2);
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

        assert_eq!(fm.grid_aligned_square_cnt(), 2);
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

        assert_eq!(fm.grid_aligned_square_cnt(), 5);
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

        assert_eq!(fm.grid_aligned_square_cnt(), 30);
    }

    #[test]
    fn test_square_corners_01() {
        let (tl, tr) = ((0, 0), (0, 4));
        let (bl, br) = ForestMap::bottom_square_corners(tl, tr);
        assert_eq!(bl, (4, 0));
        assert_eq!(br, (4, 4));
    }

    #[test]
    fn test_square_corners_02() {
        let (tl, tr) = ((3, 0), (0, 1));
        let (bl, br) = ForestMap::bottom_square_corners(tl, tr);
        assert_eq!(bl, (4, 3));
        assert_eq!(br, (1, 4));
    }

    #[test]
    fn test_has_rotated_square_01() {
        let fm = parse_forest(&format!(
            "\
            #...#\n
            .....\n
            .....\n
            .....\n
            #...#"
        ));

        assert!(fm.has_rotated_square((0, 0), (0, 4)));
    }

    #[test]
    fn test_has_rotated_square_02() {
        let fm = parse_forest(&format!(
            "\
            .#...\n
            ....#\n
            .....\n
            #....\n
            ...#."
        ));

        assert!(fm.has_tree(0, 1));
        assert!(fm.has_tree(1, 4));
        assert!(fm.has_tree(3, 0));
        assert!(fm.has_tree(4, 3));

        assert!(fm.has_rotated_square((3, 0), (0, 1)));
    }

    #[test]
    fn test_find_rotated_squares_mini_01() {
        let fm = parse_forest(&format!(
            "\
            #...#\n
            .....\n
            .....\n
            .....\n
            #...#"
        ));

        assert!(fm.has_rotated_square((0, 0), (0, 4)));
        assert_eq!(fm.rotated_square_cnt(), 1);
    }

    #[test]
    fn test_find_rotated_squares_mini_02() {
        let fm = parse_forest(&format!(
            "\
            .#...\n
            ....#\n
            .....\n
            #....\n
            ...#."
        ));

        assert_eq!(fm.rotated_square_cnt(), 1);
    }

    #[test]
    fn test_find_rotated_squares_mini_03() {
        let fm = parse_forest(&format!(
            "\
            ..#..\n
            .....\n
            #...#\n
            .....\n
            ..#.."
        ));

        assert_eq!(fm.rotated_square_cnt(), 1);
    }

    #[test]
    fn test_find_rotated_squares_mini_04() {
        let fm = parse_forest(&format!(
            "\
            ....#..\n
            .......\n
            #......\n
            .......\n
            ......#\n
            .......\n
            ..#...."
        ));

        assert_eq!(fm.rotated_square_cnt(), 1);
    }

    #[test]
    fn test_find_rotated_squares_mini_05() {
        let fm = parse_forest(&format!(
            "\
            #..#..#\n
            .......\n
            .......\n
            #..#..#\n
            .......\n
            .......\n
            #..#..#"
        ));

        assert_eq!(fm.rotated_square_cnt(), 6);
    }

    #[test]
    fn test_find_rotated_squares_mini_06() {
        let fm = parse_forest(&format!(
            "\
            ..#....\n
            ....#..\n
            .#....#\n
            ...#...\n
            #....#.\n
            ..#....\n
            ....#.."
        ));

        assert_eq!(fm.rotated_square_cnt(), 6);
    }

    #[test]
    fn test_find_rotated_squares_mini_07() {
        let fm = parse_forest(&format!(
            "\
            #.###\n
            .##.#\n
            ##.##\n
            .#.#.\n
            .##.#"
        ));

        assert_eq!(fm.rotated_square_cnt(), 5);
    }

    #[test]
    fn test_find_rotated_squares_mini_08() {
        let fm = parse_forest(&format!(
            "\
            #######\n
            #######\n
            #######\n
            #######\n
            #######\n
            #######\n
            #######"
        ));

        assert_eq!(fm.rotated_square_cnt(), 196);
    }
}
