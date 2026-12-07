use glam::{Affine2, I64Vec2, Mat2, Mat3, Vec3Swizzles};
use std::collections::HashSet;
pub mod data;

use petgraph::{Undirected, csr::Csr};

#[derive(Clone, Copy)]
pub struct Edges {
    left: u32,
    right: &'static [u32],
}

pub struct Grid {
    grid: Vec<Vec<u32>>,
}

impl Grid {
    pub fn from_edges(edges: impl ExactSizeIterator<Item = Edges> + Clone) -> Grid {
        //cannot assume that the nodes are dense...
        let unique_nodes: HashSet<u32> = HashSet::from_iter(edges.clone().flat_map(move |edges| {
            edges
                .right
                .iter()
                .copied()
                .chain(std::iter::once(edges.left))
        }));

        let node_count = unique_nodes.len();
        let max_node_index = unique_nodes.into_iter().max().unwrap();

        println!("node count: {}", node_count);

        //convert into petgraph representation
        //add 1 since the nodes are 1-indexed
        let mut graph: Csr<(), (), Undirected> = Csr::with_nodes(max_node_index as usize + 1);

        for edge in
            edges.flat_map(move |edges| edges.right.iter().copied().map(move |r| (edges.left, r)))
        {
            graph.add_edge(edge.0, edge.1, ());
        }

        //now build the whole grid
        let grid = if let Some(corner) =
            (0..max_node_index).find(|node_index| graph.out_degree(*node_index) == 2)
        {
            let mut assigned_nodes = HashSet::new();
            let next = graph.neighbors_slice(corner).first().copied().unwrap();
            let mut top_row = vec![corner, next];
            assigned_nodes.insert(corner);
            assigned_nodes.insert(next);
            //first build one row of the grid
            while let neighbours = graph.neighbors_slice(*top_row.last().unwrap())
                && neighbours.len() == 3
            {
                let next = neighbours
                    .iter()
                    .copied()
                    .find(|neighbour_index| {
                        graph.out_degree(*neighbour_index) != 4
                            && !assigned_nodes.contains(neighbour_index)
                    })
                    .unwrap();
                top_row.push(next);
                assigned_nodes.insert(next);
            }
            //now build the rest of the grid
            let mut rows = vec![top_row];
            while let prev_row = rows.last().unwrap()
                && assigned_nodes.len() < node_count
            {
                let mut next_row = Vec::new();
                for node_index in prev_row {
                    if let Some(index_below) = graph
                        .neighbors_slice(*node_index)
                        .iter()
                        .copied()
                        .find(|neighbour_index| !assigned_nodes.contains(neighbour_index))
                    {
                        assigned_nodes.insert(index_below);
                        next_row.push(index_below);
                    } else {
                        println!("Grid so far:");
                        for row in &rows {
                            for node in row {
                                print!(" {:4}", node);
                            }
                            println!();
                        }
                        panic!(
                            "Couldn't find an unassigned node connecting to {node_index}! This node is connected to: {:?}",
                            graph.neighbors_slice(*node_index)
                        );
                    }
                }
                rows.push(next_row);
            }

            rows
        } else {
            Vec::new()
        };

        Grid { grid }
    }

    pub fn centre(&self) -> u32 {
        let x = self.grid[0].len() / 2;
        let y = self.grid.len() / 2;
        self.grid[y][x]
    }

    pub fn orient(
        &self,
        align_1: I64Vec2,
        align_2: I64Vec2,
        align_3: I64Vec2,
        target: u32,
    ) -> I64Vec2 {
        //we need a position, reflection and rotation
        //first get the position in the grid we found
        let find_position = |id: u32| {
            self.grid.iter().enumerate().find_map(|(y, row)| {
                row.iter().position(|node| *node == id).map(|x| I64Vec2 {
                    x: x as i64,
                    y: y as i64,
                })
            })
        };

        let position_of_1 = find_position(1).unwrap();
        let position_of_2 = find_position(2).unwrap();
        let position_of_3 = find_position(3).unwrap();
        let position_of_target = find_position(target).unwrap();

        //this is actually a matrix inversion problem lol
        //unfortunately glam only supports float matrices
        let matrix_p = Mat3::from_cols(
            position_of_1.as_vec2().extend(1.0),
            position_of_2.as_vec2().extend(1.0),
            position_of_3.as_vec2().extend(1.0),
        );

        let matrix_t = Mat3::from_cols(
            align_1.as_vec2().extend(1.0),
            align_2.as_vec2().extend(1.0),
            align_3.as_vec2().extend(1.0),
        );

        let matrix_m = matrix_t.mul_mat3(&matrix_p.inverse());
        let coords_2026 = matrix_m.mul_vec3(position_of_target.as_vec2().extend(1.0));

        coords_2026.as_i64vec3().xy()
    }
}

impl std::fmt::Display for Grid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for row in &self.grid {
            for entry in row {
                write!(f, "{:4} ", entry)?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}
