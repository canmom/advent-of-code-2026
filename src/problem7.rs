pub mod data;

use std::collections::{HashMap, VecDeque};

use glam::IVec2;

#[derive(Clone, Copy, Debug)]
pub enum Instruction {
    Exact(IVec2),
    Between(&'static str, &'static str),
    Relative {
        to: &'static str,
        offset: IVec2,
    },
    Extend {
        opposite: &'static str,
        centre: &'static str,
    },
}
use Instruction::*;

/// Find the target node by walking back recursively.
/// Does not work if it depends on nodes whose existence is implicit in other rules.
pub fn find_recursive(
    instructions: impl Iterator<Item = (&'static str, Instruction)>,
    target: &'static str,
) -> Instruction {
    let mut map: HashMap<&'static str, Instruction> = HashMap::from_iter(instructions);
    let mut queue = VecDeque::new();

    loop {
        let mut implicit_queue = VecDeque::new();
        queue.push_back((target, map[target]));
        while let Some(instruction) = queue.pop_front() {
            match instruction {
                (_, Exact(_)) => (),
                (instruction_index, Between(ins1, ins2)) => {
                    let contains_1 = map.contains_key(ins1);
                    let contains_2 = map.contains_key(ins2);
                    if contains_1 && contains_2 {
                        if let Exact(pos1) = map[ins1]
                            && let Exact(pos2) = map[ins2]
                        {
                            map.insert(instruction_index, Exact((pos1 + pos2) / 2));
                        } else {
                            println!("Recursing: {ins1}, {ins2}");
                            queue.push_back((ins1, map[ins1]));
                            queue.push_back((ins2, map[ins2]));
                            queue.push_back(instruction);
                        }
                    } else {
                        if !contains_1 {
                            implicit_queue.push_back(ins1);
                        }
                        if !contains_2 {
                            implicit_queue.push_back(ins2);
                        }
                    }
                }
                (instruction_index, Relative { to, offset }) => {
                    match map.get(to) {
                        Some(Exact(pos)) => {
                            map.insert(instruction_index, Exact(pos + offset));
                        }
                        Some(_) => {
                            println!("Recursing: {to}");
                            queue.push_back((to, map[to]));
                            queue.push_back(instruction);
                        }
                        None => {
                            //needs indirect inference
                            implicit_queue.push_back(to)
                        }
                    }
                }
                (instruction_index, Extend { centre, opposite }) => {
                    let contains_centre = map.contains_key(centre);
                    let contains_opposite = map.contains_key(opposite);
                    if contains_centre && contains_opposite {
                        if let Exact(pos_centre) = map[centre]
                            && let Exact(pos_opposite) = map[opposite]
                        {
                            map.insert(instruction_index, Exact(2 * pos_centre - pos_opposite));
                        } else {
                            println!("Recursing extension: {centre}, {opposite}");
                            queue.push_back((centre, map[centre]));
                            queue.push_back((opposite, map[opposite]));
                            queue.push_back(instruction);
                        }
                    } else {
                        if !contains_centre {
                            implicit_queue.push_back(centre);
                        }
                        if !contains_opposite {
                            implicit_queue.push_back(opposite);
                        }
                    }
                }
            }
        }
        if implicit_queue.is_empty() {
            break;
        } else {
            println!("Found {} implicit nodes", implicit_queue.len());
            while let Some(to_find) = implicit_queue.pop_front() {
                //search for a way to resolve this implicit
                for (&index, &instruction) in map.iter() {
                    match instruction {
                        Between(i, other) | Between(other, i)
                            if i == to_find && index != target =>
                        {
                            match (map.get(other), map.get(index)) {
                                (Some(Exact(opposite)), Some(Exact(centre))) => {
                                    //we can resolve it right now
                                    map.insert(to_find, Exact(2 * centre - opposite));
                                    break;
                                }
                                (None, None) => {
                                    //recurse and come back
                                    println!(
                                        "Recursively resolving implicit: {}, {}",
                                        other, index
                                    );
                                    implicit_queue.push_back(other);
                                    implicit_queue.push_back(index);
                                }
                                (None, _) => {
                                    println!("Recursively resolving implicit: {}", other);
                                    implicit_queue.push_back(other);
                                }
                                (_, None) => {
                                    println!("Recursively resolving implicit: {}", index);
                                    implicit_queue.push_back(index);
                                }
                                _ => (),
                            }
                        }
                        _ => (),
                    }
                }
            }
        }
    }

    map[target]
}
