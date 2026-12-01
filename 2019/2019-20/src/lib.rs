use std::collections::HashMap;

use grid::Grid;
use petgraph::algo::dijkstra;
use petgraph::graph::{NodeIndex, UnGraph};

#[derive(Debug, Default, PartialEq, Clone)]
pub enum Cell {
    #[default]
    Empty,
    Path,
    Wall,
    Gate(String),
    Label(char),
}

pub fn parse(file: String) -> Grid<Cell> {
    let rows = file.lines().count();
    let cols = file.lines().next().unwrap().len();

    let mut map = HashMap::new();
    file.lines().enumerate().for_each(|(y, line)| {
        line.chars().enumerate().for_each(|(x, char)| {
            let cell = match char {
                '#' => Cell::Wall,
                '.' => Cell::Path,
                ' ' => Cell::Empty,
                c => Cell::Label(c),
            };
            map.insert((x, y), cell);
        })
    });

    let mut grid = Grid::new(rows, cols);
    for y in 0..rows {
        for x in 0..cols {
            for [la, lb, p] in [
                [(x, y), (x + 1, y), (x + 2, y)], // label label wrap AB.
                [(x + 1, y), (x + 2, y), (x, y)], // .AB A  .
                [(x, y), (x, y + 1), (x, y + 2)], //     B  A
                [(x, y + 1), (x, y + 2), (x, y)], //     .  B
            ] {
                if let Some(label_a) = map.get(&la)
                    && let Some(label_b) = map.get(&lb)
                    && let Some(path) = map.get(&p)
                    && let Cell::Label(ca) = label_a
                    && let Cell::Label(cb) = label_b
                    && *path == Cell::Path
                {
                    let gate = grid.get_mut(p.1, p.0).unwrap();
                    *gate = Cell::Gate(format!("{ca}{cb}"));
                }
            }
        }
    }
    for y in 0..rows {
        for x in 0..cols {
            let gcell = grid.get_mut(y, x).unwrap();
            let mcell = map.get(&(x, y)).unwrap();

            if matches!(mcell, Cell::Empty | Cell::Path | Cell::Wall) && *gcell == Cell::Empty {
                *gcell = mcell.clone();
            }
        }
    }
    grid
}

#[allow(clippy::type_complexity)]
pub fn get_graph(
    map: &Grid<Cell>,
) -> (
    UnGraph<(usize, usize, Cell), usize>,
    HashMap<(usize, usize), NodeIndex>,
) {
    let mut big_graph = UnGraph::new_undirected();
    let mut big_nodes = HashMap::new();
    let mut graph = UnGraph::new_undirected();
    let mut nodes = HashMap::new();

    let rows = map.rows();
    let cols = map.cols();

    for y in 0..rows {
        for x in 0..cols {
            if let Some(cell) = map.get(y, x) {
                if matches!(cell, Cell::Empty | Cell::Wall) {
                    continue;
                }
                if let Cell::Gate(_string) = cell {
                    big_nodes.insert((x, y), big_graph.add_node((x, y, cell.clone())));
                    nodes.insert((x, y), graph.add_node((x, y, cell.clone())));
                } else if cell == &Cell::Path {
                    big_nodes.insert((x, y), big_graph.add_node((x, y, cell.clone())));
                }
            }
        }
    }
    for y in 0..rows {
        for x in 0..cols {
            if let Some(node) = big_nodes.get(&(x, y))
                && let Some((_, _, cell)) = big_graph.node_weight(*node)
                && matches!(cell, Cell::Gate(_) | Cell::Path)
            {
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let nx = (x as isize + dx) as usize;
                    let ny = (y as isize + dy) as usize;
                    if let Some(next_node) = big_nodes.get(&(nx, ny))
                        && let Some((_, _, next_cell)) = big_graph.node_weight(*next_node)
                        && matches!(next_cell, Cell::Gate(_) | Cell::Path)
                        && big_graph.edges_connecting(*node, *next_node).count() == 0
                    {
                        big_graph.add_edge(*node, *next_node, 1);
                    }
                }
            }
        }
    }

    for ((x, y), id) in big_nodes.iter() {
        if let Some((_, _, cell)) = big_graph.node_weight(*id)
            && matches!(cell, Cell::Gate(_))
        {
            let src_node = nodes.get(&(*x, *y)).unwrap();
            let adjacents = dijkstra(&big_graph, *id, None, |_| 1);
            for (next_node, cost) in adjacents {
                if let Some((nx, ny, next_cell)) = big_graph.node_weight(next_node)
                    && matches!(next_cell, Cell::Gate(_))
                    && next_node != *src_node
                {
                    let target_node = nodes.get(&(*nx, *ny)).unwrap();
                    if graph.edges_connecting(*src_node, *target_node).count() == 0 {
                        graph.add_edge(*src_node, *target_node, cost);
                    }
                }
            }
        }
    }

    (graph, nodes)
}

pub fn _display(map: &Grid<Cell>) {
    let rows = map.rows();
    let cols = map.cols();

    for row in 0..rows {
        for col in 0..cols {
            let cell = map.get(row, col);
            print!(
                "{}",
                match cell {
                    Some(&Cell::Empty) => " ",
                    Some(&Cell::Path) => ".",
                    Some(&Cell::Gate(_)) => "_",
                    Some(&Cell::Wall) => "#",
                    _ => "?",
                }
            );
        }
        println!();
    }
}

pub mod part1 {
    use std::{
        cmp::Reverse,
        collections::{BinaryHeap, HashMap},
    };

    use petgraph::algo::dijkstra;

    use crate::{Cell, get_graph, parse};

    pub fn solve(file: String) -> usize {
        let map = parse(file);
        let (graph, nodes) = get_graph(&map);

        let ((_,_),start_node) =  nodes.iter().find(|(_,node)| {
            matches!(graph.node_weight(**node), Some((_,_,Cell::Gate(name))) if name == "AA" )
        }).unwrap();
        let ((_,_),end_node) =  nodes.iter().find(|(_,node)| {
            matches!(graph.node_weight(**node), Some((_,_,Cell::Gate(name))) if name == "ZZ" )
        }).unwrap();

        let mut best = HashMap::new();
        let mut heap = BinaryHeap::new();

        best.insert(*start_node, 0_usize);
        heap.push((Reverse(0_usize), *start_node));

        while let Some((Reverse(cost), node)) = heap.pop() {
            if let Some(best_cost) = best.get(&node)
                && *best_cost < cost
            {
                continue;
            }
            best.insert(node, cost);

            if &node == end_node {
                return cost;
            }

            let nexts = dijkstra(&graph, node, None, |e| *e.weight());
            for (next, add_cost) in nexts {
                if add_cost == 0 {
                    continue;
                }
                let (_, _, gate) = graph.node_weight(next).unwrap();
                if let Cell::Gate(name) = gate {
                    // find the same label of gate
                    if let Some((_,warp_node)) = nodes.iter()
                    .find(|(_,node)| **node != next
                        && matches!(graph.node_weight(**node), Some((_,_, Cell::Gate(n))) if n == name
                    )) {
                        heap.push((Reverse(cost + add_cost + 1), *warp_node));
                    } else {
                        heap.push((Reverse(cost + add_cost), next));
                    }
                }
            }
        }
        0
    }
}

pub mod part2 {
    use std::{
        cmp::Reverse,
        collections::{BinaryHeap, HashMap},
    };

    use petgraph::algo::dijkstra;

    use crate::{Cell, get_graph, parse};

    pub fn solve(file: String) -> usize {
        let map = parse(file);
        let rows = map.rows();
        let cols = map.cols();
        let (graph, nodes) = get_graph(&map);

        let ((_,_),start_node) =  nodes.iter().find(|(_,node)| {
            matches!(graph.node_weight(**node), Some((_,_,Cell::Gate(name))) if name == "AA" )
        }).unwrap();
        let ((_,_),end_node) =  nodes.iter().find(|(_,node)| {
            matches!(graph.node_weight(**node), Some((_,_,Cell::Gate(name))) if name == "ZZ" )
        }).unwrap();

        let mut best = HashMap::new();
        let mut heap = BinaryHeap::new();
        best.insert((*start_node, 0), 0_usize);
        heap.push((Reverse(0_usize), 0, *start_node));

        while let Some((Reverse(cost), floor, node)) = heap.pop() {
            if let Some(best_cost) = best.get(&(node, floor))
                && *best_cost < cost
            {
                continue;
            }
            best.insert((node, floor), cost);

            if &node == end_node && floor == 0 {
                return cost;
            }

            let max_level = graph.node_weights().count() / 2;
            let nexts = dijkstra(&graph, node, None, |e| *e.weight());
            for (next, add_cost) in nexts {
                if add_cost == 0 {
                    continue;
                }
                let (src_x, src_y, gate) = graph.node_weight(next).unwrap();
                if let Cell::Gate(name) = gate {
                    // find the same label of gate
                    if let Some(((_,_),warp_node)) = nodes.iter()
                    .find(|(_,node)| **node != next
                        && matches!(graph.node_weight(**node), Some((_,_, Cell::Gate(n))) if n == name
                    )) {
                        // outer edge go to lower floor
                        if *src_x == 2 || *src_y == 2 || *src_x == cols - 3 || *src_y == rows - 3 {
                            if floor > 0 {
                                heap.push((Reverse(cost + add_cost + 1), floor-1, *warp_node));
                            }
                        } else {
                            if floor < max_level {
                                heap.push((Reverse(cost + add_cost + 1), floor+1, *warp_node));
                            }
                        }
                    } else {
                        heap.push((Reverse(cost + add_cost), floor, next));
                    }
                }
            }
        }
        0
    }
}
