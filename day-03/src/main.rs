use lib::*;
use std::collections::HashSet;

fn main() {
    let input: String = lib::read_input!();

    let grid: Grid<char> = input.as_str().into();

    p1!(count_squares(&grid, find_squares_from_pos));
    p2!(count_squares(&grid, find_squares_from_pos_rotaed));
}

type CountFunc = fn(grid: &Grid<char>, px: isize, py: isize) -> Vec<[(isize, isize); 4]>;

fn count_squares(grid: &Grid<char>, f: CountFunc) -> usize {
    let mut all_squares = HashSet::new();

    for (y, row) in grid.rows().iter().enumerate() {
        for (x, &c) in row.iter().enumerate() {
            if c != '#' {
                continue;
            }
            let squares = f(grid, x as isize, y as isize);
            if squares.is_empty() {
                continue;
            }
            squares.iter().for_each(|&s| {
                all_squares.insert(s);
            });
        }
    }

    all_squares.len()
}

fn find_squares_from_pos(grid: &Grid<char>, px: isize, py: isize) -> Vec<[(isize, isize); 4]> {
    let mut squares = Vec::new();
    for x in px + 1..grid.width() {
        if !grid.get(x as isize, py as isize).is_some_and(|c| c == '#') {
            continue;
        }
        let edge_len = x - px;
        if !grid.get(px, py + edge_len).is_some_and(|c| c == '#') {
            continue;
        }
        if !grid.get(x, py + edge_len).is_some_and(|c| c == '#') {
            continue;
        }
        squares.push([(px, py), (x, py), (px, py + edge_len), (x, py + edge_len)]);
    }
    squares
}

fn find_squares_from_pos_rotaed(
    grid: &Grid<char>,
    px: isize,
    py: isize,
) -> Vec<[(isize, isize); 4]> {
    let mut squares = Vec::new();
    for x in px + 1..grid.width() {
        for y in (py - x)..=(py + x) {
            if y < 0 {
                continue;
            }
            if !grid.get(x, y).is_some_and(|c| c == '#') {
                continue;
            }
            let dx = x - px;
            let dy = y - py;
            if dx < 0 || dy < 0 {
                continue;
            }
            let d1 = (x - dy, y + dx);
            if !grid.get(d1.0, d1.1).is_some_and(|c| c == '#') {
                continue;
            }
            let d2 = (d1.0 - dx, d1.1 - dy);
            if !grid.get(d2.0, d2.1).is_some_and(|c| c == '#') {
                continue;
            }
            squares.push([(px, py), (x, y), d1, d2]);
        }
    }
    squares
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_count_squares_p1() {
        // 1
        assert_eq!(
            1,
            count_squares(
                &"#...#\n\
                    .....\n\
                    .....\n\
                    .....\n\
                    #...#"
                    .into(),
                find_squares_from_pos
            )
        );
        assert_eq!(
            1,
            count_squares(
                &".#..#\n\
                    .....\n\
                    .....\n\
                    .#..#\n\
                    ....."
                    .into(),
                find_squares_from_pos
            )
        );
        assert_eq!(
            1,
            count_squares(
                &".....\n\
                    .....\n\
                    .##..\n\
                    .##..\n\
                    ....."
                    .into(),
                find_squares_from_pos
            )
        );
        assert_eq!(
            1,
            count_squares(
                &"#.###\n\
                    .##.#\n\
                    ##.##\n\
                    .#.#.\n\
                    .##.#"
                    .into(),
                find_squares_from_pos
            )
        );

        // 2
        assert_eq!(
            2,
            count_squares(
                &"#..#\n\
                    .##.\n\
                    .##.\n\
                    #..#"
                    .into(),
                find_squares_from_pos
            )
        );
        assert_eq!(
            2,
            count_squares(
                &"#...#\n\
                    .....\n\
                    ..#.#\n\
                    .....\n\
                    #.#.#"
                    .into(),
                find_squares_from_pos
            )
        );
        assert_eq!(
            2,
            count_squares(
                &"#...#..\n\
                    .......\n\
                    ..#...#\n\
                    .......\n\
                    #...#..\n\
                    .......\n\
                    ..#...#"
                    .into(),
                find_squares_from_pos
            )
        );
        assert_eq!(
            2,
            count_squares(
                &".##..\n\
                    .##.#\n\
                    .....\n\
                    #.##.\n\
                    ..##."
                    .into(),
                find_squares_from_pos
            )
        );

        // 5
        assert_eq!(
            5,
            count_squares(
                &"#.#.#\n\
                    .....\n\
                    #.#.#\n\
                    .....\n\
                    #.#.#"
                    .into(),
                find_squares_from_pos
            )
        );

        // 30
        assert_eq!(
            30,
            count_squares(
                &"#####\n\
                    #####\n\
                    #####\n\
                    #####\n\
                    #####"
                    .into(),
                find_squares_from_pos
            )
        );
    }

    #[test]
    fn test_count_squares_p2() {
        assert_eq!(
            1,
            count_squares(
                &"#...#\n\
                    .....\n\
                    .....\n\
                    .....\n\
                    #...#"
                    .into(),
                find_squares_from_pos_rotaed
            )
        );
        assert_eq!(
            1,
            count_squares(
                &".#...\n\
                    ....#\n\
                    .....\n\
                    #....\n\
                    ...#."
                    .into(),
                find_squares_from_pos_rotaed
            )
        );
        assert_eq!(
            1,
            count_squares(
                &"..#..\n\
                    .....\n\
                    #...#\n\
                    .....\n\
                    ..#.."
                    .into(),
                find_squares_from_pos_rotaed
            )
        );
        assert_eq!(
            1,
            count_squares(
                &"....#..\n\
                    .......\n\
                    #......\n\
                    .......\n\
                    ......#\n\
                    .......\n\
                    ..#...."
                    .into(),
                find_squares_from_pos_rotaed
            )
        );
        assert_eq!(
            6,
            count_squares(
                &"#..#..#\n\
                    .......\n\
                    .......\n\
                    #..#..#\n\
                    .......\n\
                    .......\n\
                    #..#..#"
                    .into(),
                find_squares_from_pos_rotaed
            )
        );
        assert_eq!(
            6,
            count_squares(
                &"..#....\n\
                    ....#..\n\
                    .#....#\n\
                    ...#...\n\
                    #....#.\n\
                    ..#....\n\
                    ....#.."
                    .into(),
                find_squares_from_pos_rotaed
            )
        );
        assert_eq!(
            5,
            count_squares(
                &"#.###\n\
                    .##.#\n\
                    ##.##\n\
                    .#.#.\n\
                    .##.#"
                    .into(),
                find_squares_from_pos_rotaed
            )
        );
        assert_eq!(
            196,
            count_squares(
                &"#######\n\
                    #######\n\
                    #######\n\
                    #######\n\
                    #######\n\
                    #######\n\
                    #######"
                    .into(),
                find_squares_from_pos_rotaed
            )
        );
    }
}
