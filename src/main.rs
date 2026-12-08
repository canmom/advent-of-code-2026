use std::env;

use glam::i64vec2;

mod problem1;
mod problem2;
mod problem3;
mod problem4;
mod problem5;
mod problem6;
mod problem7;

fn main() {
    let problem: u32 = env::args()
        .nth(1)
        .and_then(|s| str::parse(&s).ok())
        .unwrap_or(1);

    match problem {
        1 => {
            println!("# Problem 1");
            let numbers = problem1::count_numbers();
            println!("numbers:\n {}", numbers);
            println!("product of most common: {}", numbers.product_most());
            println!("product of least common: {}", numbers.product_least());
        }
        2 => {
            println!("# Problem 2");
            println!(
                "Robot travels: {}",
                problem2::robot_distance(problem2::PROGRAM.chars().map(problem2::index))
            );
            println!(
                "Longest program has length: {}",
                problem2::longest_permutation(problem2::PROGRAM)
            )
        }
        3 => {
            println!("# Problem 3");
            println!("Squares: {}", problem3::find_squares(problem3::MAP));
            println!(
                "Squares with rotation: {}",
                problem3::find_squares_with_rotation(&problem3::MAP)
            );
        }
        4 => {
            println!("# Problem 4");
            let total_separate: usize = problem4::BARCODES
                .into_iter()
                .map(problem4::minimum_instructions_build)
                .sum();
            println!("total instructions as separate codes: {}", total_separate);
            let total_joined: usize =
                problem4::minimum_instructions_build(&problem4::BARCODES.concat());
            println!("total instructions as one huge code: {}", total_joined);
        }
        5 => {
            println!("# Problem 5");
            println!(
                "sum of numbers that can be made with max 3 ops: {}",
                problem5::transitive_closure_depth_sum(&problem5::ELF_OPS, 3)
            );
            println!(
                "sum of numbers that can be made without ever exceeding 9999: {}",
                problem5::transitive_closure_limited_sum(&problem5::ELF_OPS, 9999)
            );
        }
        6 => {
            println!("# Problem 6");
            let grid = problem6::Grid::from_edges(problem6::data::ELF_GRID.iter().copied());
            println!("Grid:\n{}", grid);
            println!("Centre: {}", grid.centre());
            let target_position =
                grid.orient(i64vec2(47, 30), i64vec2(29, 59), i64vec2(56, 35), 2026);
            println!("Position of 2026 after alignment: {}", target_position);
        }
        7 => {
            println!("# Problem 7");
            println!(
                "The shovel can be found at: {:?}",
                problem7::find_recursive(problem7::data::INSTRUCTIONS.iter().copied(), "SHOVEL")
            );
            println!(
                "X can be found at: {:?}",
                problem7::find_recursive(problem7::data::INSTRUCTIONS.iter().copied(), "X")
            );
        }
        _ => {
            println!("This problem has not yet been solved!")
        }
    }
}
