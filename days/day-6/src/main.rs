use std::{
    alloc::Layout,
    collections::{HashMap, HashSet, hash_map::Entry},
};

use nom::{
    IResult, Parser,
    character::complete::{char, usize},
    combinator::map,
    multi::separated_list1,
};

#[derive(Debug)]
struct Light {
    id: usize,
    adj: [usize; 4],
    adj_cnt: usize,
    edge_dist: Option<u32>,
}

#[derive(Debug)]
struct ManualLine {
    id: usize,
    adj: Vec<usize>,
}

fn main() {
    env_logger::init();
    let read_result = std::fs::read_to_string("inputs/day-6-mini.txt");
    let input = read_result.unwrap();
    let manual = parse_manual(&input).unwrap().1;
    let (cns, ids) = init_cns_and_lookup(&manual);
    println!("{:?}", ids);
    for l in &cns {
        println!("{:?}", l);
    }
    println!("Day 6, Part1 {:?}", manual);
}

fn assign_edge_dist(cns: &mut Vec<Light>, ids: &mut HashMap<usize, usize>) {
    let visited = &mut HashSet::with_capacity(cns.len());
    for i in 0..cns.len() {
        light_edge_dist(i, cns, visited)
    }
}

fn light_edge_dist(light_cns_index: usize, cns: &mut [Light], visited: &mut HashSet<usize>) {
    // visited - nodes for which calculation already began
    // whether it finished can be checked by seeing
    // if the node edge_distance has a value

    if !visited.insert(light_cns_index) && cns[light_cns_index].edge_dist.is_none() {
        // Somebody already asked for this node edge distance value further up the tree.
        // Do no work, else causes inf loop?
        return;
    }

    // We want to assign the given light a measure: distance to the edge
    // we can do that recursively by looking at its neighbours, if the
    // some neighbour has edge_distance x and it's smaller than edge distances
    // of all other neighbours then we know that the current node is x + 1
    // distance units away from the edge. Edges (and corners) have distance measure 0
    // because they have less than 4 connections.
    if cns[light_cns_index].adj_cnt < 4 {
        // This is an edge or a corner
        cns[light_cns_index].edge_dist = Some(0);
        return;
    }

    // Try to calculate metrics for surrounding neighbours if they do not have them already:
    for adj_id in cns[light_cns_index].adj {
        if cns[adj_id].edge_dist.is_none() {
            light_edge_dist(adj_id, cns, visited);
        }
    }

    
    // How to stop infinite mutual recursion?
    // Have a visited map where if this node is visited, we can't
    // try to determine it's distance from edge measure again
    // and have to wait for other node results.

    return 1 + u32::min(
        u32::min(
            l,
            light_edge_dist(cns[light_cns_index].adj[1], cns, visited),
        ),
        u32::min(
            light_edge_dist(cns[light_cns_index].adj[2], cns, visited),
            light_edge_dist(cns[light_cns_index].adj[3], cns, visited),
        ),
    );
}

fn lazy_non_negative_min(a: impl Fn() -> u32, b: impl Fn() -> u32) -> u32 {
    let a_value = a();
    if a_value > 0 {
        return u32::min(a_value, b());
    }
    0
}

// CNS - contigous node storage
fn init_cns_and_lookup(manual: &[ManualLine]) -> (Vec<Light>, HashMap<usize, usize>) {
    // CNS and id lookup are gonna have at least as many entries as the manual
    let mut cns = Vec::with_capacity(manual.len());
    let mut ids = HashMap::with_capacity(manual.len());

    // First loop only populates the CNS
    for entry in manual {
        // Slightly annoying -- suppose a completely new entry, to update the adj
        // all of the referenced lights should already be part of the CNS
        try_initialize_light_entry(entry.id, &mut cns, &mut ids);
        for neighbour_id in &entry.adj {
            try_initialize_light_entry(*neighbour_id, &mut cns, &mut ids);
        }
    }

    // Second loop fill in adj members
    for entry in manual {
        // Surely this won't crash...
        let entry_cns_index = ids[&entry.id];
        for adj_id in &entry.adj {
            let adj_cns_index = ids[&*adj_id];
            match cns.get_disjoint_mut([entry_cns_index, adj_cns_index]) {
                Ok([a, b]) => {
                    // Update not only a -> b, but also b -> a
                    // And let's hope no connections are repeated in the input file...
                    a.adj[a.adj_cnt] = b.id;
                    a.adj_cnt += 1;

                    b.adj[b.adj_cnt] = a.id;
                    b.adj_cnt += 1;
                }
                Err(err) => {
                    panic!("Manual contained self loop : {err}");
                }
            }
        }
    }

    (cns, ids)
}

fn try_initialize_light_entry(
    light_id: usize,
    cns: &mut Vec<Light>,
    ids: &mut HashMap<usize, usize>,
) {
    if !ids.contains_key(&light_id) {
        // Index in CNS is length before inserting
        let cns_index = cns.len();
        cns.push(Light {
            id: light_id,
            adj: [usize::MAX; 4],
            adj_cnt: 0,
            edge_dist: None,
        });
        ids.insert(light_id, cns_index);
    }
}

fn parse_manual(input: &str) -> IResult<&str, Vec<ManualLine>> {
    separated_list1(char('\n'), parse_manual_line).parse(input)
}

fn parse_manual_line(input: &str) -> IResult<&str, ManualLine> {
    map(
        (usize, char('-'), separated_list1(char(','), usize)),
        |(id, _, adj)| ManualLine { id, adj },
    )
    .parse(input)
}
