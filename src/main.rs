use std::env;

mod problem1;
mod problem2;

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
        _ => {
            println!("This problem has not yet been solved!")
        }
    }
}
