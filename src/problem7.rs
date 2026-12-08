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
                        //println!("Recursing: {ins1}, {ins2}");
                        queue.push_back((ins1, map[ins1]));
                        queue.push_back((ins2, map[ins2]));
                        queue.push_back(instruction);
                    }
                } else {
                    let mut find_mentions = |to_find: &'static str| {
                        let mut other_queue = Vec::new();
                        //this fails because we can end up with multiple rules pointing to the same node
                        //so we can't just assume we can have one rule to resolve its location
                        for (other_index, other_instruction) in map.clone().into_iter() {
                            match other_instruction {
                                Between(i, opposite)
                                    if i == to_find && other_index != instruction_index =>
                                {
                                    other_queue.push((
                                        to_find,
                                        Extend {
                                            opposite,
                                            centre: other_index,
                                        },
                                    ));
                                }
                                Between(opposite, i)
                                    if i == to_find && other_index != instruction_index =>
                                {
                                    other_queue.push((
                                        to_find,
                                        Extend {
                                            opposite,
                                            centre: other_index,
                                        },
                                    ))
                                }
                                Relative { to, offset } => other_queue.push((
                                    to_find,
                                    Relative {
                                        to,
                                        offset: -offset,
                                    },
                                )),
                                _ => {}
                            }
                        }
                        println!("Adding definitions: {:?}", other_queue);
                        println!();
                        map.extend(other_queue);
                    };
                    if !contains_1 {
                        println!("Missing instruction found, inserting extension: {}", ins1);
                        //find any other instruction that mentions ins1
                        find_mentions(ins1);
                    }
                    if !contains_2 {
                        println!("Missing instruction found, inserting extension: {}", ins2);
                        find_mentions(ins2);
                    }
                    queue.push_back(instruction);
                }
            }
            (instruction_index, Relative { to, offset }) => {
                match map.get(to) {
                    Some(Exact(pos)) => {
                        map.insert(instruction_index, Exact(pos + offset));
                    }
                    Some(_) => {
                        //println!("Recursing: {to}");
                        queue.push_back((to, map[to]));
                        queue.push_back(instruction);
                    }
                    None => {
                        //needs indirect inference
                        queue.push_back(instruction)
                    }
                }
            }
            (instruction_index, Extend { opposite, centre }) => {
                match (map.get(opposite), map.get(centre)) {
                    (Some(Exact(pos_opp)), Some(Exact(pos_cent))) => {
                        map.insert(instruction_index, Exact(pos_cent - (pos_opp - pos_cent)));
                    }
                    (None, _) => {
                        //not enough info to resolve this now
                        println!("Unable to resolve extension: missing {opposite}");
                        queue.push_back(instruction);
                    }
                    (_, None) => {
                        println!("Unable to resolve extension: missing {centre}");
                        queue.push_back(instruction);
                    }
                    _ => {
                        println!("Recursing an extension: {opposite}, {centre}");
                        queue.push_back((opposite, map[opposite]));
                        queue.push_back((centre, map[centre]));
                        queue.push_back(instruction);
                    }
                };
            }
        }
    }
    map[target]
}
