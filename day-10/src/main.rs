use lib::*;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};

fn main() {
    let input: String = lib::read_input!();

    let grids = parse_grids(&input);

    let p1 = grids
        .iter()
        .map(|grid| {
            grid.find_all(&'@')
                .into_iter()
                .map(|start| shortest_path(grid, start))
                .sum::<usize>()
        })
        .fold(1, |v, d| v * d);
    p1!(p1);

    let p2 = grids
        .iter()
        .fold(1, |v, grid| v * shortest_path_combined_astar(grid));
    p2!(p2);
}

fn parse_grids(input: &str) -> Vec<Grid<char>> {
    let mut grids = vec![];

    let mut current = vec![];
    for line in input.trim().lines() {
        if line.is_empty() {
            grids.push(Grid::from(current.clone()));
            current.clear();
            continue;
        }
        current.push(line.chars().collect());
    }

    grids.push(Grid::from(current.clone()));
    current.clear();

    grids
}

fn shortest_path(grid: &Grid<char>, start: (isize, isize)) -> usize {
    let mut heap = BinaryHeap::from([Reverse((0, start))]);
    let mut seen = HashSet::from([start]);

    while let Some(Reverse((distance, pos))) = heap.pop() {
        for direction in Direction::all() {
            let Pos { x, y } = Pos::from(pos).mv(direction);
            if !seen.insert((x, y)) {
                continue;
            }
            match grid.get(x, y) {
                Some('S') => return distance + 1,
                Some('.') => heap.push(Reverse((distance + 1, (x, y)))),
                None | Some('#') => continue,
                Some(v) => unreachable!("unexpected character {v}"),
            }
        }
    }

    unreachable!("no S found")
}

/// First try
///
/// This implementation is very inefficient with a lot of starting points
/// because the search space kinda explodes, but this should work when you have
/// at least 32GiB of memory. :D
#[allow(dead_code)]
fn shortest_path_combined_dijkstras(grid: &Grid<char>) -> usize {
    let starts = grid
        .find_all(&'@')
        .iter()
        .map(|&s| s.into())
        .collect::<Vec<Pos>>();

    let mut heap = BinaryHeap::from([Reverse((0, starts.clone()))]);
    let mut seen = HashSet::from([starts.clone()]);

    while let Some(Reverse((distance, positions))) = heap.pop() {
        'outer: for direction in Direction::all() {
            let mut new_positions = Vec::with_capacity(positions.len());
            for &pos in &positions {
                let new_pos = pos.mv(direction);
                match grid.get(new_pos.x, new_pos.y) {
                    // The grids are all confined by crystals, so we can assume
                    // all outside positions are invalid
                    None => continue 'outer,
                    Some('#') => new_positions.push(pos),
                    Some('.' | 'S' | '@') => new_positions.push(new_pos),
                    Some(v) => unreachable!("unexpected character {v}"),
                }
            }

            if !seen.insert(new_positions.clone()) {
                continue 'outer;
            }

            if new_positions
                .iter()
                .map(|p| grid.get(p.x, p.y))
                .all(|t| t.is_some_and(|c| c == 'S'))
            {
                return distance + 1;
            }

            heap.push(Reverse((distance + 1, new_positions)));
        }
    }

    unreachable!("no combined S found")
}

fn heuristic(start: &[Pos], goal: &[Pos]) -> usize {
    assert_eq!(start.len(), goal.len());
    (0..start.len())
        .map(|i| start[i].manhattan_distance(goal[i]))
        .max()
        .expect("max")
}

/// Second try
///
/// A* with max distance heuristic which is way more efficient.
fn shortest_path_combined_astar(grid: &Grid<char>) -> usize {
    let starts = grid
        .find_all(&'@')
        .iter()
        .map(|&s| s.into())
        .collect::<Vec<Pos>>();
    let goals = grid
        .find_all(&'S')
        .iter()
        .map(|&s| s.into())
        .collect::<Vec<Pos>>();

    let mut heap = BinaryHeap::from([Reverse((0, 0, 0, starts.clone()))]);
    let mut best = HashMap::from([(starts.clone(), 0)]);

    while let Some(Reverse((_, _, distance, positions))) = heap.pop() {
        if best.get(&positions).is_some_and(|&d| d < distance) {
            // a shorter path to these positions was found after this was pushed
            continue;
        }

        if positions
            .iter()
            .map(|p| grid.get(p.x, p.y))
            .all(|t| t.is_some_and(|c| c == 'S'))
        {
            return distance;
        }

        'outer: for direction in Direction::all() {
            let mut new_positions = Vec::with_capacity(positions.len());
            for &pos in &positions {
                let new_pos = pos.mv(direction);
                match grid.get(new_pos.x, new_pos.y) {
                    // The grids are all confined by crystals, so we can assume
                    // all outside positions are invalid
                    None => continue 'outer,
                    Some('#') => new_positions.push(pos),
                    Some('.' | 'S' | '@') => new_positions.push(new_pos),
                    Some(v) => unreachable!("unexpected character {v}"),
                }
            }

            if best.get(&new_positions).is_some_and(|&d| d <= distance + 1) {
                continue;
            }
            best.insert(new_positions.clone(), distance + 1);

            let h_cost = heuristic(&new_positions, &goals);
            let f_cost = distance + 1 + h_cost;

            heap.push(Reverse((f_cost, h_cost, distance + 1, new_positions)));
        }
    }

    unreachable!("no combined S found")
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn combined_dijkstras_grid_1() {
        let grid = Grid::from(
            "###################\n\
             #@#...#@....#@....#\n\
             #.#.#.#.###.#.#####\n\
             #...#.#.#.#.#.#...#\n\
             #.#####.#.#.#.#.#.#\n\
             #....S#...#S#...#S#\n\
             ###################",
        );
        assert_eq!(21, shortest_path_combined_dijkstras(&grid));
    }

    #[test]
    fn combined_dijkstras_grid_2() {
        let grid = Grid::from(
            "#########################\n\
             #@..#.#@....#@..#.#@....#\n\
             #.###.#.#####.#.#.#####.#\n\
             #.....#.#...#.#.#.#.#...#\n\
             #####.#.#.###.###.#.#.###\n\
             #....S#....S#....S#....S#\n\
             #########################",
        );
        assert_eq!(16, shortest_path_combined_dijkstras(&grid));
    }

    #[test]
    fn combined_dijkstras_grid_3() {
        let grid = Grid::from(
            "#########################\n\
             #@..#...#@....#.#@......#\n\
             #.#.#.#.#.#####.#.#.#####\n\
             #.#...#.#.#.....#.#.....#\n\
             #.#######.#.###.#.#####.#\n\
             #...#...#.#...#.#.#...#.#\n\
             #.#.#.###.###.#.#.###.#.#\n\
             #.#....S#.....#S#...#..S#\n\
             #########################",
        );
        assert_eq!(34, shortest_path_combined_dijkstras(&grid));
    }

    #[test]
    fn combined_astar_grid_1() {
        let grid = Grid::from(
            "###################\n\
             #@#...#@....#@....#\n\
             #.#.#.#.###.#.#####\n\
             #...#.#.#.#.#.#...#\n\
             #.#####.#.#.#.#.#.#\n\
             #....S#...#S#...#S#\n\
             ###################",
        );
        assert_eq!(21, shortest_path_combined_astar(&grid));
    }

    #[test]
    fn combined_astar_grid_2() {
        let grid = Grid::from(
            "#########################\n\
             #@..#.#@....#@..#.#@....#\n\
             #.###.#.#####.#.#.#####.#\n\
             #.....#.#...#.#.#.#.#...#\n\
             #####.#.#.###.###.#.#.###\n\
             #....S#....S#....S#....S#\n\
             #########################",
        );
        assert_eq!(16, shortest_path_combined_astar(&grid));
    }

    #[test]
    fn combined_astar_grid_3() {
        let grid = Grid::from(
            "#########################\n\
             #@..#...#@....#.#@......#\n\
             #.#.#.#.#.#####.#.#.#####\n\
             #.#...#.#.#.....#.#.....#\n\
             #.#######.#.###.#.#####.#\n\
             #...#...#.#...#.#.#...#.#\n\
             #.#.#.###.###.#.#.###.#.#\n\
             #.#....S#.....#S#...#..S#\n\
             #########################",
        );
        assert_eq!(34, shortest_path_combined_astar(&grid));
    }
}
