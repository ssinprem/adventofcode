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
    pub fn solve(_file: String) -> u64 {
        0
    }
}
