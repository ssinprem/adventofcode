use std::collections::HashMap;

use petgraph::graph::UnGraph;

pub fn parse(file: String) -> UnGraph<usize, ()> {
    let mut graph = UnGraph::new_undirected();
    let mut ids = HashMap::new();

    file.lines().for_each(|line| {
        let (t1, t2) = line.split_once("-").unwrap();
        let src_node_num = t1.parse::<usize>().unwrap();
        let target_node_nums = t2
            .split(",")
            .map(|t| t.parse::<usize>().unwrap())
            .collect::<Vec<usize>>();

        let src_node_id = if let Some(id) = ids.get(&src_node_num) {
            *id
        } else {
            let id = graph.add_node(src_node_num);
            ids.insert(src_node_num, id);
            id
        };
        for target_node_num in target_node_nums {
            let target_node_id = if let Some(id) = ids.get(&target_node_num) {
                *id
            } else {
                let id = graph.add_node(target_node_num);
                ids.insert(target_node_num, id);
                id
            };

            if graph.edges_connecting(src_node_id, target_node_id).count() == 0 {
                graph.add_edge(src_node_id, target_node_id, ());
            }
        }
    });
    graph
}

pub mod part1 {
    use std::collections::HashSet;

    use petgraph::visit::EdgeRef;

    use crate::parse;

    pub fn solve(file: String) -> usize {
        let graph = parse(file);

        let mut list = graph
            .node_indices()
            .map(|id| (id, graph.edges(id).map(|e| e.target()).collect::<Vec<_>>()))
            .collect::<Vec<_>>();

        while list.len() > 1 {
            // find candidate from less edge nodes
            let less_edge = list.iter().map(|(_, e)| e.len()).min().unwrap();
            let candidates = list
                .iter()
                .filter_map(|(n, e)| (e.len() == less_edge).then_some(*n))
                .collect::<HashSet<_>>();

            list = list
                .into_iter()
                .filter_map(|(n, mut edges)| {
                    if candidates.contains(&n) {
                        None
                    } else {
                        edges.retain(|target| !candidates.contains(target));
                        Some((n, edges))
                    }
                })
                .collect();
        }
        *graph.node_weight(list.first().unwrap().0).unwrap()
    }
}

pub mod part2 {
    use std::collections::HashMap;

    use grid::Grid;
    use petgraph::{graph::UnGraph, visit::EdgeRef};

    use crate::parse;

    fn convert_to_grid(graph: &UnGraph<usize, ()>) -> Grid<usize> {
        let mut grid_id = Grid::new(0, 0);

        let first = graph
            .node_indices()
            .min_by_key(|n| graph.edges(*n).count())
            .unwrap();
        let mut first_row = Vec::new();
        first_row.push(first);
        while let Some(next) = graph.node_indices().find(|next| {
            let current = first_row.last().unwrap();
            let curr_edges = graph.edges(*current);
            let next_edges = graph.edges(*next);

            !first_row.contains(next)
                && curr_edges.clone().any(|er| er.target() == *next)
                && (first_row.len() == 1 || curr_edges.count() == 3 && next_edges.count() <= 3)
        }) {
            first_row.push(next);
        }
        grid_id.push_row(first_row);

        while grid_id.iter().count() < graph.node_indices().count() {
            let curr_row = grid_id.iter_rows().next_back().unwrap().collect::<Vec<_>>();
            let mut next_row = Vec::new();
            let list = grid_id.iter().collect::<Vec<_>>();
            for curr_cell in curr_row.iter() {
                let curr_edges = graph
                    .edges(**curr_cell)
                    .map(|er| er.target())
                    .collect::<Vec<_>>();

                if let Some(next) = graph
                    .node_indices()
                    .find(|n| curr_edges.contains(n) && !list.contains(&n))
                {
                    next_row.push(next);
                }
            }
            grid_id.push_row(next_row.into_iter().collect::<Vec<_>>());
        }

        let rows = grid_id.rows();
        let cols = grid_id.cols();
        let mut grid = Grid::new(rows, cols);
        for row in 0..rows {
            for col in 0..cols {
                if let Some(id) = grid_id.get(row, col)
                    && let Some(value) = graph.node_weight(*id)
                    && let Some(cell) = grid.get_mut(row, col)
                {
                    *cell = *value
                }
            }
        }
        grid
    }

    fn _display_grid(grid: &Grid<usize>) {
        let rows = grid.rows();
        let cols = grid.cols();
        for row in 0..rows {
            for col in 0..cols {
                if let Some(cell) = grid.get(row, col) {
                    print!(" {cell:4}");
                } else {
                    print!("     ");
                }
            }
            println!();
        }
    }

    fn find_id(grid: &Grid<usize>, id: &usize) -> Option<(usize, usize)> {
        let rows = grid.rows();
        let cols = grid.cols();

        for row in 0..rows {
            for col in 0..cols {
                if let Some(value) = grid.get(row, col)
                    && value == id
                {
                    return Some((col, row));
                }
            }
        }
        None
    }

    fn find_transfrom(
        grid: &Grid<usize>,
        three_coords: &[(isize, isize); 3],
    ) -> Option<HashMap<(isize, isize), usize>> {
        for method in 0..=8 {
            let mut new_grid = grid.clone();

            match method {
                0 => {}
                1 => new_grid.transpose(),
                2 => new_grid.rotate_left(),
                3 => new_grid.rotate_right(),
                4 => new_grid.rotate_half(),
                5 => new_grid.flip_cols(),
                6 => new_grid.flip_rows(),
                7 => {
                    new_grid.rotate_right();
                    new_grid.flip_rows();
                }
                8 => {
                    new_grid.rotate_left();
                    new_grid.flip_rows();
                }
                _ => unreachable!(),
            }

            let (pos_1_x, pos_1_y) = find_id(&new_grid, &1).unwrap();
            let offset_x = three_coords[0].0 - pos_1_x as isize;
            let offset_y = three_coords[0].1 - pos_1_y as isize;
            let (pos_2_x, pos_2_y) = find_id(&new_grid, &2).unwrap();
            let (pos_3_x, pos_3_y) = find_id(&new_grid, &3).unwrap();
            let pos_2 = (pos_2_x as isize + offset_x, pos_2_y as isize + offset_y);
            let pos_3 = (pos_3_x as isize + offset_x, pos_3_y as isize + offset_y);
            if pos_2 == three_coords[1] && pos_3 == three_coords[2] {
                let mut map = HashMap::new();
                let rows = new_grid.rows();
                let cols = new_grid.cols();
                for row in 0..rows {
                    for col in 0..cols {
                        if let Some(val) = new_grid.get(row, col) {
                            map.insert((col as isize + offset_x, row as isize + offset_y), *val);
                        }
                    }
                }
                return Some(map);
            }
        }

        None
    }

    pub fn solve(
        file: String,
        target_id: usize,
        three_coords: &[(isize, isize); 3],
    ) -> Option<(isize, isize)> {
        let graph = parse(file);
        let grid = convert_to_grid(&graph);

        if let Some(map) = find_transfrom(&grid, three_coords) {
            map.iter().find_map(|(coord, val)| {
                if val == &target_id {
                    Some(*coord)
                } else {
                    None
                }
            })
        } else {
            None
        }
    }
}
