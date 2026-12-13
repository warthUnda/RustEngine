#![allow(non_snake_case, dead_code)]

use std::sync::{LazyLock, Mutex};

use crate::coreSystems::{
    model::{Geometry::vec3, verticeInfo},
    systems::ecs::{
        ecsConfigs::MAX_ENTITIES,
        ecsDataLayout::ecsLayout::{EcsBitfield, Position, Rotation, Size},
    },
};

/// Axis-aligned bounding box in world space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aabb {
    pub min: vec3,
    pub max: vec3,
}

impl Aabb {
    pub fn from_points(points: &[vec3]) -> Option<Self> {
        let (&first, rest) = points.split_first()?;
        let mut min = first;
        let mut max = first;
        for &p in rest {
            min = vec3::new(min.x.min(p.x), min.y.min(p.y), min.z.min(p.z));
            max = vec3::new(max.x.max(p.x), max.y.max(p.y), max.z.max(p.z));
        }
        Some(Self { min, max })
    }

    pub fn union(&self, other: &Self) -> Self {
        Self {
            min: vec3::new(
                self.min.x.min(other.min.x),
                self.min.y.min(other.min.y),
                self.min.z.min(other.min.z),
            ),
            max: vec3::new(
                self.max.x.max(other.max.x),
                self.max.y.max(other.max.y),
                self.max.z.max(other.max.z),
            ),
        }
    }

    pub fn centroid(&self) -> vec3 {
        vec3::new(
            (self.min.x + self.max.x) * 0.5,
            (self.min.y + self.max.y) * 0.5,
            (self.min.z + self.max.z) * 0.5,
        )
    }
}

/// Result returned by `raycast_aabb` and `raycast_triangle`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BvhHit {
    pub entity_id: usize,
    pub distance: f32,
    pub point: vec3,
    pub normal: vec3,
    pub triangle_index: Option<usize>,
}

#[derive(Debug, Clone)]
pub(crate) struct EntityBvhRecord {
    pub entity_id: usize,
    pub shape_id: u32,
    pub setting_bits: u32,
    pub offset: vec3,
    pub rot: Rotation,
    pub size: Size,
    pub aabb: Aabb,
    pub world_vertices: Vec<vec3>,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct BvhNode {
    pub aabb: Aabb,
    pub left: u32,
    pub right: u32,
    pub first: u32,
    pub count: u32,
}

pub(crate) struct BvhState {
    pub slots: Vec<Option<EntityBvhRecord>>,
    pub active_records: Vec<usize>,
    pub nodes: Vec<BvhNode>,
    pub last_changed_frame: u64,
    pub initialized: bool,
}

impl BvhState {
    fn new() -> Self {
        Self {
            slots: vec![None; MAX_ENTITIES],
            active_records: Vec::new(),
            nodes: Vec::new(),
            last_changed_frame: 0,
            initialized: false,
        }
    }

    #[cfg(test)]
    fn reset(&mut self) {
        self.slots.fill(None);
        self.active_records.clear();
        self.nodes.clear();
        self.last_changed_frame = 0;
        self.initialized = false;
    }
}

pub(crate) static BVH_STATE: LazyLock<Mutex<BvhState>> =
    LazyLock::new(|| Mutex::new(BvhState::new()));

fn rotate_euler(v: vec3, rot: Rotation) -> vec3 {
    if rot.pitch == 0.0 && rot.yaw == 0.0 && rot.roll == 0.0 {
        return v;
    }
    let (sp, cp) = rot.pitch.sin_cos();
    let v = vec3::new(v.x, v.y * cp - v.z * sp, v.y * sp + v.z * cp);
    let (sy, cy) = rot.yaw.sin_cos();
    let v = vec3::new(v.x * cy + v.z * sy, v.y, -v.x * sy + v.z * cy);
    let (sr, cr) = rot.roll.sin_cos();
    vec3::new(v.x * cr - v.y * sr, v.x * sr + v.y * cr, v.z)
}

fn is_finite_vec3(v: vec3) -> bool {
    v.x.is_finite() && v.y.is_finite() && v.z.is_finite()
}

fn extract_entity_params(
    bits: u32,
    pos: Position,
    rot: Rotation,
    size: Size,
) -> Option<(u32, vec3, Rotation, Size)> {
    if (bits & EcsBitfield::ACTIVE) == 0 {
        return None;
    }
    let shape_id = (bits & EcsBitfield::SHAPE_MASK) >> EcsBitfield::SHAPE_SHIFT;
    verticeInfo::getShape(shape_id)?;

    let offset = if (bits & EcsBitfield::POSITION) != 0 {
        vec3::new(pos.x, pos.y, pos.z)
    } else {
        vec3::default()
    };
    let rot = if (bits & EcsBitfield::ROTATION) != 0 {
        rot
    } else {
        Rotation::default()
    };
    let size = if (bits & EcsBitfield::SIZE) != 0 {
        size
    } else {
        Size::default()
    };
    Some((shape_id, offset, rot, size))
}

pub(crate) fn build_entity_record(
    entity_id: usize,
    bits: u32,
    pos: Position,
    rot: Rotation,
    size: Size,
) -> Option<EntityBvhRecord> {
    let (shape_id, offset, rot, size) = extract_entity_params(bits, pos, rot, size)?;
    let mesh = verticeInfo::getShape(shape_id)?;

    let world_vertices: Vec<vec3> = mesh
        .vertices
        .iter()
        .map(|&v| {
            let scaled = vec3::new(v.x * size.x, v.y * size.y, v.z * size.z);
            rotate_euler(scaled, rot).add(offset)
        })
        .collect();
    let aabb = Aabb::from_points(&world_vertices)?;

    Some(EntityBvhRecord {
        entity_id,
        shape_id,
        setting_bits: bits,
        offset,
        rot,
        size,
        aabb,
        world_vertices,
    })
}

pub(crate) fn record_matches_ecs(
    existing: Option<&EntityBvhRecord>,
    bits: u32,
    pos: Position,
    rot: Rotation,
    size: Size,
) -> bool {
    match (existing, extract_entity_params(bits, pos, rot, size)) {
        (None, None) => true,
        (Some(rec), Some((shape_id, offset, rot, size))) => {
            rec.setting_bits == bits
                && rec.shape_id == shape_id
                && rec.offset == offset
                && rec.rot == rot
                && rec.size == size
        }
        _ => false,
    }
}

fn prepare_ray(origin: vec3, direction: vec3, max_distance: f32) -> Option<(vec3, vec3)> {
    if !is_finite_vec3(origin)
        || !is_finite_vec3(direction)
        || !max_distance.is_finite()
        || max_distance <= 0.0
    {
        return None;
    }
    let len_sq = direction.dot(direction);
    if len_sq <= 1e-12 {
        return None;
    }
    let dir = direction.scale(1.0 / len_sq.sqrt());
    let inv_dir = vec3::new(1.0 / dir.x, 1.0 / dir.y, 1.0 / dir.z);
    Some((dir, inv_dir))
}

fn intersect_aabb_slab(origin: vec3, inv_dir: vec3, aabb: &Aabb, max_t: f32) -> Option<(f32, vec3)> {
    let mut tmin = 0.0_f32;
    let mut tmax = max_t;
    let mut hit_normal = vec3::default();

    let axes = [
        (origin.x, inv_dir.x, aabb.min.x, aabb.max.x, vec3::new(1.0, 0.0, 0.0)),
        (origin.y, inv_dir.y, aabb.min.y, aabb.max.y, vec3::new(0.0, 1.0, 0.0)),
        (origin.z, inv_dir.z, aabb.min.z, aabb.max.z, vec3::new(0.0, 0.0, 1.0)),
    ];

    for (o, inv, min_b, max_b, axis_vec) in axes {
        if !inv.is_finite() {
            if o < min_b || o > max_b {
                return None;
            }
            continue;
        }
        let t1 = (min_b - o) * inv;
        let t2 = (max_b - o) * inv;
        let (t_near, t_far, near_normal) = if t1 <= t2 {
            (t1, t2, axis_vec.scale(-1.0))
        } else {
            (t2, t1, axis_vec)
        };
        if t_near > tmin {
            tmin = t_near;
            hit_normal = near_normal;
        }
        tmax = tmax.min(t_far);
        if tmin > tmax {
            return None;
        }
    }

    Some((tmin, hit_normal))
}

fn intersect_triangle(
    origin: vec3,
    dir: vec3,
    a: vec3,
    b: vec3,
    c: vec3,
    max_t: f32,
) -> Option<(f32, vec3)> {
    const EPS: f32 = 1e-6;
    let edge1 = b.sub(a);
    let edge2 = c.sub(a);
    let h = dir.cross(edge2);
    let det = edge1.dot(h);
    if det.abs() < EPS {
        return None;
    }

    let inv_det = 1.0 / det;
    let s = origin.sub(a);
    let u = inv_det * s.dot(h);
    if !(0.0..=1.0).contains(&u) {
        return None;
    }

    let q = s.cross(edge1);
    let v = inv_det * dir.dot(q);
    if v < 0.0 || u + v > 1.0 {
        return None;
    }

    let t = inv_det * edge2.dot(q);
    if t < 0.0 || t > max_t {
        return None;
    }

    let mut normal = edge1.cross(edge2).normalize();
    if normal.dot(dir) > 0.0 {
        normal = normal.scale(-1.0);
    }
    Some((t, normal))
}

fn traverse_bvh(
    state: &BvhState,
    origin: vec3,
    inv_dir: vec3,
    best_t: &mut f32,
    mut on_leaf_entity: impl FnMut(&EntityBvhRecord, &mut f32),
) {
    if state.nodes.is_empty() || intersect_aabb_slab(origin, inv_dir, &state.nodes[0].aabb, *best_t).is_none() {
        return;
    }

    let mut stack = [0_u32; 64];
    let mut sp = 1_usize;
    stack[0] = 0;

    while sp > 0 {
        sp -= 1;
        let node = state.nodes[stack[sp] as usize];
        if node.count > 0 {
            let start = node.first as usize;
            let end = start + node.count as usize;
            for &entity_id in &state.active_records[start..end] {
                if let Some(record) = state.slots[entity_id].as_ref() {
                    on_leaf_entity(record, best_t);
                }
            }
            continue;
        }

        let left_hit = intersect_aabb_slab(origin, inv_dir, &state.nodes[node.left as usize].aabb, *best_t)
            .map(|(t, _)| t);
        let right_hit = intersect_aabb_slab(origin, inv_dir, &state.nodes[node.right as usize].aabb, *best_t)
            .map(|(t, _)| t);

        match (left_hit, right_hit) {
            (Some(tl), Some(tr)) => {
                // Push farther child first so the closer child is popped first.
                if tl <= tr {
                    stack[sp] = node.right;
                    stack[sp + 1] = node.left;
                } else {
                    stack[sp] = node.left;
                    stack[sp + 1] = node.right;
                }
                sp += 2;
            }
            (Some(_), None) => {
                stack[sp] = node.left;
                sp += 1;
            }
            (None, Some(_)) => {
                stack[sp] = node.right;
                sp += 1;
            }
            (None, None) => {}
        }
    }
}

/// Cheap broad-phase raycast against entity world-space bounding boxes (`Aabb`) in the BVH.
pub fn raycast_aabb(origin: vec3, direction: vec3, max_distance: f32) -> Option<BvhHit> {
    let (dir, inv_dir) = prepare_ray(origin, direction, max_distance)?;
    let state = BVH_STATE.lock().unwrap();
    let mut best_t = max_distance;
    let mut best_hit: Option<BvhHit> = None;

    traverse_bvh(&state, origin, inv_dir, &mut best_t, |record, limit| {
        if let Some((t, normal)) = intersect_aabb_slab(origin, inv_dir, &record.aabb, *limit)
            && t < *limit
        {
            *limit = t;
            best_hit = Some(BvhHit {
                entity_id: record.entity_id,
                distance: t,
                point: origin.add(dir.scale(t)),
                normal,
                triangle_index: None,
            });
        }
    });

    best_hit
}

/// Exact narrow-phase raycast against mesh triangles (`verticeInfo`) accelerated by the BVH.
pub fn raycast_triangle(origin: vec3, direction: vec3, max_distance: f32) -> Option<BvhHit> {
    let (dir, inv_dir) = prepare_ray(origin, direction, max_distance)?;
    let state = BVH_STATE.lock().unwrap();
    let mut best_t = max_distance;
    let mut best_hit: Option<BvhHit> = None;

    traverse_bvh(&state, origin, inv_dir, &mut best_t, |record, limit| {
        if intersect_aabb_slab(origin, inv_dir, &record.aabb, *limit).is_none() {
            return;
        }
        let Some(mesh) = verticeInfo::getShape(record.shape_id) else {
            return;
        };
        for (tri_idx, &[i0, i1, i2]) in mesh.indices.iter().enumerate() {
            let (Some(&va), Some(&vb), Some(&vc)) = (
                record.world_vertices.get(i0),
                record.world_vertices.get(i1),
                record.world_vertices.get(i2),
            ) else {
                continue;
            };
            if let Some((t, normal)) = intersect_triangle(origin, dir, va, vb, vc, *limit)
                && t < *limit
            {
                *limit = t;
                best_hit = Some(BvhHit {
                    entity_id: record.entity_id,
                    distance: t,
                    point: origin.add(dir.scale(t)),
                    normal,
                    triangle_index: Some(tri_idx),
                });
            }
        }
    });

    best_hit
}

/// Returns the number of active entities currently indexed in the BVH.
pub fn active_entity_count() -> usize {
    BVH_STATE.lock().unwrap().active_records.len()
}

/// Returns the number of BVH nodes in the current tree.
pub fn node_count() -> usize {
    BVH_STATE.lock().unwrap().nodes.len()
}

/// Returns the cached world-space bounding box of `entity_id` if present in the BVH.
pub fn entity_aabb(entity_id: usize) -> Option<Aabb> {
    BVH_STATE
        .lock()
        .unwrap()
        .slots
        .get(entity_id)
        .and_then(|slot| slot.as_ref().map(|rec| rec.aabb))
}

#[cfg(test)]
pub(crate) fn reset_for_tests() {
    BVH_STATE.lock().unwrap().reset();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coreSystems::{
        model::{
            changedInstances,
            verticeInfo::{SHAPE_CUBE, SHAPE_SPHERE, SHAPE_TRIANGLE},
        },
        systems::{
            bvh::bvhFlow::stepBvh,
            ecs::{
                ecsComponents::{orientationComponent, positionComponent, settingComponent},
                ecsStorage,
            },
        },
    };

    fn spawn_test_entity(id: usize, pos: Position, shape_id: u32) {
        positionComponent::add(id, pos);
        orientationComponent::add(id, Rotation::default());
        settingComponent::add_flag(id, EcsBitfield::ACTIVE | EcsBitfield::RENDERABLE);
        settingComponent::set_shape(id, shape_id);
    }

    fn cleanup_test_entity(id: usize) {
        positionComponent::remove(id);
        orientationComponent::remove(id);
        settingComponent::clear(id);
    }

    #[test]
    fn aabb_raycast_hits_corner_while_triangle_raycast_misses_triangle_mesh() {
        let _guard = ecsStorage::ECS_TEST_LOCK.lock().unwrap();
        changedInstances::reset_for_tests();
        reset_for_tests();

        // Triangle mesh vertices: (0,0.5,0), (-0.5,-0.5,0), (0.5,-0.5,0).
        // A ray through (-0.45, 0.45, z) passes through the unit AABB corner, not the triangle.
        let id = 160;
        spawn_test_entity(id, Position { x: 0.0, y: 0.0, z: -4.0 }, SHAPE_TRIANGLE);
        changedInstances::check_changed_parts();
        stepBvh();

        let origin = vec3::new(-0.45, 0.45, 0.0);
        let dir = vec3::new(0.0, 0.0, -1.0);

        let aabb_hit = raycast_aabb(origin, dir, 20.0).expect("AABB corner should hit");
        assert_eq!(aabb_hit.entity_id, id);
        assert_eq!(aabb_hit.triangle_index, None);
        assert!((aabb_hit.distance - 4.0).abs() < 1e-4);

        assert!(raycast_triangle(origin, dir, 20.0).is_none());

        // Center ray hits the triangle itself.
        let center_hit = raycast_triangle(vec3::new(0.0, 0.0, 0.0), dir, 20.0)
            .expect("center ray should hit triangle");
        assert_eq!(center_hit.entity_id, id);
        assert_eq!(center_hit.triangle_index, Some(0));
        assert!((center_hit.distance - 4.0).abs() < 1e-4);

        cleanup_test_entity(id);
        changedInstances::reset_for_tests();
        reset_for_tests();
    }

    #[test]
    fn raycast_picks_closest_of_multiple_entities_and_guards_invalid_rays() {
        let _guard = ecsStorage::ECS_TEST_LOCK.lock().unwrap();
        changedInstances::reset_for_tests();
        reset_for_tests();

        spawn_test_entity(161, Position { x: 0.0, y: 0.0, z: -8.0 }, SHAPE_CUBE);
        spawn_test_entity(162, Position { x: 0.0, y: 0.0, z: -3.0 }, SHAPE_SPHERE);
        spawn_test_entity(163, Position { x: 5.0, y: 0.0, z: -3.0 }, SHAPE_CUBE);
        spawn_test_entity(164, Position { x: -5.0, y: 0.0, z: -3.0 }, SHAPE_CUBE);
        changedInstances::check_changed_parts();
        stepBvh();

        assert_eq!(active_entity_count(), 4);
        assert!(node_count() >= 3);

        let hit = raycast_triangle(vec3::new(0.0, 0.0, 0.0), vec3::new(0.0, 0.0, -1.0), 50.0)
            .expect("near sphere should be hit first");
        assert_eq!(hit.entity_id, 162);
        assert!((hit.distance - 2.5).abs() < 0.05);

        assert!(raycast_aabb(vec3::default(), vec3::default(), 10.0).is_none());
        assert!(raycast_triangle(vec3::default(), vec3::new(0.0, 0.0, -1.0), -1.0).is_none());
        assert!(raycast_aabb(vec3::default(), vec3::new(f32::NAN, 0.0, -1.0), 10.0).is_none());

        for id in 161..=164 {
            cleanup_test_entity(id);
        }
        changedInstances::reset_for_tests();
        reset_for_tests();
    }

    #[test]
    fn sync_and_rebuild_updates_moved_rotated_and_removed_parts() {
        let _guard = ecsStorage::ECS_TEST_LOCK.lock().unwrap();
        changedInstances::reset_for_tests();
        reset_for_tests();

        let id = 165;
        spawn_test_entity(id, Position { x: 0.0, y: 0.0, z: -5.0 }, SHAPE_CUBE);
        changedInstances::check_changed_parts();
        stepBvh();

        // Rotate 45 deg around Z -> cube extent grows from 0.5 to ~0.707 in X/Y.
        orientationComponent::set(id, Rotation { pitch: 0.0, yaw: 0.0, roll: std::f32::consts::FRAC_PI_4 });
        positionComponent::set(id, Position { x: 4.0, y: 0.0, z: -5.0 });
        changedInstances::check_changed_parts();
        stepBvh();

        assert!(raycast_aabb(vec3::new(0.0, 0.0, 0.0), vec3::new(0.0, 0.0, -1.0), 20.0).is_none());
        let moved_hit = raycast_triangle(vec3::new(4.0, 0.0, 0.0), vec3::new(0.0, 0.0, -1.0), 20.0)
            .expect("moved cube should be hit at x=4");
        assert_eq!(moved_hit.entity_id, id);
        let aabb = entity_aabb(id).unwrap();
        assert!(aabb.max.x - 4.0 > 0.65);

        // Remove entity -> BVH removes it cleanly.
        cleanup_test_entity(id);
        changedInstances::check_changed_parts();
        stepBvh();
        assert_eq!(active_entity_count(), 0);
        assert!(raycast_aabb(vec3::new(4.0, 0.0, 0.0), vec3::new(0.0, 0.0, -1.0), 20.0).is_none());

        changedInstances::reset_for_tests();
        reset_for_tests();
    }
}
