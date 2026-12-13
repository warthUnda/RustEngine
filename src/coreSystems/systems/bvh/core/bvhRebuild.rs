#![allow(non_snake_case)]

use crate::coreSystems::{
    model::Geometry::vec3,
    systems::bvh::core::bvhLibrary::{Aabb, BvhNode},
};

fn build_node<F>(
    active_records: &mut [usize],
    nodes: &mut Vec<BvhNode>,
    start: usize,
    end: usize,
    get_aabb: &F,
) -> u32
where
    F: Fn(usize) -> Aabb,
{
    let mut bounds = get_aabb(active_records[start]);
    let first_centroid = bounds.centroid();
    let mut c_min = first_centroid;
    let mut c_max = first_centroid;

    for &entity_id in &active_records[(start + 1)..end] {
        let aabb = get_aabb(entity_id);
        bounds = bounds.union(&aabb);
        let c = aabb.centroid();
        c_min = vec3::new(c_min.x.min(c.x), c_min.y.min(c.y), c_min.z.min(c.z));
        c_max = vec3::new(c_max.x.max(c.x), c_max.y.max(c.y), c_max.z.max(c.z));
    }

    let count = end - start;
    let node_idx = nodes.len() as u32;
    if count <= 2 {
        nodes.push(BvhNode {
            aabb: bounds,
            left: 0,
            right: 0,
            first: start as u32,
            count: count as u32,
        });
        return node_idx;
    }

    let extent = c_max.sub(c_min);
    let axis = if extent.x >= extent.y && extent.x >= extent.z {
        0
    } else if extent.y >= extent.z {
        1
    } else {
        2
    };

    let axis_coord = |c: vec3| match axis {
        0 => c.x,
        1 => c.y,
        _ => c.z,
    };

    let split_pos = (axis_coord(c_min) + axis_coord(c_max)) * 0.5;
    let mut mid = start;
    for i in start..end {
        let c = get_aabb(active_records[i]).centroid();
        if axis_coord(c) < split_pos {
            active_records.swap(i, mid);
            mid += 1;
        }
    }

    if mid == start || mid == end {
        mid = start + count / 2;
        active_records[start..end].select_nth_unstable_by(mid - start, |&a, &b| {
            let ca = axis_coord(get_aabb(a).centroid());
            let cb = axis_coord(get_aabb(b).centroid());
            ca.total_cmp(&cb)
        });
    }

    nodes.push(BvhNode {
        aabb: bounds,
        left: 0,
        right: 0,
        first: 0,
        count: 0,
    });

    let left = build_node(active_records, nodes, start, mid, get_aabb);
    let right = build_node(active_records, nodes, mid, end, get_aabb);
    nodes[node_idx as usize].left = left;
    nodes[node_idx as usize].right = right;
    node_idx
}

/// Rebuilds a flat BVH node array from `active_records` using the provided bounds lookup.
///
/// Loosely coupled: operates purely on record IDs, output `BvhNode`s, and a caller-supplied
/// `Aabb` lookup closure without touching `BvhState`, `ecsStorage`, or global locks.
pub(crate) fn rebuild_nodes<F>(
    active_records: &mut [usize],
    nodes: &mut Vec<BvhNode>,
    get_aabb: F,
) where
    F: Fn(usize) -> Aabb,
{
    nodes.clear();
    if active_records.is_empty() {
        return;
    }

    let len = active_records.len();
    build_node(active_records, nodes, 0, len, &get_aabb);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rebuild_nodes_handles_empty_input() {
        let mut records: Vec<usize> = Vec::new();
        let mut nodes: Vec<BvhNode> = Vec::new();

        rebuild_nodes(&mut records, &mut nodes, |_| Aabb {
            min: vec3::default(),
            max: vec3::default(),
        });

        assert!(nodes.is_empty());
    }

    #[test]
    fn rebuild_nodes_builds_hierarchy_and_unions_root_bounds() {
        let boxes = [
            Aabb {
                min: vec3::new(-5.0, -1.0, -1.0),
                max: vec3::new(-3.0, 1.0, 1.0),
            },
            Aabb {
                min: vec3::new(-1.0, -1.0, -1.0),
                max: vec3::new(1.0, 1.0, 1.0),
            },
            Aabb {
                min: vec3::new(3.0, -1.0, -1.0),
                max: vec3::new(5.0, 1.0, 1.0),
            },
            Aabb {
                min: vec3::new(7.0, -1.0, -1.0),
                max: vec3::new(9.0, 1.0, 1.0),
            },
        ];

        let mut records = vec![0, 1, 2, 3];
        let mut nodes = Vec::new();
        rebuild_nodes(&mut records, &mut nodes, |id| boxes[id]);

        assert!(nodes.len() >= 3);
        let root = nodes[0];
        assert_eq!(root.count, 0);
        assert!((root.aabb.min.x - (-5.0)).abs() < 1e-5);
        assert!((root.aabb.max.x - 9.0).abs() < 1e-5);

        // Verify every leaf covers a valid slice and total leaf item count matches input.
        let mut leaf_items = 0_usize;
        for node in &nodes {
            if node.count > 0 {
                leaf_items += node.count as usize;
                assert!(node.count <= 2);
            }
        }
        assert_eq!(leaf_items, records.len());
    }
}
