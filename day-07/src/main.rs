use lib::*;
use std::collections::{HashMap, HashSet};
use std::str::FromStr;

#[derive(Debug)]
enum Location {
    Absolute(Pos),
    Relative(Pos, String),
    Between(String, String),
}

#[derive(Debug)]
struct Waypoint {
    id: String,
    location: Location,
}

impl FromStr for Waypoint {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (id, rest) = s.split_once(" is ").ok_or("invalid format")?;
        let location = match rest.split_once(" ").ok_or("invalid format")? {
            ("at", rest) => {
                Location::Absolute(rest.parse().map_err(|_| "failed parsing coordinate")?)
            }
            ("between", rest) => {
                let (l_id, r_id) = rest
                    .trim()
                    .split_once(" and ")
                    .ok_or("invalid between format")?;
                Location::Between(l_id.to_string(), r_id.to_string())
            }
            _ => {
                let (pos, id) = rest.split_once(" from ").ok_or("invalid relative format")?;
                Location::Relative(
                    pos.parse().map_err(|_| "failed parsing relative pos")?,
                    id.to_string(),
                )
            }
        };

        Ok(Self {
            id: id.to_string(),
            location,
        })
    }
}

fn main() {
    let input: String = lib::read_input!();

    let waypoints = input
        .lines()
        .map(Waypoint::from_str)
        .collect::<Result<Vec<_>, _>>()
        .expect("parse waypoints");

    let waypoints_map =
        waypoints
            .iter()
            .fold(HashMap::<&str, Vec<&Waypoint>>::new(), |mut m, wp| {
                m.entry(wp.id.as_str())
                    .and_modify(|e| e.push(wp))
                    .or_insert(vec![wp]);
                m
            });

    let p = follow_waypoint(&waypoints_map, "SHOVEL").expect("pos");
    p1!(format!("{},{}", p.x, p.y));

    let points = find_all_reachable_waypoints(&waypoints_map);
    find_x(&points);
}

fn find_x(points: &HashSet<Pos>) -> Pos {
    for pos in points {
        dbg!(get_x_size(points, *pos));
    }

    todo!()
}

fn get_x_size(cords: &HashSet<Pos>, at: Pos) -> isize {
    // Thats not totally accurate because it should find the diagonal distance
    // to the next corner of the bounding box, but whatever, should be enough
    // to constraint the search radius
    // let max_distance = at
    //     .manhattan_distance(bounds_a)
    //     .min(at.manhattan_distance(bounds_b)) as isize;

    for i in 1.. {
        let has = cords.contains(&(at + Pos { x: i, y: i }))
            && cords.contains(&(at + Pos { x: i, y: -i }))
            && cords.contains(&(at + Pos { x: -i, y: -i }))
            && cords.contains(&(at + Pos { x: -i, y: i }));
        if !has {
            return i - 1;
        }
    }

    0
}

fn find_all_reachable_waypoints(waypoints: &HashMap<&str, Vec<&Waypoint>>) -> HashSet<Pos> {
    let mut points = HashSet::new();

    for wp in waypoints.keys() {
        if let Some(p) = follow_waypoint(&waypoints, wp) {
            points.insert(p);
        }
    }

    points
}

fn follow_waypoint<'a>(waypoints: &'a HashMap<&str, Vec<&Waypoint>>, from: &'a str) -> Option<Pos> {
    let from_wps = waypoints.get(from)?;

    for from_wp in from_wps {
        match from_wp.location {
            Location::Absolute(pos) => return Some(pos),
            Location::Relative(rel, ref rel_from) => {
                if let Some(v) = follow_waypoint(waypoints, rel_from.as_str()).map(|v| v + rel) {
                    return Some(v);
                }
            }
            Location::Between(ref a, ref b) => {
                if let (Some(a), Some(b)) = (
                    follow_waypoint(waypoints, a.as_str()),
                    follow_waypoint(waypoints, b.as_str()),
                ) {
                    let pivot = (b - a) / 2;
                    return Some(a + pivot);
                }
            }
        }
    }

    None
}
