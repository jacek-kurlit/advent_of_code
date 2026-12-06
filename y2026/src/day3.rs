use itertools::Itertools;

#[allow(dead_code)]
fn part_1(input: &str) -> usize {
    let chars = input
        .trim()
        .lines()
        .map(|l| l.trim().chars().collect_vec())
        .collect_vec();
    let rows = chars.len();
    let cols = chars[0].len();
    let mut count = 0;
    for x0 in 0..(rows - 1) {
        for y0 in 0..(cols - 1) {
            for col in 1..cols {
                //we must not change y0 here
                if has_square(x0, y0, col, &chars) {
                    count += 1;
                }
            }
        }
    }
    count
}

fn has_square(x0: usize, y0: usize, col: usize, chars: &[Vec<char>]) -> bool {
    let rows = chars.len();
    let cols = chars[0].len();
    if x0 + col >= rows || y0 + col >= cols {
        return false;
    }
    // (x0,y0), (x0, y0+1), (x0+1, y0), (x0+1, y0+1)
    chars[x0][y0] == '#'
        && chars[x0][y0 + col] == '#'
        && chars[x0 + col][y0] == '#'
        && chars[x0 + col][y0 + col] == '#'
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
        assert_eq!(
            part_1(
                "#.###
.##.#
##.##
.#.#.
.##.#"
            ),
            1
        );
        assert_eq!(
            part_1(
                "#.#.#
.....
#.#.#
.....
#.#.#"
            ),
            5
        );
    }

    #[test]
    fn solve_part_1_challenge() {
        let input = load_input_for_day(3);
        assert_eq!(part_1(&input), 312);
    }

    #[test]
    fn solve_part_2_example() {
        let input = r"";
        assert_eq!(part_2(input), 0);
    }

    #[test]
    fn solve_part_2_challenge() {
        let input = load_input_for_day(3);
        assert_eq!(part_2(&input), 0);
    }
}
