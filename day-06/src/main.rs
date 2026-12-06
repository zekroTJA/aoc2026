use lib::*;
use std::collections::{HashMap, HashSet};
use std::str::FromStr;

#[derive(Debug)]
struct Instruction {
    id: usize,
    connections: Vec<usize>,
}

impl FromStr for Instruction {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (id_str, conns_str) = s.split_once('-').ok_or("invalid format")?;
        let id = id_str.parse().map_err(|_| "failed to parse id")?;
        let connections = conns_str
            .split(',')
            .map(|c| c.parse())
            .collect::<Result<_, _>>()
            .map_err(|_| "failed parsing connection ids")?;
        Ok(Self { id, connections })
    }
}

fn main() {
    let input: String = lib::read_input!();

    let instructions = input
        .lines()
        .map(Instruction::from_str)
        .collect::<Result<Vec<_>, _>>()
        .expect("parse input");

    let grid = build_grid(&instructions);
    p1!(grid
        .get(grid.width() / 2, grid.width() / 2)
        .expect("middle"));

    let (grid, (x_offset, y_offset)) = find_grid_orientation(grid);
    let (x, y) = grid.find(&2026).expect("id");
    p2!(format!("{},{}", x + x_offset, y + y_offset));
}

type Connections = HashMap<usize, HashSet<usize>>;

fn find_grid_orientation(mut grid: Grid<usize>) -> (Grid<usize>, (isize, isize)) {
    const POSITIONS: [(isize, isize); 3] = [(47, 30), (29, 59), (56, 35)];

    let check = |grid: &Grid<usize>| {
        let (x1, y1) = grid.find(&1).expect("id 1");
        let (x_offset, y_offset) = (POSITIONS[0].0 - x1, POSITIONS[0].1 - y1);

        let (x2, y2) = grid.find(&2).expect("id 2");
        if x2 + x_offset != POSITIONS[1].0 || y2 + y_offset != POSITIONS[1].1 {
            return None;
        }

        let (x3, y3) = grid.find(&3).expect("id 3");
        if x3 + x_offset != POSITIONS[2].0 || y3 + y_offset != POSITIONS[2].1 {
            return None;
        }

        Some((x_offset, y_offset))
    };

    for _ in 0..3 {
        grid = grid.rotate_cw();
        if let Some(offsets) = check(&grid) {
            return (grid, offsets);
        }
        let hz_flipped = grid.mirror_horizontal();
        if let Some(offsets) = check(&hz_flipped) {
            return (hz_flipped, offsets);
        }
        let vert_flipped = grid.mirror_vertical();
        if let Some(offsets) = check(&vert_flipped) {
            return (vert_flipped, offsets);
        }
        let both_flipped = hz_flipped.mirror_vertical();
        if let Some(offsets) = check(&both_flipped) {
            return (both_flipped, offsets);
        }
    }

    panic!("no fitting orientation found")
}

fn build_grid(instructions: &[Instruction]) -> Grid<usize> {
    let mut all_connections = Connections::new();

    for instruction in instructions {
        all_connections
            .entry(instruction.id)
            .and_modify(|s| {
                instruction.connections.iter().for_each(|&c| {
                    s.insert(c);
                })
            })
            .or_insert(instruction.connections.iter().cloned().collect());

        for connection in &instruction.connections {
            all_connections
                .entry(*connection)
                .and_modify(|s| {
                    s.insert(instruction.id);
                })
                .or_insert(HashSet::from([instruction.id]));
        }
    }

    let (&corner, corner_neightbors) = all_connections
        .iter()
        .find(|(_, connecitons)| connecitons.len() == 2)
        .expect("start corner");

    let mut seen = HashSet::from([corner]);

    let mut first_row = vec![corner];
    let mut next = *corner_neightbors.iter().next().expect("neightbor");
    loop {
        first_row.push(next);
        seen.insert(next);
        let neightbors = all_connections.get(&next).expect("neightbors");
        if neightbors.len() == 2 {
            break;
        }
        next = *neightbors
            .iter()
            .find(|v| !seen.contains(v) && all_connections.get(v).expect("neightbors").len() < 4)
            .expect("edge");
    }

    let mut grid = vec![first_row];

    let size = grid[0].len(); // assumption: the grid is always rectengular
    for y in 1..size {
        let next = grid[y - 1]
            .iter()
            .map(|id| {
                all_connections
                    .get(id)
                    .expect("id")
                    .iter()
                    .find(|n| !seen.contains(*n))
                    .expect("next")
            })
            .cloned()
            .collect();
        seen.extend(&next);
        grid.push(next);
    }

    grid.into()
}
