#[derive(Clone, Copy)]
pub enum Operation {
    Append(u32),
    Mult(u32),
    Div(u32),
    ReplaceDigit(u32, u32),
    ToOctal,
    ShiftRight,
}

use std::collections::{HashSet, VecDeque};

use Operation::*;

pub static ELF_OPS: [Operation; 9] = [
    ReplaceDigit(1, 9),
    Mult(6),
    Append(6),
    Mult(9),
    ToOctal,
    Append(3),
    ShiftRight,
    ReplaceDigit(0, 9),
    Div(2),
];

#[allow(unused)]
pub static TEST_OPS: [Operation; 6] = [
    Append(9),
    Mult(9),
    Div(2),
    ReplaceDigit(1, 9),
    ToOctal,
    ShiftRight,
];

fn apply_operation(val: u32, op: Operation) -> u32 {
    match op {
        Append(digit) => val * 10 + digit,
        Mult(factor) => val * factor,
        Div(factor) => val / factor,
        ReplaceDigit(from, to) => format!("{}", val)
            .replace(&from.to_string(), &to.to_string())
            .parse()
            .unwrap(),
        ToOctal => format!("{:o}", val).parse().unwrap(),
        ShiftRight => val / 10,
    }
}

pub fn transitive_closure_depth_sum(ops: &[Operation], op_count: usize) -> u32 {
    let mut created_numbers = HashSet::from([0]);
    let mut last_step_numbers = vec![0];
    for _ in 0..op_count {
        let mut step_numbers = Vec::new();
        for number in last_step_numbers {
            for op in ops {
                step_numbers.push(apply_operation(number, *op))
            }
        }
        for number in &step_numbers {
            created_numbers.insert(*number);
        }
        last_step_numbers = step_numbers;
    }
    created_numbers.iter().sum()
}

pub fn transitive_closure_limited_sum(ops: &[Operation], max_value: u32) -> u32 {
    let mut created_numbers = HashSet::from([0]);
    let mut queue = VecDeque::from([0]);

    while let Some(number) = queue.pop_front() {
        for op in ops {
            let next = apply_operation(number, *op);
            if next <= max_value && created_numbers.insert(next) {
                queue.push_back(next);
            }
        }
    }
    created_numbers.iter().sum()
}
