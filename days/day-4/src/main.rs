use std::collections::HashSet;

#[derive(Debug, PartialEq, PartialOrd, Ord, Hash, Eq, Clone, Copy)]
enum Color {
    R,
    O,
    Y,
    G,
    B,
    V,
    Wildcard,
}

fn main() {
    let read_result = std::fs::read_to_string("inputs/day-4.txt");

    let input_text = match read_result {
        Ok(ref input_text) => input_text,
        Err(error) => panic!("{error}"),
    };

    let dbs = parse_damaged_barcodes(&input_text);
    let part1: usize = dbs.iter().map(|b| minimal_instruction(&b)).sum();

    let db = parse_damaged_barcode(&input_text);
    let part2 = minimal_instruction(&db);

    println!("\nDay 4, Part 1: {part1}, Part 2: {part2}");
}

fn minimal_instruction(damaged_barcode: &Vec<Color>) -> usize {
    // Few edge cases like:
    // "???" -> 1
    // "<same-letter-n-times>" -> 1
    // "????a???" still 1
    //
    // What information can we know given a damaged barcode?
    // Postulates:
    // 1) number of unique (non '?') letters in a damaged barcode
    // is gonna be the minimal bound. You will always need that
    // much or more letters for a correct instruction.
    // 2) Instruction upper bounds is damaged barcode length.
    // 3) We don't actually need to construct the instruction
    // because we only care about its length so when looking for a
    // solution we can always convert the damaged barcode into a
    // non-damaged one by choosing one that best fits our need
    // (reduce instruction length as much as possible)
    // 4) The problems seems to be to find out the smallest length
    // of a string that repeats, how do we actually check that?
    // scan?
    //
    // Toy examples:
    //
    // rgbrgbrgbr
    // Ideas:
    // 1) Scan until we meet a letter we have encountered before
    // because that would mean there is a chance for a string to
    // repeat.
    //
    //    | from here we have saved "rgb" and try to consume the
    // same string over and over, if we can reach the end without
    // conflict that means we have succeded in finding the shortest
    // instruction (length of the string)
    //    v
    // rgbrgbrgbr
    //
    // in case of failure we appen more characters to it and keep
    // doing it untill we meet another letter we've already seen
    // (not many letters available so this will happen quite often)
    //
    // Example 2)
    // ?rv
    //
    // Brute force test or is it possible to make a better decision?
    // roygbv (colors in order)
    // - rrv - needs 3
    // - orv - needs 3
    // - ...
    // - vrv - needs 2 (test by example 1 algorithm to determine the 2)
    //
    // Example 3)
    // o??v???y - fuck thissss, how do we find optimal choices for ???
    // from postulate 1, min bound = 3
    // from postulate 2, max bound = 8
    //
    // Assume bound is 3, check if pattern supports this.
    // o?? if the optimal instruction would be of length 3, all first characters
    // v?? would match, discard bound.
    // ?y
    //
    // new min = 4:
    // o??v another character collision, discard
    // ???y
    //
    // new min = 5:
    // o??v? no conflicts, so possible to make instruction of length 5
    // ??y   perhaps this is all the work that we need to do -
    //       find minimum length such that conflicts do not occur?
    //
    // How to efficiently look for conflicts?
    // 1) Moving 1 chracter and jumping by current guess of bound to see
    // if they match would probably result in poor cache locality.
    // 2) Have a buffer as long as the given barcode (initialize with ?).
    // - Write to it the substring of length matching current bound guess
    // - After initial write we keep replacing the leftover ? and seeing
    // if any letters conflict, if they do stop and continue with the next bound guess.
    //
    // Postulate 1, initial min bound is unique chars (excluding '?')
    let min_bound = damaged_barcode
        .iter()
        .filter(|&&c| c != Color::Wildcard)
        .collect::<HashSet<_>>()
        .len();

    if min_bound == 0 {
        // Special case, all '?'
        return 1;
    }

    let max_bound = damaged_barcode.len();

    let mut scratch = vec![Color::Wildcard; max_bound];

    for instr_len in min_bound..(max_bound + 1) {
        if !conflicts(&damaged_barcode, instr_len, &mut scratch) {
            return instr_len;
        }
    }
    return max_bound;
}

fn conflicts(db: &Vec<Color>, instr_len: usize, scratch: &mut Vec<Color>) -> bool {
    scratch.fill(Color::Wildcard);
    for i in 0..db.len() {
        let j = i % instr_len;

        // Write to scratch when no conflict
        if scratch[j] == Color::Wildcard {
            scratch[j] = db[i];
        } else if scratch[j] != db[i] && db[i] != Color::Wildcard {
            // Conflict
            return true;
        }
    }
    // We found no conflict
    false
}

fn parse_damaged_barcodes(input_text: &str) -> Vec<Vec<Color>> {
    input_text
        .split("\n")
        .filter(|&s| s != "")
        .map(parse_damaged_barcode)
        .collect()
}

fn parse_damaged_barcode(input_text: &str) -> Vec<Color> {
    input_text
        .trim()
        .split("")
        .filter(|&s| s != "" && s != "\n")
        .into_iter()
        .map(parse_color)
        .collect()
}

fn parse_color(input_text: &str) -> Color {
    match input_text {
        "r" => Color::R,
        "o" => Color::O,
        "y" => Color::Y,
        "g" => Color::G,
        "b" => Color::B,
        "v" => Color::V,
        "?" => Color::Wildcard,
        _ => panic!("Unexpected color '{input_text}'!"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_01() {
        assert_eq!(
            parse_damaged_barcode("roygbv"),
            vec![Color::R, Color::O, Color::Y, Color::G, Color::B, Color::V,]
        );
    }

    #[test]
    fn test_conflicts_01() {
        let db = parse_damaged_barcode("o??v???y");
        let mut scratch = vec![Color::Wildcard; 10];

        assert!(conflicts(&db, 2, &mut scratch));
        assert!(conflicts(&db, 3, &mut scratch));
        assert!(conflicts(&db, 4, &mut scratch));
    }

    #[test]
    fn test_conflicts_02() {
        let db = parse_damaged_barcode("?rv");
        let mut scratch = vec![Color::Wildcard; 3];

        assert!(!conflicts(&db, 2, &mut scratch));
        assert_eq!(minimal_instruction(&db), 2);
    }
}
