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
    for x0 in 0..rows {
        for y0 in 0..cols {
            if chars[x0][y0] != '#' {
                continue;
            }
            // (3) largest square that still fits inside the grid from (x0, y0)
            let max_size = (rows - 1 - x0).min(cols - 1 - y0);
            for size in 1..=max_size {
                if has_square(x0, y0, size, &chars) {
                    count += 1;
                }
            }
        }
    }
    count
}

fn has_square(x0: usize, y0: usize, size: usize, chars: &[Vec<char>]) -> bool {
    chars[x0][y0 + size] == '#' && chars[x0 + size][y0] == '#' && chars[x0 + size][y0 + size] == '#'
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
