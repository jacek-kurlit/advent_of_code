use itertools::Itertools;

#[allow(dead_code)]
fn part_1(input: &str) -> u32 {
    by_requency(input, std::cmp::Reverse)
}

fn by_requency<K: Ord>(input: &str, order: impl Fn(usize) -> K) -> u32 {
    input
        .lines()
        .map(|l| l.parse::<u32>().unwrap())
        .counts()
        .into_iter()
        .sorted_by_key(|&(_, count)| order(count))
        .take(3)
        .map(|v| v.0)
        .product()
}

#[allow(dead_code)]
fn part_2(input: &str) -> u32 {
    by_requency(input, |c| c)
}

#[cfg(test)]
mod tests {
    use common::inputs::load_input_for_day;

    use super::{part_1, part_2};

    #[test]
    fn solve_part_1_example() {
        let input = r"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
        assert_eq!(part_1(input), 186276);
    }

    #[test]
    fn solve_part_1_challenge() {
        let input = load_input_for_day(1);
        assert_eq!(part_1(&input), 329571312);
    }

    #[test]
    fn solve_part_2_example() {
        let input = r"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
        assert_eq!(part_2(input), 193050);
    }

    #[test]
    fn solve_part_2_challenge() {
        let input = load_input_for_day(1);
        assert_eq!(part_2(&input), 158870400);
    }
}
