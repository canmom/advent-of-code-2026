mod problem1;

fn main() {
    let numbers = problem1::count_numbers();
    println!("numbers:\n {}", numbers);
    println!("product of most common: {}", numbers.product_most());
    println!("product of least common: {}", numbers.product_least());
}
