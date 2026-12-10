use core::fmt;
use std::{collections::HashSet, ops::Div};

use log::info;
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{char, space0, u32},
    combinator::map,
    multi::separated_list1,
    sequence::preceded,
};

fn main() {
    env_logger::init();
    let read_result = std::fs::read_to_string("inputs/day-5.txt");
    let input = read_result.unwrap();

    let buttons = match parse_buttons.parse(&input) {
        Ok((_, buttons)) => buttons,
        Err(nom::Err::Error(e)) => panic!("{e}"),
        _ => panic!("Incomplete or idk."),
    };

    info!("{:?}", buttons);

    let ptv = possible_triple_values(&buttons);

    let pv = possible_values(&buttons);

    let p1: u32 = ptv.iter().sum();
    let p2: u32 = pv.iter().sum();
    println!("Day 5, Part 1: {p1}, Part 2: {p2}");
}

fn possible_values(buttons: &[Button]) -> HashSet<u32> {
    let mut scratch = vec![0; 20];
    let mut possible = HashSet::new();
    _possible_values(0, &buttons, &mut possible, &mut scratch);
    return possible;
}

fn _possible_values(
    number: u32,
    buttons: &[Button],
    possible: &mut HashSet<u32>,
    scratch: &mut [u32],
) {
    for b in buttons {
        // Try to apply rules
        let new_number = b.apply(number, scratch);

        if new_number > 9999 {
            // Reached value is too big, stop searching
            continue;
        }

        if possible.insert(new_number) {
            // This is a legit new value, investigate further
            info!("{number} --{b}-> {new_number}");
            _possible_values(new_number, buttons, possible, scratch);
        } else {
            // Already reached this value, no need
            // to do twice the work.
            continue;
        }
    }
}

fn possible_triple_values(buttons: &[Button]) -> HashSet<u32> {
    let mut scratch = vec![0; 20];
    let mut possible = HashSet::new();
    for b1 in buttons {
        let after_b1 = b1.apply(0, &mut scratch);
        if possible.insert(after_b1) {
            info!("{after_b1}: {b1}")
        }
        for b2 in buttons {
            let after_b2 = b2.apply(after_b1, &mut scratch);
            if possible.insert(after_b2) {
                info!("{after_b2}: {b1}{b2}")
            }
            for b3 in buttons {
                let after_b3 = b3.apply(after_b2, &mut scratch);
                if possible.insert(after_b3) {
                    info!("{after_b3}: {b1}{b2}{b3}")
                }
            }
        }
    }
    possible
}

#[derive(PartialEq, Eq, Copy, Clone, Debug)]
enum Button {
    Append(u32),
    Mul(u32),
    Div(u32),
    Replace(u32, u32),
    Oct,
    Bksp,
}

impl fmt::Display for Button {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Button::Append(n) => write!(f, "[{n}]"),
            Button::Mul(n) => write!(f, "[*{n}]"),
            Button::Div(n) => write!(f, "[/{n}]"),
            Button::Replace(a, b) => write!(f, "[{a}->{b}]"),
            Button::Oct => write!(f, "[oct]"),
            Button::Bksp => write!(f, "[bksp]"),
        }
    }
}

impl Button {
    fn apply(&self, num: u32, scratch: &mut [u32]) -> u32 {
        match self {
            Button::Mul(n) => n * num,
            Button::Div(n) => num.div(n),
            Button::Bksp => num.div(10),
            Button::Append(n) => 10 * num + n,
            Button::Replace(a, b) => {
                let len = write_scratch(num, scratch, 10);

                // Replace digits
                scratch.iter_mut().for_each(|val| {
                    if val == a {
                        *val = *b
                    }
                });

                read_scratch(len, scratch)
            }
            Button::Oct => {
                let len = write_scratch(num, scratch, 8);
                read_scratch(len, scratch)
            }
        }
    }
}

fn read_scratch(len: usize, scratch: &mut [u32]) -> u32 {
    scratch.iter().take(len).rfold(0, |acc, &a| 10 * acc + a)
}

fn write_scratch(num: u32, scratch: &mut [u32], base: u32) -> usize {
    if num == 0 {
        // Edge case
        scratch[0] = 0;
        return 1;
    }

    let mut digit_index = 0;
    let mut n = num;
    while n > 0 {
        let new_n = n.div(base);

        scratch[digit_index] = n - base * new_n;
        digit_index += 1;
        n = new_n;
    }
    digit_index
}

fn parse_buttons(input: &str) -> IResult<&str, Vec<Button>> {
    let (input, btns) = separated_list1(space0, parse_button).parse(input)?;
    Ok((input, btns))
}

fn parse_button(input: &str) -> IResult<&str, Button> {
    let (input, _) = tag("[")(input)?;
    let (input, btn) = alt((
        map(tag("bksp"), |_| Button::Bksp),
        map(tag("oct"), |_| Button::Oct),
        map(preceded(char('/'), u32), Button::Div),
        map(preceded(char('*'), u32), Button::Mul),
        map((u32, tag("->"), u32), |(a, _, b)| Button::Replace(a, b)),
        map(u32, Button::Append),
    ))
    .parse(input)?;
    let (input, _) = tag("]")(input)?;
    Ok((input, btn))
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_buttons() {
        let result = parse_buttons("[9] [*9] [/2] [1->9] [oct] [bksp]");
        let buttons = result.unwrap().1;

        assert_eq!(
            buttons,
            vec![
                Button::Append(9),
                Button::Mul(9),
                Button::Div(2),
                Button::Replace(1, 9),
                Button::Oct,
                Button::Bksp
            ]
        );
    }

    #[test]
    fn test_apply_oct() {
        let mut scratch = vec![0; 20];
        assert_eq!(Button::Oct.apply(99, &mut scratch), 143);
        assert_eq!(Button::Oct.apply(123, &mut scratch), 173);
        assert_eq!(Button::Oct.apply(173, &mut scratch), 255);
    }

    #[test]
    fn test_apply_replace() {
        let mut scratch = vec![0; 20];
        assert_eq!(Button::Replace(1, 8).apply(101, &mut scratch), 808);
        assert_eq!(Button::Replace(0, 8).apply(0, &mut scratch), 8);
    }

    #[test]
    fn test_apply_bksp() {
        let mut scratch = vec![0; 20];
        assert_eq!(Button::Bksp.apply(26, &mut scratch), 2);
        assert_eq!(Button::Bksp.apply(2, &mut scratch), 0);
    }

    #[test]
    fn test_apply_mul() {
        let mut scratch = vec![0; 20];
        assert_eq!(Button::Mul(11).apply(123, &mut scratch), 1353);
    }

    #[test]
    fn test_apply_div() {
        let mut scratch = vec![0; 20];
        assert_eq!(Button::Div(7).apply(118, &mut scratch), 16);
        assert_eq!(Button::Div(7).apply(16, &mut scratch), 2);
    }

    #[test]
    fn test_apply_append() {
        let mut scratch = vec![0; 20];
        assert_eq!(Button::Append(9).apply(81, &mut scratch), 819);
    }

    #[test]
    fn test_apply_chain_1() {
        assert_eq!(
            apply(&Button::Append(9), &Button::Append(4), &Button::Mul(7)),
            658
        );
    }

    #[test]
    fn test_apply_chain_2() {
        assert_eq!(apply(&Button::Append(9), &Button::Oct, &Button::Mul(7)), 77);
    }

    fn apply(b1: &Button, b2: &Button, b3: &Button) -> u32 {
        let mut scratch = vec![0; 20];
        let r1 = b1.apply(0, &mut scratch);
        let r2 = b2.apply(r1, &mut scratch);
        b3.apply(r2, &mut scratch)
    }
}
