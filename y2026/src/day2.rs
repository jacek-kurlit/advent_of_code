use itertools::Itertools;

#[allow(dead_code)]
fn part_1(input: &str) -> i32 {
    let mut sum = 0;
    let mut curr = 'r';
    for c in input.trim().chars() {
        sum += dist(curr, c);
        curr = c;
    }

    sum
}

const fn index(c: char) -> i32 {
    match c {
        'r' => 1,
        'o' => 2,
        'y' => 3,
        'g' => 4,
        'b' => 5,
        'v' => 6,
        _ => panic!("Invalid char"),
    }
}

fn dist(curr: char, next: char) -> i32 {
    let mut diff = index(next) - index(curr);
    if diff <= 0 {
        diff += 6;
    }
    diff
}

#[allow(dead_code)]
fn part_2(input: &str) -> i32 {
    let mut counts = input.trim().chars().counts();
    dbg!(&counts);
    let mut curr = 'r';
    let mut sum = 0;
    while !counts.is_empty() {
        let (next, val) = find_next_best(counts.keys().copied().collect(), curr);
        sum += val + counts.remove(&next).unwrap_or_default().saturating_sub(1) as i32 * 6;
        curr = next;
    }
    sum
}

fn find_next_best(keys: Vec<char>, curr: char) -> (char, i32) {
    keys.into_iter()
        .map(|c| (c, dist(curr, c)))
        .sorted_by_key(|(_, d)| std::cmp::Reverse(*d))
        .next()
        .unwrap()
}

#[cfg(test)]
mod tests {
    use common::inputs::load_input_for_day;

    use super::{part_1, part_2};

    #[test]
    fn solve_part_1_example() {
        assert_eq!(part_1("obbvb"), 16);
        assert_eq!(part_1("roygbv"), 11);
        assert_eq!(part_1("vbgyor"), 30);
        assert_eq!(part_1("vvvvvv"), 35);
    }

    #[test]
    fn solve_part_1_challenge() {
        let input = load_input_for_day(2);
        assert_eq!(part_1(&input), 3840);
    }

    #[test]
    fn solve_part_2_example() {
        assert_eq!(part_2("rybryb"), 32);
        assert_eq!(part_2("vrvbvg"), 33);
        assert_eq!(part_2("groovyyoyo"), 55);
        assert_eq!(part_2("roygbvroygbvroygbv"), 103);
    }

    #[test]
    fn solve_part_2_challenge() {
        let input = load_input_for_day(2);
        assert_eq!(part_2(&input), 6493);
    }
}
