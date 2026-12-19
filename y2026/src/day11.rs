#[allow(dead_code)]
fn part_1(input: &str) -> i64 {
    let mut acc = 2026;
    for line in input.lines() {
        let (op, cond) = parse_command(line, acc);
        if cond.is_none_or(|cond| cond.matches()) {
            acc = op.calculate();
        }
    }
    acc
}

struct Operation {
    a: i64,
    b: i64,
    op: char,
}

struct Condition {
    a: i64,
    b: i64,
    sign: char,
}

fn parse_command(line: &str, acc: i64) -> (Operation, Option<Condition>) {
    let command = line.split_once("=").unwrap().1.trim();
    let mut parts = command.split(" ");
    let a = as_value(parts.next().unwrap(), acc);
    let op = parts.next().unwrap().chars().next().unwrap();
    let b = as_value(parts.next().unwrap(), acc);
    let mut cond = None;

    if let Some(_if) = parts.next() {
        let a = as_value(parts.next().unwrap(), acc);
        let sign = parts.next().unwrap().chars().next().unwrap();
        let b = as_value(parts.next().unwrap(), acc);
        cond = Some(Condition { a, b, sign });
    }

    (Operation { a, b, op }, cond)
}

fn as_value(val: &str, acc: i64) -> i64 {
    if val == "acc" {
        return acc;
    }
    val.parse().unwrap()
}

impl Operation {
    fn calculate(&self) -> i64 {
        match self.op {
            '+' => self.a + self.b,
            '-' => self.a - self.b,
            _ => panic!("Nope"),
        }
    }
}
impl Condition {
    fn matches(&self) -> bool {
        match self.sign {
            '<' => self.a < self.b,
            '>' => self.a > self.b,
            _ => panic!("Nope"),
        }
    }
}

#[allow(dead_code)]
fn part_2(input: &str) -> usize {
    input.len()
}

#[cfg(test)]
mod tests {
    use common::inputs::load_input_for_day;

    use super::{part_1, part_2};

    #[test]
    fn solve_part_1_example() {
        let input = r"acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";
        assert_eq!(part_1(input), 3545);
    }

    #[test]
    fn solve_part_1_challenge() {
        let input = load_input_for_day(11);
        assert_eq!(part_1(&input), 0);
    }

    #[test]
    fn solve_part_2_example() {
        let input = r"";
        assert_eq!(part_2(input), 0);
    }

    #[test]
    fn solve_part_2_challenge() {
        let input = load_input_for_day(11);
        assert_eq!(part_2(&input), 0);
    }
}
