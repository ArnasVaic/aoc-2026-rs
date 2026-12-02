fn main() {
    let read_result = std::fs::read_to_string("inputs/day-2.txt");
    let waypoints = match read_result {
        Ok(input_text) => parse_waypoints(&input_text),
        Err(error) => panic!("{error}"),
    };
    let distance_covered: u32 = total_distance_covered(&waypoints);

    // Part 2:
    let ws = rearrange_waypoints(&waypoints);
    let largest_distance_covered = total_distance_covered(&ws);

    println!("Day 2, Part 1: {distance_covered}, Part 2: {largest_distance_covered}");
}

fn waypoint(sym: &str) -> u32 {
    match sym {
        "r" => 0,
        "o" => 1,
        "y" => 2,
        "g" => 3,
        "b" => 4,
        "v" => 5,
        _ => panic!("Unexpected character at ('{sym}')!"),
    }
}

fn distance(current: u32, target: u32) -> u32 {
    if target <= current {
        // Example: c = 3, t = 1
        // roygbv
        //  ^ ^
        //  t c
        //
        return 6 + target - current;
    }

    // Example: c = 1, t = 3
    // roygbv
    //  ^ ^
    //  c t
    return target - current;
}

fn total_distance_covered(waypoints: &[u32]) -> u32 {
    let mut distance_covered: u32 = 0;
    for w in waypoints {
        let current = distance_covered % 6;
        distance_covered += distance(current, *w);
    }
    distance_covered
}

fn rearrange_waypoints(waypoints: &[u32]) -> Vec<u32> {
    // roygbv
    // Notes:
    // when we begin from r, the biggest jump is to another r
    // when no more r waypoints are available, we have to choose
    // the next best, which is v (jump is 5, not 6)
    // after v, we jump to b and so on till we run out.
    // Attempt 1:
    // sort in descending order but move all r's (zeros) to the front?
    let rs: Vec<u32> = waypoints.iter().filter(|&w| *w == 0).copied().collect();
    let mut others: Vec<u32> = waypoints.iter().filter(|&w| *w != 0).copied().collect();
    others.sort_by(|w1, w2| w2.cmp(w1));
    [rs, others].concat()
}

fn parse_waypoints(input_text: &str) -> Vec<u32> {
    input_text
        .trim()
        .split("")
        .filter(|c| *c != "")
        .map(|c| waypoint(c))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_distance_forward() {
        // roygbv
        assert_eq!(distance(waypoint("r"), waypoint("g")), 3);
    }

    #[test]
    fn test_distance_backward() {
        // roygbv
        assert_eq!(distance(waypoint("b"), waypoint("o")), 3);
    }

    #[test]
    fn test_total_distance_mini_1() {
        // roygbv
        let ws = parse_waypoints("obbvb");
        assert_eq!(total_distance_covered(&ws), 16);
    }

    #[test]
    fn test_total_distance_mini_2() {
        // roygbv
        let ws = parse_waypoints("roygbv");
        assert_eq!(total_distance_covered(&ws), 11);
    }

    #[test]
    fn test_total_distance_mini_3() {
        // roygbv
        let ws = parse_waypoints("vbgyor");
        assert_eq!(total_distance_covered(&ws), 30);
    }

    #[test]
    fn test_total_distance_mini_4() {
        // roygbv
        let ws = parse_waypoints("vvvvvv");
        assert_eq!(total_distance_covered(&ws), 35);
    }

    #[test]
    fn test_largest_total_distance_mini_1() {
        // roygbv
        let ws = parse_waypoints("rybryb");
        let rws = rearrange_waypoints(&ws);
        assert_eq!(waypoint_str(&rws), "rrbbyy");
        assert_eq!(total_distance_covered(&rws), 32);
    }

    #[test]
    fn test_largest_total_distance_mini_2() {
        // roygbv
        let ws = parse_waypoints("vrvbvg");
        let rws = rearrange_waypoints(&ws);
        assert_eq!(waypoint_str(&rws), "rvvvbg");
        assert_eq!(total_distance_covered(&rws), 33);
    }

    #[test]
    fn test_largest_total_distance_mini_3() {
        // roygbv
        let ws = parse_waypoints("groovyyoyo");
        let rws = rearrange_waypoints(&ws);
        // assert_eq!(rws, parse_waypoints("rvgyyyoooo"));
        assert_eq!(total_distance_covered(&rws), 55);
    }

    #[test]
    fn test_largest_total_distance_mini_4() {
        // roygbv
        let ws = parse_waypoints("roygbvroygbvroygbv");
        let rws = rearrange_waypoints(&ws);
        // assert_eq!(rws, parse_waypoints("rvvvbg"));
        assert_eq!(total_distance_covered(&rws), 103);
    }

    fn waypoint_str(waypoints: &[u32]) -> String {
        waypoints
            .iter()
            .map(|w| match w {
                0 => 'r',
                1 => 'o',
                2 => 'y',
                3 => 'g',
                4 => 'b',
                5 => 'v',
                _ => panic!("Invalid waypoint value {w}"),
            })
            .collect()
    }
}
