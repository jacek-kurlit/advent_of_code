use std::{
    collections::HashMap,
    ops::{Add, Div},
};

#[allow(dead_code)]
fn part_1(input: &str) -> String {
    let points: HashMap<ID, Point> = input.trim().lines().map(parse).collect();
    let (x, y) = find_coords("SHOVEL", &points);
    format!("{x},{y}")
}

fn parse(line: &str) -> (ID, Point) {
    let (id, rest) = line.split_once(" is ").unwrap();
    let point = if rest.starts_with("at") {
        let (x, y) = rest.split_once(",").unwrap();
        Point::At(x.replace("at ", "").parse().unwrap(), y.parse().unwrap())
    } else if rest.starts_with("between") {
        let (id1, id2) = rest.split_once(" and ").unwrap();
        Point::Between(id1.replace("between ", "").to_string(), id2.to_string())
    } else {
        let (coords, id) = rest.split_once(" from ").unwrap();
        let (x, y) = coords.split_once(",").unwrap();
        Point::From(x.parse().unwrap(), y.parse().unwrap(), id.to_string())
    };
    (id.to_string(), point)
}

fn find_coords(name: &str, points: &HashMap<ID, Point>) -> (i32, i32) {
    match points.get(name).unwrap() {
        Point::At(x, y) => (*x, *y),
        Point::From(dx, dy, id) => {
            let (x, y) = find_coords(id, points);
            (x + dx, y + dy)
        }
        Point::Between(id1, id2) => {
            let (x1, y1) = find_coords(id1, points);
            let (x2, y2) = find_coords(id2, points);
            (x1.add(x2).div(2), y1.add(y2).div(2))
        }
    }
}

type ID = String;

enum Point {
    At(i32, i32),
    From(i32, i32, ID),
    Between(ID, ID),
}

#[allow(dead_code)]
fn part_2(input: &str) -> String {
    todo!()
}

#[cfg(test)]
mod tests {
    use common::inputs::load_input_for_day;

    use super::{part_1, part_2};

    #[test]
    fn solve_part_1_example() {
        //a = (X + CM) / 2
        //a = (RDJ + CM) / 2
        //2a = X + CM
        //2a = RDJ + CM
        //HFMTW is between X and CM
        //HFMTW is between RDJ and CM
        //RDJ is -1,-262 from FTH
        let input = r"A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";
        assert_eq!(part_1(input), "10185,13797");
    }

    #[test]
    fn solve_part_1_challenge() {
        let input = load_input_for_day(7);
        assert_eq!(part_1(&input), "12663,19080");
    }

    #[test]
    fn solve_part_2_example() {
        let input = r"";
        assert_eq!(part_2(input), "");
    }

    #[test]
    fn solve_part_2_challenge() {
        let input = load_input_for_day(7);
        assert_eq!(part_2(&input), 0);
    }
}
