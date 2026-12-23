# The `engine` crate

`crates/engine` holds the engine foundations shared by the games. This file covers these modules:

- `engine::anim`: animation playback, a transform rig, skinning and poses.
- `engine::collision`: collision structures and queries.
- `engine::physics`: bodies, the contact solver, springs, smoothing and character movement.
- `engine::player`: Sly's controller.
- `engine::camera`: the follow camera.
- `engine::gang`: the Sly 2 characters (Sly, Murray, Bentley), and `anim::xform` for Sly 2 rigs.
- `engine::world::sly2` and `anim::sly2`: Sly 2 worlds in the object model, Sly 2 clip playback and skinning.
- `engine::world::sly3`: Sly 3 worlds in the object model.

They are written from `specs/sly1/animation.md`, `collision.md`, `physics.md`, `transforms.md`, `geometry.md`
and `classes/`.

- `#![no_std]` with `alloc`, `#![forbid(unsafe_code)]`, no third-party crates. Builds for
  `aarch64-nintendo-switch-freestanding`.
- Depends on `formats`, which does the parsing: `formats::anim` for segments and `formats::collision` for solids,
  convex volumes and the material tables.
- Independent of the game's object model, which comes later. The modules take parsed data and plain node or body
  indices, and return transforms, matrices and hits.
- `engine::math` has the vector and 3 x 3 helpers (columns, as in `formats::geometry::Affine`). It also has `sqrt`
  and `sin_cos`, done in `f64` with plain IEEE operations, so PC and Switch give the same bits without a C maths
  library.

## Animation (`engine::anim`)

### Parsing (`formats::anim`)

| Item | What |
|---|---|
| `Segment::parse(data, body_offset, &OptionTable)` | One segment body: its channels, the three event lists, its options and its `SegmentSettings`. For a class-131 record the body offset is `record.offset + 6`. For a warp or exit animation, use `ObjectStream::owned_animations[i].body` |
| `Channel` | Target OID, flags, position, rotation, scale (`VectorCurve`), twist (`ScalarCurve`), and poses (`Vec<Option<ScalarCurve>>`, `None` = not animated). `is_root_motion()` checks bit 5 |
| `ScalarCurve` | `Hermite`, `Bezier` (weighted), `Linear`, `TwistBlend`, `PoseBlend`; keys are copied out of the file |
| `VectorCurve` | `Components { mask, base, curves }`, `Hermite`, `Blend` |
| `Event` | Type, frame (framed list only) and raw payload, read with `i16_at`, `u16_at` and `f32_at` |
| `SegmentSettings` | Repeat mode (178), auto-play (179), hands off (180), priority (181), base speed (182), difficulty speed (183, 184), real clock (189). Option 188, the duration, has no stream encoding; it comes from the record. A setting whose value has the wrong size (possible only with a custom option table) is reported as corrupt |
| `player_lookup_list(&Executable)`, `read_lookup_list(exe, va, count)` | A character's (flags, OID) lookup list, read by address after checking the executable's SHA-256 (animation.md 7) |

### Curves (`anim::curve`)

- `sample_scalar(&ScalarCurve, t)` and `sample_vector(&VectorCurve, t)` give the value and the rate (derivative
  per second). `eval_scalar` and `eval_vector` give the value only. Time `t` is in seconds.
- Blend placeholders and empty curves give `None`. In a per-component vector curve, a component without a curve
  keeps its base value.
- The rules follow animation.md 2 and 3:
  - segment search clamped to `0..=n-2`;
  - `Δ < 0.0001` holds `g_k`;
  - Hermite keys with outgoing kind 5 hold their value;
  - weighted Bezier keys use the exact 16-step bisection (`bezier_parameter`) and the `τ` and `Δ − τ` thresholds;
  - linear keys;
  - vector Hermite keys have no step rule.
- `euler_zyx([x, y, z])` gives the columns of `Rz · Ry · Rx`.

### Playback (`anim::playback`)

```rust
let mut fired = Vec::new();
let mut p = Playback::start(&seg, 1.0, &mut fired);          // fires the apply list
let status = p.advance(&seg, dt, &mut fired);                 // wraps, fires framed events in order of travel
let binding = Binding::resolve(&seg, |oid| lookup(oid));      // channel -> node (root-motion channel: None)
apply_segment(&seg, &binding, p.time, &mut rig);              // writes position, rotation, scale, twist, poses
let v = root_motion_velocity(&seg, p.time, p.speed());        // facing-frame velocity (animation.md 4.2)
p.retract(&seg, &mut fired);                                  // fires the retract list
```

- **Speed.** The effective speed is the caller's speed times the base speed (option 182) and the difficulty
  factor `clamp(g0 + g1·u + g2·u², min, max)` (options 183 and 184, `SegmentSettings::speed_scale(u)`).
  `Playback::start_with(seg, time, speed, u, fired)` takes the level's difficulty factor `u`; `start` and
  `start_at` use u = 0, and `Animator::difficulty` sets it for the animator's playbacks. A playback whose speed
  is below 0.0001 does not advance. `pause_for(seconds)` and `resume()` pause and restart it.
- **Repeat modes** (5.2). Once stops at the end and reports `reached_end`. Loop wraps and reports `wrapped`. Back
  and forth folds the time and reports `turned`. Manual never advances; use `seek`.
- **Framed events** fire when playback crosses them:
  - forward, events in `(old, new]`;
  - backward, events in `[new, old)`;
  - the start time itself is included right after an apply or a loop wrap, so frame-0 events fire on the first
    update that advances the time, not on the apply itself (animation.md 5.3); a step that does not move the time
    fires nothing.

  Each list is reported in the order of travel. A `FiredEvent { list, index }` refers to the segment's list.
- **Events that act on the playback.** `Playback::apply_event` handles:
  - 4: seek and set the speed;
  - 5: set the speed;
  - 11: freeze at the event's own time, speed 0, until something sets a speed;
  - 8: returns `EventEffect::Remove`.

  Event 7 is 4 gated on a message: the caller applies it with `apply_message_seek`. Event speeds are scaled like
  every speed of the playback. All other types are left to the systems they belong to.
- **Writing values.** `AnimTarget` is the trait that receives the written values. `Rig` implements it, and so can
  any object model. Rotations arrive as Euler angles; the target composes `Post · R · Pre` with
  `rotation_matrix(euler, pre, post)`.
- **Shared targets** (5.4). `Animator` holds several playbacks over a segment library slice the caller owns.
  `update(lib, dt, real_dt, target, events)` does the following:
  - advances each playback, on the real clock for option 189;
  - applies events 4, 5 and 8;
  - writes the playbacks in increasing (priority, start order), so the highest priority wins and, at equal priority,
    the newest wins.

  `play` and `remove` fire the apply and retract lists.
- **Blends** (section 6). `apply_blend(&[BlendMember { segment, binding, weight }], phase, scratch, target)`
  evaluates every member at the same phase and writes `Σ wᵢ · valueᵢ` of positions, Euler angles and twists.
- `jumps_on_wrap(channel, duration)` applies the 1 unit / 0.01 rad test of 5.2. The playback always snaps, so the
  test only matters once easing exists.

### Rig (`anim::rig`)

A flat hierarchy, parents first, that animations write into:

- `Rig { nodes, local, world, twist, pose_weights }`.
- `RigNode` holds the OID, the source record, the parent, the rest `LocalTransform` (position, rotation, scale),
  the pre- and post-rotation, an ancestor override (`BasisOverride`, extension bits 2 and 3), the rest twist and the
  pose-weight range.
- `Rig::from_stream(&stream, data, root)` makes one node per record of `root .. subtree_end`, so node `i` is record
  `root + i`. It reads the extensions' pre- and post-rotations, basis overrides, IK twists and initial pose weights.
  `node_of_record` and `find_oid` map back to nodes.
- `update_world(&base)` computes `W = W_parent · [R · diag(s), p]` and applies the overrides. `base` is the world
  transform of the root's parent.
- `reset_to_rest()` puts every local transform, twist and pose weight back to its rest value.
- **Pose-weight sets** (animation.md 8.3) belong to the object that carries them and drive its own mesh set.
  `from_stream` reads them (`Record::pose_weight_sets`).
  - `select_pose_set(node, name)` selects one by name, as for event 45 or option 116; `pose_set_event(ev)` decodes
    event 45. A name of −1 releases the weights.
  - `update_pose_sets(dt, rate)` eases the weights toward the selected set. The spec gives no easing law, so the
    linear rate is the caller's choice.

### Skinning and poses (`anim::skin`)

- `Skin::from_stream(&rig, &stream, mesh_record, &mesh_set)` resolves each bone OID to the object nearest to the
  mesh set's owner (`ObjectStream::find_nearest`, object-stream.md 7.4).
- `capture_bind(&world)` records `K_b = W_b⁻¹ · W_mesh`. Call it once the world has loaded.
- Each frame, `matrices(&world, &mut Vec<Affine>)` computes `S_b = W_mesh⁻¹ · W_b · K_b`, and
  `bone_matrices(&world, &mut Vec<BoneMatrix>)` gives the same as GPU rows.
- `SkinnedSubmesh::from_submesh(data, &submesh, pose_count)` holds, per strip entry and in the same order as
  `Submesh::append_gpu` writes the renderer's vertices:
  - the base position and normal;
  - a `SkinVertex { bones: [u8; 4], weights: [f32; 4] }`, with bones as indices into the mesh set's bone list;
  - sparse `PoseDelta`s per pose.
- `morph(weights)` applies the poses. `deform(matrices, weights)` is the CPU path: poses first, then
  `M = Σ wᵢ S_bᵢ`, `p' = M p`, `n' = normalise(M₃ₓ₃ n)`. Zero weights are skipped. Weights are not renormalised, and
  a vertex whose weights are all zero stays in place.

## Renderer interface for skinning

The renderer (`crates/render`) does not have this yet. This is what the engine needs from it.

**Per-vertex attributes.** Skinned meshes need two extra attributes in a second vertex stream, or appended to the
arena vertex, one per renderer vertex (strip entry), in `append_gpu` order:

- `bones`: `u8 x 4`, read as integers;
- `weights`: `f32 x 4`, or `unorm16 x 4` if precision allows.

`SkinnedSubmesh::influences` gives them. Meshes without bones need neither.

**Bone buffer, per frame.** One storage buffer of `BoneMatrix` records holds the bone matrices of every skinned
instance drawn in the frame:

- each record is 48 bytes, three `vec4` rows `[m00 m01 m02 tx]`, `[m10 m11 m12 ty]`, `[m20 m21 m22 tz]`;
- it is written by the CPU each frame into the frame slot's memory, like the instance records;
- it is bound once per frame, next to the instance buffer.

**Per-instance fields.** The instance record (`GpuInstance`) gets a `bone_base: u32`, the index of the instance's
first matrix in the bone buffer, and a skinned flag. Suggested API:

- `Renderer::set_bones(instance, &[BoneMatrix])` copies the instance's matrices for this frame; the renderer packs
  them and fills `bone_base`;
- or a frame-level `bones: &[BoneMatrix]` slice, with `set_bone_base(instance, base)`.

A Sly 1 mesh set has at most 255 bones; the player character uses a few dozen.

**Vertex shader, for skinned instances:**

```
w = weights; if (w == 0) { M = identity } else { M = Σ_{i: w_i ≠ 0} w_i · bones[bone_base + idx_i] }
p' = M · (p, 1); n' = normalize(mat3(M) · n)
```

Then the instance's own affine transform and the view projection apply as now. The skinned position is in the mesh
owner's local space, so the instance transform is the owner's world transform. Weights must not be renormalised.
The all-zero case must leave the vertex in place.

**Poses (morph targets).** Few meshes have them: the face and mouth poses of characters. Two options:

- The CPU writes morphed positions and normals (`SkinnedSubmesh::morph`) into a per-instance dynamic vertex range
  each frame they change. Simplest; the GPU then skins as above.
- Later, if profiles ask for it: a per-mesh delta buffer (entry, Δp, Δn per pose) and per-instance pose weights,
  applied in the vertex shader before skinning.

**Culling.** A skinned instance's bounding sphere must cover its animated extent. The renderer can take a sphere
per instance from the engine, for example the owner's sphere grown by the largest bone offset, instead of the
mesh's rest sphere.

## Collision (`engine::collision`)

### Parsing (`formats::collision`)

| Item | What |
|---|---|
| `Solid::parse(data, record.offset + 6)` | Physics flags (`is_fixed`), `CollisionMesh` and `CollisionTree`, mass, inertia, centre of mass, camera-fade groups and node map, hit-group count, camera mesh and tree, and the offset of the placed part. `camera_collision()` picks the mesh the camera uses |
| `CollisionMesh` | Radius, positions, triangles (corners, radius, centre, edge range) and edges (ends, other triangle); `corners(t)`, `triangle_edges(t)` |
| `TriMesh::tree_floor`, `CollisionWorld::tree_ground_probe` | The floor below a point by the collision tree's one-sided rule (a missing negative child is solid): steps of 8 down, refined to 0.01, with the deciding surface's normal. For floors whose stored outline does not cover the point: v_apt's arrival (1586, −5000) has its floor at 45.78, which no ray finds. The gang uses it while moving down where no stored surface is below the centre (also lifting it at most 8 onto that floor from a lower surface the capsule's snap found) |
| `CollisionMesh::with_polygons()` | Each surface covered by its polygon (sly1 collision.md 1.2): the convex hull, in the plane of its three corners, of the corners and the ends of every edge naming it, stored under it or under the surface on its other side (`edge_ends`, `surface_polygon`), as a fan appended after the stored surfaces. `Shape::from_solid` uses it for Sly 1; the camera's Sly 2 / Sly 3 collision world too. The test vector is world 1's surface 1275, the pentagon 1183, 1184, 1187, 1190, 1191; 4,017 of world 1's 10,207 surfaces are larger than their triangle |
| `ConvexVolume::parse(data, offset)` | Planes `n · x = d` and nodes. `ObjectStream::volumes` lists the offsets of every volume, exit, camera-zone and flash-volume shape |
| `material_of(data, &options, &table)` | Option 128 (default 0) |
| `MaterialTables::from_executable(&exe)` | The 13-entry friction and elasticity tables, read by address after checking the executable's SHA-256 |

### Structures

- `TriMesh::new(&mesh, &tree)` builds one collision mesh in its owner's local space:
  - triangles with unit normals and plane offsets;
  - a bounding-volume hierarchy over the triangles (binned surface-area splits, leaves of 4);
  - the stored edges and the collision tree.
- `Shape { main, camera }` is a solid's collision mesh and its camera mesh, when it has a non-empty one.
- `CollisionWorld` places shapes as bodies and keeps a bounding-volume hierarchy over the bodies' world boxes:
  - `add_shape` and `add_body(shape, transform, material, user, fixed)`, then `rebuild()`;
  - `set_transform` refits the hierarchy; for several bodies, call `set_transform_deferred` on each, then `refit()`
    once;
  - `set_enabled` turns a body on or off.
- `CollisionWorld::from_world(&world, &table)` builds a whole world:
  - every placed solid in the hierarchy (solid and conveyor layouts, outside stock templates), proxy clones
    included (`ObjectStream::placements_where`);
  - each at its world transform, with its material;
  - one shape per source record, shared by its clones;
  - solids with empty meshes left out.

  Body `user` is the object-stream record.

### Large trees

`TriMesh` keeps its tree as `formats::collision::WideCollisionTree`, with 32-bit indices (12 bytes a node instead of
6), because Sly 3 has level objects with 75,558 to 103,211 nodes.

- `TriMesh::new` converts a 16-bit `CollisionTree` losslessly.
- `TriMesh::new_wide` takes a wide tree; `WideCollisionTree::validate` checks it the way `CollisionTree::read` does.
- `tree_segment` reports node indices as `u32`.

### Queries

`QueryFilter { two_sided, camera, ignore, player, through, volumes }`:

- **Contact is "inside the solid"** (collision.md 2 and 7). The collision tree describes a solid volume:
  `TriMesh::point_inside(p)` and `CollisionWorld::point_inside(p, &filter)` walk it. Overlaps have no one-sided
  test:
  - a centre inside the solid is in contact with the nearest surface, at any distance, and is pushed out along
    that surface's normal by r plus the distance;
  - otherwise every triangle within r counts, from either side.
- Ray casts and sweeps report surfaces met from the open side by default, so a body inside a solid is not stopped
  on its way out, and the overlaps push it out. `two_sided` makes them report back faces too.
- `camera` switches to the camera meshes.

| Query | Result |
|---|---|
| `ray_cast(origin, dir, max_distance, &filter)` | `RayHit`: distance, point, normal, body, triangle, material, front |
| `segment_blocked(from, to, &filter)` | Line of sight; stops at the first hit |
| `sphere_sweep(center, r, delta, &filter)` | `SweepHit`: fraction, contact point, normal (surface to shape), body, triangle, material. Analytic test on faces, edges and corners |
| `capsule_sweep(a, b, r, delta, &filter)` | `SweepHit`. The segment-to-triangle distance is convex in the fraction: golden-section search for the closest approach, then bisection for the first contact. The returned fraction is just before contact (2⁻²⁴) |
| `sphere_overlaps(center, r, &filter, &mut out)` | Every `Overlap` (push-out normal, depth, point) |
| `ground_probe(point, max_drop, &filter)` | `GroundHit` straight down: distance, point, normal, material, body, `is_ground` (normal z > 0.7, collision.md 7) |
| `ground_probe_sphere(center, r, max_drop, &filter)` | The same with a downward sphere sweep |
| `point_in_convex(&volume, local_point)` | The tree walk of collision.md 5 |
| `PlacedVolume::contains(world_point)`, `world_volumes(&world)` | The same for volumes placed in the world |
| `Materials::new(tables)`: `friction(i, j)`, `elasticity(i, j)` | `(a_i + a_j) / (w_i + w_j)`; friction at least 0, elasticity clamped to 0..1 |
| `TriMesh::ledges()` | Stored edges between a floor-like (z > 0.7) and a wall-like (z < 0.55) surface, with the outward horizontal direction (collision.md 1.1) |
| `TriMesh::tree_segment(a, b, eps, visit)` | The collision-tree nodes a segment reaches. Parsed trees have every child after its parent and one parent per node (`formats` rejects anything else; true on all 46 worlds), and the walk also stops after as many visits as there are nodes: positive child for the side the normal points to, negative for behind. For the camera-fade groups (collision.md 4). `tree_ray_cast` uses it for a ray cast |
| `TriMesh::edge_is_convex(t, edge)` | The convexity test of collision.md 1 |

Body transforms are taken as rigid (transforms.md 5). Queries move into body space with the inverse transform,
and distances carry over unchanged.

**Edges in sweeps.** Sweeps test the three edges and corners of every candidate triangle, not only the stored
edges. Stored edges skip concave edges and do not always end at the owning triangle's corners (T-junctions), so
using only them could let a sphere through a narrow gap. They are used for ledges.

### Performance

`cargo run --release -p engine --example collision_bench -- <disc.iso> [world]`, one thread, desktop CPU in WSL,
Paris, France: 404 bodies, 160 shapes, 13,327 triangles placed. The world builds in 5 ms.

| Query | Per ms |
|---|---:|
| Ray from near the ground, 1,000 units (48 % hit) | about 4,800 |
| Ray, 10,000 units | about 4,800 |
| Ground probe, 200 units down | about 5,300 |
| Ray from the top of the level to the bottom | about 5,000 |
| Line of sight, 1,000 units | about 6,300 |
| Sphere sweep, radius 30, 100 units | about 5,400 |
| Capsule sweep, radius 30, height 120, 100 units | about 420 |
| World mesh only: hierarchy ray / collision-tree ray, 1,000 units | about 9,500 / 7,300 |

The Switch's Cortex-A57 is several times slower than a desktop core. Even so, a frame's worth of queries, a few
hundred rays and sweeps, stays well under a millisecond. Capsule sweeps are the slow path; use spheres for the
frequent tests. Switch numbers come with the end-of-project hardware pass.

The collision tree works as a culling structure: ray casts through it agree with the hierarchy on 3,997 of 4,000
random rays in The Hideout and 4,000 of 4,000 in Paris. The differences come from the plane tolerance at grazing
edges. The tree has as many negative children as positive ones, and a node stores one triangle, so it costs more
per query than the hierarchy. The hierarchy is the query path. The tree is kept for the camera-fade groups, which
are defined on its nodes.

## Physics (`engine::physics`)

Written from physics.md, clock-and-loop.md, collision.md and options-by-class.md 2.2 and 2.7. It is independent of
the object model:

- the caller owns the `CollisionWorld` with the scenery and the bodies' collision entries;
- it creates bodies here, sets their forces, water fraction and goals;
- it calls `PhysicsWorld::step(&mut cw, &materials, &mut rng, dt)` once per frame with the game step (after
  animation playback, clock-and-loop.md 4).

### Bodies (`physics::body`)

`BodyDesc` holds the settings of a body:

| Field | Meaning |
|---|---|
| `motion` | `Dynamic`, or `Kinematic` (moved by the caller, infinite mass) |
| `mass`, `inertia`, `center_of_mass` | Solid layout rows 4 to 6, option 127 |
| `gravity` | `[0, 0, −1500]` by default (`WORLD_GRAVITY`); option 129 sets a vector, option 138 zero |
| `gravity_ratio` | Option 711 |
| `terminal` | `Option<TerminalFall>` |
| `material` | Option 128 |
| `buoyancy`, `viscosity` | Options 134 and 135; defaults 0.5 and 1.0 |
| `interacts` | Option 130 clears it |
| `lock_translation`, `lock_rotation` | `AxisLock`, options 131 and 132 |
| `probes` | Contact spheres in local space |
| `collision` | The body's own entry in the collision world |

Presets and helpers:

- `player_desc(terminal)`: gravity −1750 × 1.3 = −2275, with terminal fall.
- `pickup_desc()`: gravity −2250.
- `probes_from_mesh(&collision_mesh, radius)`.
- `sphere_submerged_fraction(z, r, surface)`.

`Body`:

- holds the transform, velocity, angular velocity, accumulated `force` and `torque`, and the water state the
  caller sets from the water volumes: `submerged` (the fraction under water), `current` (the water's velocity),
  `water_normal` and `water_factors` (the water object's buoyancy and viscosity factors);
- `set_gravity_ratio(r)` scales gravity by new/old and mass and inertia by old/new;
- `apply_impulse` applies an impulse and wakes the body;
- `velocity_at` gives the velocity of the body's material at a point;
- `is_at_rest()` and `wake()`.

`TerminalFall::from_executable(&exe)` reads −750 and 5 at `0x263E78` and `0x263E7C` after the hash check. Below
`v_t = speed · √ratio` (−855.1 for the player) `drag` adds `5·(v_t − v_z)` to the frame's acceleration, on top of
gravity, so the fall settles at `settling_speed` = v_t + g/5 = −1310.1 (physics.md 2).

### The step (`physics::solver`)

`PhysicsWorld`:

- `add(body) -> BodyHandle`, `body`, `body_mut`, `set_enabled`;
- `move_kinematic(&mut cw, h, transform, dt)` derives a kinematic body's velocity and angular velocity and moves its
  collision entry;
- `contacts()` and `impacts()` give the step's results. The impacts are physics.md 3 step 6: each solid with a
  recorded impact reacts to it;
- `settings: SolverSettings` holds the spec thresholds (impacts above 5 units/s, penetration beyond 2 units
  pushed to 1 unit deep, restitution factor 0.9 to 1.1, 2 still frames) and the port's own tolerances (4 pivot
  iterations, 0.01 touch tolerance, probes shrunk by 3 for the tunnelling sweep, rest speeds 0.01 units/s and
  0.001 rad/s). `SolverSettings::sly2()` has Sly 2's rest rule;
- the `Rng` trait injects the restitution factors; `SplitMix64` is a ready-made generator. The same seed gives the
  same bits.

One step follows physics.md 3.2:

1. **Contacts at the start-of-frame positions.** Real touches only (no speculative contacts): each awake dynamic
   body's probes are tested with `CollisionWorld::sphere_overlaps`. Contacts against another physics body's entry
   involve both bodies; anything else is static; the body's own entry and bodies that don't interact are ignored.
2. **Integration** (physics.md 3.1). The frame's acceleration is taken once from the start-of-frame state: gravity,
   forces/mass, the terminal drag, and in water the buoyancy (`−buoyancy × f × g`, with an upright turn of
   `3 × buoyancy × f × θ`) and the viscosity, which pulls the velocity toward the current at `3 × viscosity × s_n`
   along the surface normal and `3 × viscosity × f` across it (angular: 0.75 × viscosity × f and 0.75 ×
   viscosity), each rate capped at 1/dt. Then `x ← x + v·dt + ½·a·dt²`, `v ← v + a·dt`; the orientation turns by
   the average angular velocity. The probes, shrunk by 3 units, are swept along the motion so fast bodies can't
   tunnel (the port's guard; a landing body still ends its frame embedded).
3. **Pivot pass** at the start contacts, moved with their bodies: an approaching contact's normal speed is removed
   (never pulled together), with friction limited to μ times the normal impulse; 4 iterations.
4. **Contacts again** at the moved positions. A falling body meets the ground here, embedded.
5. **Penetration.** If a contact of a body is deeper than 2 units, the body's contacts are pushed out by
   depth − 1 each (left 1 unit deep), split by inverse mass; contacts of one surface push once.
6. **Impacts.** If a contact of a body approaches faster than 5 units/s (measured after the integration and the
   pivot pass), every approaching contact of the body gets an impulse to a separation speed of `approach × e × k`,
   `k` drawn in [0.9, 1.1]: a change of approach × (1 + e·k). Friction applies; each is recorded as an `Impact`.
7. **Rest.** Below the rest speeds the velocities snap to zero; after 2 consecutive still frames the body rests and
   is skipped until woken by `apply_impulse`, `wake`, `move_kinematic` nearby, or a solver impulse from a moving
   body. A resting object stays embedded 0 to 2 units, which keeps its contacts alive.

### Springs, smoothing and drives (`physics::spring`)

- `Spring { strength, damping }`: `a = k(d)·(goal − x) + c(d)·(v − v_goal)` (c negative damps), the damping
  factor capped at 1/dt (physics.md 4.2).
  - `Strength::Constant(k)`, or `Strength::Coefficients([c0, c1, c2])` meaning `c0/d + c1 + c2·d` of the
    distance (options 57 and 66).
  - `step_exact` integrates objects' springs as in 3.1; `step` is the camera's velocity-first form;
    `step_rotation` uses the rotation-vector error of `goal · Rᵀ` and turns by the average angular velocity.
- `SmoothParams { fast, slow, fast_time, max_speed_change }` and `Smoother` follow physics.md 4.3: speed F, then
  over the last `(F + S)·T/2` the constant deceleration to S, integrated exactly within a step and never past the
  target.
  - The three-value law has no memory: the speed comes from the remaining distance only.
  - The four-value form keeps the current speed and changes it by at most A·dt, moving with that constant
    acceleration.
  - `SmoothParams::position_option(r)` and `rotation_option(r)` give options 67 and 69: (1500·r, 0, 0.5, 4500·r)
    and (15·r, 0, 0.5, 45·r) from the records at 0x260EB0 and 0x260EC0; `with_rate_ratio` gives options 71 and 72;
    `POSE_WEIGHT_SMOOTHING` is (3, 1, 0.1).
- `DriveMode::from_code` for options 55, 61, 73 and 74; `look_at_from_code` for option 76 (3 is "smooth, never
  lock"); `default_for(free_solid)` (smooth for a free solid, else follow). `Drive::step(&mut state, x, &Goal, dt)`
  and `step_rotation` implement the table of physics.md 4.4 with `Goal { position, velocity, time_left }`:
  - 0 none and 8 spring-locked: `None` (the drive does not move the object); 5 physics: `None` (left to the step);
  - 1 spring (exact integration toward the goal and its velocity);
  - 2 follow and 7 locked: the goal and its velocity;
  - 3 smooth: the goal's speed toward the object added to F and S, its sideways velocity kept; locks (7) on
    arrival; 9 never locks; 6 covers at least `distance × dt / (time left + dt)`;
  - 4 curve: a cubic Hermite from the current position and velocity to the goal's, timed to the match time, then
    the goal plus its velocity × the overshoot.

### Character movement (`physics::character`)

`move_and_slide(&cw, &filter, CharacterShape::{Sphere, Capsule}, position, delta, &SlideParams)` returns a
`SlideResult` with the position, the hits, the ground under the shape (normal z > 0.7) and whether a step was
climbed. It works as follows:

- Collide and slide: sweep, stop at the skin distance, remove the motion into the surface, repeat up to
  `max_iterations` times.
- `step_up: Option<f32>`: up, across, then down onto ground.
- `snap_down: Option<f32>`: pull down to ground within reach.

The specs give no step height, snap distance or slope speed rules, so both are off unless the caller sets them.
`ground_below` is a downward sweep that keeps ground-like surfaces only.

### Physics tests

- **Unit tests** (`physics::*`):
  - physics.md 6: a crate falls 750 units at 1,500 units/s after 1 s at any frame rate; the player's fall follows
    z = −1137.5 t² to 0.3759 s (160.7 down at −855.1), then −1065.5 and 281.2 down at 0.5 s, −1290.1 and 891.4 down at
    1 s, −1310.0 at 2 s; at 60 frames/s z −916.0 and v −1294.1 after 61 frames; a pickup tossed at 500 units/s
    peaks at 55.6 after 0.222 s;
  - a landing frame ends embedded up to 2 units, the bounce ratio within e × [0.9, 1.1], a ball resting on its
    pivot has no impact, rest after exactly two still frames;
  - the push-out to 1 unit deep beyond 2 units, nothing at 1.5;
  - friction stopping distance; buoyancy (net −750 for the crate of physics.md 6) and viscosity toward the current,
    with the partly-under rate;
  - determinism: identical bits for one seed, different paths for another;
  - springs (exact and velocity-first, coefficients, damping cap), the three-value law (1500, 0, 0.5) from 1000
    arriving at 0.9167 s, no memory, the four-value rate limit, options 67, 69, 71/72, pose weights, every drive
    mode, gravity ratio, axis locks;
  - sliding, stepping and snapping on a step mesh; the Sly 2 fall, bounce and rest rule.
- **Disc test:** the terminal constants read from the executable (−750, 5), and a modified executable is refused.

## Player (`engine::player`)

Sly's controller, from player-moves.md, with physics.md 2, guards.md 4.3, interactables.md 5 and 7, and
animation.md 7. It is a self-contained module driven by an input state and the collision world.

### How the object model drives it

Each frame:

1. Build a `PlayerInput`:
   - `stick` (x right, y up), camera-relative through `camera_yaw`;
   - the buttons `jump`, `attack`, `action` (the context button), `duck`, `rush` and `power`, each a
     `Button { held, pressed }`.
2. Build a `PlayerWorld`:
   - the `CollisionWorld`, with the player's own solids disabled;
   - a `QueryFilter`;
   - the context `features`;
   - world-space `ledges`, from `world_ledges(&cw)`;
   - the `in_shadow` and `in_cover` flags.
3. Call `Player::update(dt, &input, &world) -> PlayerOutput`.
4. Place the player's object at `Player::position` (the feet) facing `Player::yaw`.
5. Play `PlayerOutput::anim`, an `AnimRequest`: one lookup-list OID, or two blended with a weight. Restart it when
   `restart_anim` is set. `PlayerAnimator` does this on a `Rig` from the player's subtree.
6. Act on `PlayerOutput::events`, and apply `PlayerOutput::time_scale` (slow motion and speed-up) to the game clock.

The context features are a list of `Feature { id, kind }`:

| Kind | Data |
|---|---|
| `Pipe` | `bottom`, `top` |
| `Rail` | `points` |
| `Rope` | `points` |
| `Perch` | `position` (the perch points the context button lands on) |
| `Hook` | `position` |
| `HidingPlace` | `position` |
| `Water` | `surface`, extent |

Other calls:

- `damage(kind, &mut out)` for hazards and attacks, with `DamageKind` from option 609.
- `respawn(position, yaw)` after `RespawnRequested`.
- `hiding(in_cover).hidden_from(player, guard, reward_mask)` for the guards.md 4.3 rules.
- Fields to set: `vitals` (charms 0 to 2, lives), `reward_mask`, `selected_power`.

### Constants (`player::consts`)

`PlayerConstants::SPEC` holds the spec's values. `PlayerConstants::from_executable(&exe)` reads every [X] constant
after the hash check. The disc test checks that what it reads equals `SPEC`:

| Group | Values |
|---|---|
| Gravity | −1750 × 1.3 = −2275; fall drag below −750·√1.3, rate 5, settling at −1310.1 |
| Air steer | 455·√1.3; factors 0.7 after water, 0.6 after a ledge jump with no stick; rates (2.5, 3.5, 2.5) and in the take-off (60, 20, 10) at 0x263E58 |
| Jumps | the origin to 245 above the contact: 839.8 units/s standing (h = 90); swing 700·√1.3; water 900·√1.3; edge 800·√1.3 |
| Target and boosted jumps | `clamp(c0 + c1·v + c2·v², lo, hi)`: (682, 0.5, 0) and (682, 1, 0), at most 682 |
| Jump timers | take-off 0.15 s; steering decided by full stick within 0.07 s held 0.30 s; smash and dive after 0.35 s |
| Air control | facing follows the motion above 300; target search 10000 |
| Ground | leg 35 below the shape; ground from normal z 0.7; friction 1.5 (0x274B74), so 3412.5 units/s²; turn factor (1, −1, 0) at 0x274B30 |
| Origin | 90 above the ground contact (the standing shape 55 below it, the leg 35 more) [D]; `position` is the feet, `origin()` adds 90 |
| Ledges | the origin 37 out and 25 below the edge (0x2636F0), eased with (1000, 0, 0.25) |
| Turning | four-value smoothing of the heading error: (40, 0, 0.25, 200) standing (0x263740), (15, 0, 0.25, 100) running (0x263750), weighted by `clamp(−0.2 + 0.002·speed, 0, 1)` (0x263760), fast and slow × `clamp(0.2 + 0.8·u², 0, 1)` (0x263770) |
| Pipes and crush | climb speeds 66.0 + 299.3·u; a crush sets the velocity to (0, 0, −1000) (0x275040) |
| Sneaking and flattening | sneak cap 0.5; flatten smoothing 0.3 s; minimum sidestep 25 |
| Pipes | hands end 35, feet end 100, reverse 0.5, probe 50 |
| Rails | reverse −0.2 |
| Attacks | smash window 0.25 s; dive hover to frame 20, 1556.3 units/s to frame 100, damping 10; dive radii 300 and 500 |
| Deaths | backward-death turn (−1, 0.004, 0) |
| Rolling ball | radius 50, launch 850, launch threshold 150, roll 1000·u at rate 2.5·u, contacts 0.8 / 0.5, at least 0.25 s |
| Measured speeds [D] | run 38.3 and 638.4 weighted by the plant-to-lift intervals 131 and 7 frames; rush 550 for 1 s; flatten 120 and 135; barrel 72.6 and 416.7 |

### Tunables (`player::consts::Tunables`)

These are the values the specs leave open. They live in one place, and every one is a guess to check against the
game:

| Tunable | Default |
|---|---:|
| Stick dead zone | 0.15 |
| Stick response exponent | 1 |
| Capsule radius | 30 |
| Capsule height (between the sphere centres) | 100 |
| Ground probe below the leg (walking down slopes) | 2 |
| Hand height | 160 |
| Rail and rope speed | 300 |
| Catch radius (rails, ropes, perches) | 80 |
| Hook reach (added to the 15-unit catch radius) | 120 |
| Perch aim range | 800 |
| Flatten reach | 50 |
| Duck-walk speed | 150 |
| Hiding-place reach | 120 |
| Death time | 2.5 s |
| Hurt time | 0.6 s |
| Power-up duration | 10 s |
| Sweep duration | 40 frames |
| Swing push | 4 rad/s² |

### States (`player::controller::State`)

| State | Behaviour |
|---|---|
| `Ground` | Turn toward the stick; the wanted velocity `run_speed(u) × turn factor` along the facing, projected on the ground plane, reached at friction × \|g\|; the leg steps over 35 units; walking off an edge falls |
| `Air { target }` | Gravity and the fall drag integrated exactly, air steering toward the coast target, the boosted second press, landing, ceilings |
| `LedgeHang` | Held still on the hang position (no shimmy); the jump button does the ledge jump |
| `Pipe` | Climb with the stick within the hands and feet limits; reversing needs a 0.5 change; jump off (edge jump); duck to drop |
| `Rail` | Rails and ropes; reverse below −0.2; falls off the ends |
| `Perch` | Jump (aimed at the next perch); a standing sweep, which stays on the point [I]; step off |
| `Swing` | A pendulum on the hook, pushed by the stick; swing jump |
| `Flatten` | Sidestep along the wall, sneak-capped, 135 at full deflection, at least 25 |
| `Duck` | Duck walk while the button is held |
| `Hiding` | Walk in the barrel at 72.6 to 416.7 |
| `Sweep`, `Rush`, `Smash`, `Dive` | Attacks |
| `Ball` | Rolling-ball power-up |
| `Hurt` | Hit reaction |
| `Dead` | Death; raises `RespawnRequested` once |

In more detail:

- **Run speed.** The two locomotion segments are blended with weights 1 − u and u, each speed weighted by its left
  foot's plant-to-lift interval (131 and 7 frames): 38.3 at u = 0, 68.7 at 0.5, 638.4 at 1. Sneaking (`in_shadow`
  and flattened) caps u at 0.5.
- **Jumps.** `start_jump(kind)` sets `vz = max(vz, rule)` for the ground, swing, water, edge, target and boosted
  rules.
  - A jump with the stick toward a perch within range is aimed at it: the horizontal speed is set so the jump comes
    down on the point, and it lands there (`Perch`).
  - The second press is the boosted jump: once per jump, at any time after take-off, not in an aimed jump or an
    attack, and not when the base point moved by `v·0.1 + ½·g·0.1²` would hit something.
  - `SteerMode`: a jump is short-steered when the stick does not reach full deflection within 0.07 s, leaves it
    within 0.30 s, or the jump button is released during the take-off; otherwise it coasts (keeps its momentum).
    The air-steer acceleration is `rate_f × (c_forward − s)` along the motion and `rate_side × c_side` across it.
  - Attack after 0.35 s in the air smashes (no speed of its own). The power button with the dive power-up after
    0.35 s dives: a 0.333 s hover, then 1556.3 units/s down until frame 100, then gravity.
- **Context button.**
  - On the ground: a hiding place within reach, then a pipe, then flattening against a wall ahead.
  - In the air: hooks, perch points, rails and ropes, then pipes.
  - Ledges are grabbed automatically while falling, inside the 60 × 70 box around the hands, from the wall's open
    side and facing the wall.
- **Attacks.**
  - Attack on the ground is a sweep (moving or standing); rush is its own button (550 for 1 s).
  - The smash landing raises `SmashLanded` with its 0.25 s window; the dive landing raises `DiveLanded` with its 300
    and 500 radii.
- **Damage.**
  - With a charm left every kind uses one and flashes the player for 2 s; water and pits then put the player back
    (`RespawnRequested` after the reaction). Crushing gives a knock-back.
  - Otherwise a life is lost, giving `Dead`, then `RespawnRequested`; −1 lives is `GameOver`. Moving backward
    faster than 250 gives the backward death, turned away from the motion by `clamp(−1 + 0.004·speed, 0, 1)`.
  - Entering a `Water` feature is water damage.
- **Power-ups.** The reward-mask bits are checked: dive 0x0012, rolling ball 0x0004, slow motion 0x1008, mine
  0x0040, speed-up 0x0080, decoy 0x0200, stun 0x8000.
  - Slow motion and speed-up set `time_scale` (0.25, and 1.5 at full strength).
  - Decoy and mine raise `SpawnPowerObject`.
  - The rolling ball launches at 850 (along the motion from 150, else the facing) and lasts while the button is
    held, at least 0.25 s.
  - Stun raises `PowerUsed`.
- **Animations.** `AnimOids` maps the states to lookup-list OIDs (player-moves.md 8.2):
  - run 130/131, jumps 140, 141, 142, 144, 145, hang 139, swing 344, pipe 155/156, rail 283 to 285, flatten
    159/165, duck 170, barrel 181/182, sweeps 243/251, rush 261, smash 263, dive 440, ball 282;
  - reactions with a charm by kind 233, 227, 228, 229, 230, 231, 233 (then 226 or 232); deaths 236, backward 234,
    water 235, crush 238, pit 237;
  - idle is the run blend at u = 0 (325 is the idle state machine, not a segment).

### Player tests

- **Unit tests** (`player::tests`):
  - the standing jump: 839.8 units/s, apex 155 at 0.3691 s, landing at 0.7383 s; with h = 0 (to test the fall
    drag): 1055.8, apex 245 at 0.4641 s, landing at 0.9293 s (0.9282 s without the drag), and at 60 frames/s;
  - the turn: 3.33 rad/s after the first frame of a 90° turn from rest, about 0.18 s in all;
  - the swing jump: apex 140.0 at 0.3508 s;
  - run speeds at u = 0, 0.25, 0.5, 0.75, 0.9 and 1, and the steady state at full deflection;
  - the rush: 550 units in 1 s;
  - the boosted second press (once per jump, 182 and 682 vectors, refused just before landing) and the smash;
  - coast and short steering;
  - ledge grab, hang position, no shimmy, ledge jump;
  - pipes (limits and reversal), rails (reversal), aimed perch landing, hooks;
  - flatten (and its hidden rule), duck, hiding places;
  - damage, charms (water uses one), flashing, death, backward death, respawn;
  - power-up bits, time scale, decoy, the dive's hover and plunge, the rolling ball's launch and hold;
  - animation choices.
- **Disc tests** (`tests/player_disc.rs`):
  - every [X] constant read from the executable equals the spec, and a modified executable is refused;
  - root-motion speeds: 38.3, 638.4, rush 550, barrel 72.6 and 416.7, flatten two at 120 and four at 135;
  - Sly spawned in Paris: settles on the ground, runs 1.5 s (about 445 units), and jumps and lands, with the
    animation driver writing finite transforms on the player's rig every frame.

## Camera (`engine::camera`)

The follow camera of camera.md. `FollowCamera` is the camera itself and is independent of the object model;
`CameraSystem` puts it behind the game's camera seam (`game::systems::CameraSystem`).

### Constants (`camera::consts`)

`CameraConstants::SPEC` holds the spec's values. `from_executable(&exe)` reads the [X] ones after the hash check,
and the disc test checks that what it reads equals `SPEC`.

- **Default framing** (0x275980):
  - distance −450;
  - offset coefficients (0, 1, 0), (0, 1, 0) and (125, 1, 0), unlimited;
  - focus at screen (0, −0.1);
  - adjust, follow and lock-on factors 1;
  - focus scale (1, 1, 1).

  The block's layout: the distance; coefficient vectors at +16, +32 and +48; (min, max) pairs from +64; the screen
  position at +88; the factors at +96; the focus scale at +112.
- **Springs and smoothing:**
  - eye spring (15, −8) (0x261920), over-damped: 88.6 % of a step after 1 s;
  - focus offset springs (8, −6) toward a move's focus point, (5, −3.5) back to zero, −10 decay when clamped;
    look-ahead spring (5, −3.5) toward 100 ahead [R];
  - base height smoothing (1000, 10, 1.0) (0x269BC0), lock (0.5, 0, 0.5) (0x275A58), follow (4, 0, 0.25)
    (0x275A80), recentre (2.5, 0, 0.35, 15) (0x275A90), field of view (0.5, 0, 0.1, 10) (0x2618B8), view clearing
    (2500, 0, 0.25) (0x261958).
- **Focus:** ground height kept 350 to 50 below the origin, base height 125 above it and kept 325 below to 75 above
  the origin; hook − 300; cut − 75.
- **Orbit:** 2.5 rad/s and 15 rad/s²; the stick factor (1, −2, −2) limited to (1, 2) (0x275A40, 0x275A50); the ramp
  after a manual orbit (0, 1, 0) (0x275A70); lock speeds 600 and 200 flattened; idle pan after 0.75 s still and 10 s
  without a manual orbit.
- **Look-around:** eye 70 above the anchor, −25 near and −150 far along the look axis (0x261C20, 0x261C10).
- **View clearing:** the record (250, 1500, 0) (0x26194C: sphere radius and extra speed), search box 250
  (0x261970), recheck 0.5 s, cut after 2 s; probes 50 sideways, 75 up, 50 down; aspect 1.2987 for the clearance
  radius.
- **Fade time:** 0.1 s.
- **Lens defaults:** field of view 1.0, near 100, far 20000, fog (500, 20000, 0.5).
- **Panels:** field of view 0.5, distance 400.

`CameraTunables` holds the values the spec leaves open. Every one is a guess to check against the game:

| Tunable | Default |
|---|---:|
| Look-around turn rate | 2 rad/s |
| Look-around pitch limit | ±1.2 |
| Distance that ends a manual framing | 400 |
| Conversation-view offset (forward, left, up) | (300, −150, 120) |
| Speaker head height for panels | 80 |

The focus clamps of camera.md 4.1 are measured from the player's origin, 90 above the ground contact
(`CameraConstants::origin_height`, player-moves.md 1.1). Standing, neither clamp acts.

- The follow factor eases to 0 while `Subject::follow_off` is set. `CameraSystem` sets it in the air and in the
  casual hiding kind; the world state does not carry the boost, hook, damage and sidestep states.
- On a cut, the nearest clear point around the origin comes from rays of 500 to the sample sphere of 0x261928
  (1, 5, 10, 12, 15, 12, 10, 5, 1 pans at tilts −90° to 90°, stored as floats). The framed eye is taken when the
  line from that point is clear, else the angle search around the focus.
- Option 884 is −1 none, 0 forced out, 1 forced in.

### Framing and zones (`camera::framing`, `camera::zone`)

- **Frames.** A `Frame` has an origin and forward, left and up axes (the camera basis of transforms.md 7). Each
  focus component is mapped by an `OffsetFn` (`clamp(c0 + c1·x + c2·x², min, max)`), then the eye steps the
  distance along forward. `Frame::reversed` gives reverse framing.
- **Cylindrical zones** (866) map (angle, radius, height) around the frame's up axis. Their angle follows the
  focus only beyond the slack angle (858).
- **Zone frames.** `ZoneFrame::Fixed` comes from the stored transform (path kind −1). `ZoneFrame::Path` is a
  polyline; the frame sits at the point closest to the focus, forward along the path.
- **`zones_from_stream`** reads every in-world camera zone: the transform, the convex volume, the path, and options
  851, 852, 854, 856 and 858 to 886 except 883 (853, 855 and 857 have no stream encoding, so the limits stay
  unlimited): pan times and strengths (873 to 876), cut on entry (877), field of view (878), no clearing (879),
  follow target, speed and limits (880 to 882), state override (884: 1 in, 2 out, 0 none) and the eye spring
  factors (885, 886). The zone's transform is applied to its path and fixed frame.
- **`select_zone`** picks the highest priority (870) among the zones containing the player (or forced in by 884).
  In the air, another zone takes over only with 871, and the current zone is kept rather than dropped.

### Fade groups (`camera::fade`)

- `fade_sources` lists every in-world solid with camera-fade groups and a node map: 83 on the disc, matching
  collision.md.
- `FadeSource::faded_meshes(transform, eye, focus)` pushes the segment through the solid's collision tree and
  collects the meshes of every reached node's group: the group's first entry and the following −1 entries.
- `FadeTracker` keeps each mesh faded for 0.1 s after it last blocked the view.

### The follow camera (`camera::follow`)

`FollowCamera::update(real_dt, &CameraInput, &Subject, &CameraScene) -> CameraFrame`:

- `CameraInput`: left and right sticks, the right-stick press, horizontal invert.
- `Subject`: the player's feet, velocity, facing, airborne; the ground contact height, a hook's height, a move's
  focus point, flattened, hidden, clamped, and a follow target's position.
- `CameraScene`: zones, the collision world, fade sources with their transforms, picture-panel speakers, letterbox.

It runs these steps (camera.md 4 to 7):

1. **Zone selection**; entering a zone with 877 cuts.
2. **Focus.** The ground height G (the contact's while standing, kept in the air, hook − 300, origin − 75 on a cut),
   clamped; the base point at the feet's x, y with its height eased toward G + 125; the look-ahead adjustment
   springing toward 100 ahead (none when hidden); the nose `B + adjust × 861`; the zone's focus scale in the zone
   frame; the focus offset (toward a move's focus point, back to zero, or decaying).
3. **Follow factor** eases toward the zone's (smoothing (4, 0, 0.25)).
4. **Manual orbit.** Target speed `x·|x|·2.5`, with the speed changing by at most 15 rad/s². It switches to manual
   framing until the player moves 400 units on.
5. **Automatic orbit** (manual framing only): −(sideways speed / distance), capped at 2.5, × follow factor ×
   `clamp(1 − 2y − 2y², 1, 2)` × `clamp(t, 0, 1)` since the last manual orbit. The sideways motion is the velocity
   or the motion toward the follow target (880 to 882), across the view or along it (872).
6. **Recentre** on the right-stick press: toward the player's facing, with the recentre smoothing.
7. **Framing.** The eye is kept in cylindrical form (θ, ρ, z) around the focus.
   - In a zone (unless in manual framing and the zone allows manual): the framed eye in the zone frame (reversed
     when allowed and the player faces against it) gives ρ and z; θ eases toward the framed angle with
     (0.5·L·w, 0, 0.5), L = min(1, speed / 600 (200 flattened)) × 863, raised to the pan ramps (868 with
     873/874, 869 with 875/876), w = c²·(3 − |c|) on a path (1 on a fixed frame, 3 hidden).
   - Otherwise ρ and z from the zone's or default framing at the orbit heading (450 and 125 by default).
8. **Eye spring** on ρ and z: `v ← (1 − 8·s₈₈₆·dt)·v + 15·s₈₈₅·(target − x)·dt`, then `x ← x + v·dt`.
9. **View clearing** (unless 879):
   - the squish: the camera meshes within 250 of the previous eye give planes; each asks for a velocity along its
     normal of at least the speed the smoothing (2500, 0, 0.25) gives from its distance to the clearance radius
     `tan(fov/2)·√(1.2987² + 1)·near + 1` (90.5 by default); the smallest non-negative combination of the normals
     that satisfies them (coordinate ascent on the weights) is added, capped at the eye's speed + 1500;
   - the cut when blocked: from 0.5 s after the zone became active, five probe points around the player (origin,
     ±50 sideways, 75 up, 50 down) are tested against the matching points on the near-clip plane; after 2 s with
     none clear the camera cuts to the framed eye if its line is clear, else the smallest clear turn around the focus
     in 16° steps, else the longest clear line; then out of surfaces within the clearance radius.
10. **Near-clip push:** `eye = F + e·(|e| + near)/|e|`; `raw_eye` keeps the position before it (the near-plane
    centre).
11. **Aiming.** The view is aimed so the focus appears at the framing's screen position, (0, −0.1) by default.
12. **Fades** along the eye–focus segment; picture panels; letterbox; the field of view eased toward the zone's
    (878) or the lens's.

**Modes.** `set_mode` cuts on a change of mode:

| Mode | View |
|---|---|
| `Follow` | the steps above |
| `Look { yaw, pitch, zoom }` | eye 70 above the anchor, −25 to −150 along the look axis; the left stick turns the view |
| `Animation { placement }` | a camera placement's world transform: forward, left and up columns |
| `Aligned { anchor, offset }` | the conversation view and scripted alignments |
| `Manual { yaw, pitch }` | a free camera |

`cut_to(eye, target)` snaps the camera to a new place.

**`CameraFrame`** holds:

- eye, target and up;
- field of view, near, far, fog and fog colour;
- the focus;
- the faded meshes (`FadedMesh { record, mesh }`);
- the letterbox flag;
- `panels: [Option<PanelView>; 2]`. Each panel looks at the speaker's head from the panel distance in front of
  it, with the panel field of view, screen position and light;
- whether this frame was a cut;
- the active zone's record.

It also gives:

- `view_matrix()`: column-major, right-handed Y-up; game space is converted with (x, z, −y) as in transforms.md 7.1;
- `projection(aspect, zero_to_one)`: depth 0..1 for deko3d, −1..1 for OpenGL;
- `project(point, aspect)`: normalised device coordinates.

### Behind the game seam (`camera::system::CameraSystem`)

It implements `game::systems::CameraSystem`:

- **`configure(world)`:**
  - lens and fog from world options 529 to 535;
  - the zones and fade sources from `world.level`;
  - a camera collision world built from the level's solids where they were placed, with the player's own solids
    disabled.
- **`update(world, input, real_dt)`:**
  - follows `world.player_target()`, with velocity, airborne state, the base point's height (the ground) and the
    hiding mode (flattened: focus point 50 above the origin; barrel: hidden) from `world.shared.player`;
  - recentres on `Buttons::RSTICK`;
  - while a dialogue holds the controls (`shared.dialogue` with `controls_locked`), switches to the conversation
    view at the dialogue object's transform;
  - takes the picture-panel speakers from `shared.panels` and the letterbox from `shared.screen.letterbox`;
  - returns the `CameraView`.
- **`cut(eye, target)`** snaps the camera.
- **`frame()`** gives the whole last `CameraFrame` (fades, panels, letterbox, fog).
- **`set_mode(Mode::Animation { .. })`** is for cutscene placements (animation events 12 and 13 enable and disable
  one).

**Requests to the game side (done):**

1. Pass `frame().faded` and `frame().panels` to the renderer. The seam's `update` returns only `CameraView`, so a
   trait method or a downcast is needed.
2. Call `set_mode` from events 12 and 13 with the placement's world transform each frame.
3. Moving solids are not in the camera's collision world yet: share the physics system's collision world when it
   exists (`CollisionQueries::collision_world`).

### Sly 2 and Sly 3 (`camera::sly2`)

The same `CameraSystem` runs the Sly 2 and Sly 3 cameras. `configure` sees a Sly 2 or Sly 3 world (a marked
parameter) and reads that game's zones and lens instead of Sly 1's stream; a camera system made after `Game::new`
(the Sly 3 session) configures on its first frame. Both sessions already make `CameraSystem::new(SPEC, ..)` for the
gang, so they get the spec camera without changes.

- **Zones**: Sly 2's class 15 and Sly 3's class 14. The volume is the zone's collision mesh and tree
  (`TreeVolume`): from node 0, the negative child behind a surface's plane and the positive one in front; behind a
  node with no negative child is inside. `CameraZone::tree` (a marked field) is used instead of the convex volume
  when set. A Sly 2 zone's attached curve is its path.
- **Framing**: Sly 2's options 176 to 214 fill the Sly 1 `Framing` (the module documentation lists each). The
  priority is option 200 + 2. Option 214 (−1 by position, 0 off, 1 on) is read again every frame, since scripts
  switch zones. Option 194 (tilt limits) is kept in `SlyZoneExtras`.
- **Sly 3** (options-by-class.md 2.1): 203 to 224 are Sly 2's 176 to 197 (205 the distance, 206 / 208 / 210 the
  offset quadratics, 207 / 209 / 211 their limits), 225 the priority base (Sly 2's 200), 228 to 233 the first two
  return triples (Sly 2's 198 / 203 / 204 and 199 / 205 / 206), 240 to 245 Sly 2's 207 to 212 (`sly3_to_sly2`). The
  other two return triples (234 to 239) are not used. There is no switching-mode option: Sly 3 zones follow the
  player's position. A zone's nested curve (classes 9 to 13) is its path (`curve_points`).
- **Volumes**: normals are outward, (p1 − p0) × (p2 − p0) in stored order; the positive child is on the normal
  side, and a point is inside when the walk ends at a missing negative child.
- **Lens**: far clip 100,000; Sly 2's world options 161, 164 to 169 override it.
- **For vehicles and turrets**: a behaviour sets `World::shared.camera_follow` (a driven machine the camera follows
  instead of the player; its velocity comes from its motion) or `World::shared.camera_mount` (object, eye offset in
  its frame): the camera rides the mount looking along its forward axis, and returns to following when it is
  cleared. A cutscene placement still wins over a mount (priorities 10 and 9). `CameraSystem::set_target` and
  `set_mount` do the same for code that holds the system.
- **The view stack** (`camera::views`, camera.md 2; `ViewStack`, stepped in `CameraSystem` after the follow
  camera). The highest view above the follow view drives the shot, and a cutscene placement or a mount sets the
  floor:
  - camera objects (class 44, priority 10): one entering the world after load pushes its view; it looks at its
    target (1055) or along its axis with its field of view (1054), and cuts on leaving with 1059. Objects already in
    the world at load are not pushed [I]. The view lives exactly as long as the object is in the world (camera.md
    7.2.1): no timer, no end with its clip. A push of equal priority goes beneath, so among equal priorities the
    earliest pushed stays on top (timed moves included);
  - timed moves (10): `World::shared.camera_move` starts one when it changes; position, Euler angles and field of
    view blend by the four stored cubics (`MOVE_CURVES`);
  - the binocucom (8, not given by the spec): `World::shared.camera_binocucom` (focus, inverted). It follows section
    6's values: 150 above a character, 50 behind, near clip 49; limits ±10 / ±1 for characters and ±1 / ±1.5 around
    an object's heading; turning x·|x|·0.9 and y·|y|·0.8 × 1.3 × the field of view at 10 rad/s²; zoom (2 − u²)·y·|y|
    down to 1/7 of the field of view. Leaving it cuts to its last shot;
  - two-character framing (6): `World::shared.camera_pair`. The eye goes to the side of the pair's line nearer the
    current eye, farther and wider as they part (`PairTunables`; the spec gives no numbers);
  - visibility volumes (Sly 2 class 5, Sly 3 class 7; section 7.1): each frame the volumes holding the eye (up to
    32), the highest priority (Sly 2 option 175, Sly 3 option 202), then the most recent entry; its mask, else
    `0xFF`. This is `CameraSystem::visibility_mask()`, for the systems that activate and draw objects by their mask.
- **Not yet**: the `focal length` lens command (`views::fov_of_focal_length` is there for the script host).

- **Placements**: a player move of more than 1,500 in one frame (`TELEPORT`; `PlayerSystem::place`, warps) starts the
  camera again behind the player, as at the start.
- **Start and clearance**: a Sly 2 or Sly 3 camera starts, on the first frame with a player, behind it at the
  framing's distance and height as a cut (the view clearing and cut search then apply), whatever the session cut to.
  It clears the view against its own collision world (`camera::sly2::collision_world`: every solid with collision
  parts, each surface covered by its polygon, without the playable characters), since the gang's collision is not
  the physics system's.
- **Sly 3** (`specs/sly3/camera.md`): the lens is on class-5 objects (172 field of view, 175 near, 176 far); the
  cutscene cameras are class 42 with options 1153 to 1158 standing for Sly 2's 1054 to 1059. `FollowConstants`
  reads the follow view's tilt limits, the stick lead and smoothing block and the binocucom block from both
  executables: the follow values are Sly 2's (the upper tilt limit is the float 1.5550884); of Sly 2's seven
  binocucom chunks, four (character limits, zoom, limit smoothing, turn scale) are Sly 3's first four, and Sly 3's
  last three differ. The view stack keeps the spec's binocucom values.
- **Binocucom on R3**: `gang::toggle_binocucom` (both sessions, on Sly's `Binocucom` event) sets
  `World::shared.camera_binocucom`; while it is on the sessions give the gang a still stick.

Disc test `tests/camera_sly23_disc.rs`:

- every Sly 2 and Sly 3 zone reads its volume, in every world;
- the zone records per row match `camera.md` 8; a zone in a placed package has one object per copy, so rows 8, 27
  and 32 have more zone objects (36, 40, 44) than records;
- zone 1524 matches the spec's vector; 555 of the 656 Sly 2 zone objects contain their own origin with the stored
  winding;
- visibility volumes and camera objects per row match `camera.md` 8 (30 and 182 in all);
- on row 2, the binocucom (near 49, 150 above the character), two-character framing and a timed move drive the
  camera through the world hooks;
- Sly 3 has 624 zones in 36 worlds (150 with a path) and 25 visibility volumes;
- 120-frame camera runs following a character are deterministic;
- `FollowConstants` match in both executables as above.

### Camera tests

- **Unit tests** (`camera::tests` and the module tests):
  - the settled default framing: focus 100 ahead and 125 above the ground, framed offset (−450, 0, 125), eye at
    focus + (−546.4, 0, 151.8) with near 100 and (−517.5, 0, 143.7) with near 70, the focus at screen y −0.1; the
    ground height kept in the air; the clearance radii 90.5 and 71.3;
  - the orbit: 0.25 rad/s after 1/60 s, 2.5 rad/s after 0.1667 s, x·|x| response, turning in the follow mode;
  - the eye spring: 88.6 after 1 s, within 1 % from frame 114, no overshoot; a zone with 885 = 0.5 is slower; in
    the camera a 100-unit move is followed without overshoot;
  - zone framing (with the near-clip push), path and cylindrical frames with slack, reverse framing, zone priority
    and air takeover;
  - view clearing: the eye keeps the clearance radius from a wall, and a camera behind a wall cuts back;
  - look-around offsets, cutscene placement, panels, letterbox, field-of-view easing;
  - fade groups through a tree, the fade timer;
  - projection.
- **Disc tests** (`tests/camera_disc.rs`):
  - the constants from the executable equal the spec's;
  - 442 camera zones on the disc, all read (209 with a path);
  - 83 fade sources;
  - Sly followed through a scripted run in Paris (idle, run, orbit, recentre, jump): the focus stays on screen in
    all 302 frames, and the eye stays within 2000 units of the focus;
  - `CameraSystem` behind the seam on the game's `World` for Paris: lens from the world options (1.1, 70, 60000), and
    the focus holds still without a player.

## Sly 2 characters (`engine::gang`)

Written from `specs/sly2/characters.md`, `gadgets.md`, `physics.md`, `clock-and-loop.md`, `camera.md` and
`animation.md`, with Sly 2 data from `formats-sly2`. The Sly 1 controller (`engine::player`) is unchanged.

### Modules

| Module | Contents |
|---|---|
| `gang` | `Who` (`Sly`, `Murray`, `Bentley`; `index()` 0, 1, 2 for the per-character arrays; `target_id()`), `Gang` |
| `gang::character` | `Character` (one state machine per character), `GangEvent`, `Shared`, `Combo`, the state numbers in `sly`, `murray`, `bentley` |
| `gang::consts` | `GangConstants` (`SPEC`, `from_executable` after the SHA-256 check), `spec` ([R] values), `GangTunables` |
| `gang::items` | `ItemTable` (43 records of eight `s32` at `0x2BCD00`), `Item`, `ButtonUse`, `Owned`, `Slots`, `Power`, `id` |
| `gang::health` | `Health` (40, difficulty scaling, 2 s flash), `Hit`, `Reaction`, the hit `kind` bits |
| `gang::throw` | `ThrowAim` (range, elevation `0.15 + 0.55 × far`, 29-step prediction, Long Toss), `Flight`, `turn_toward` |
| `gang::input` | `GangInput`, `button` bits, `PressBuffer` ("pressed within t", consumed by the action), `Target`, `TargetKind`, `GangWorld` |
| `anim::xform` | `XformRig`: Sly 2 transform lists with kinds, mirror pairs and two-bone chains |

### How the object model drives it

Each frame the object model fills a `GangWorld` and calls `Gang::update(dt, &input, &world)`. The `GangWorld` holds:

- the collision world, with the characters' own solids off;
- the nearby `Target`s: guards with their rank and "launched" flag, liftable or attackable objects, interactables;
- the job's difficulty help, and whether the safe house is the player.

The current player reads the pad and the others get an idle input. Each character sees the other two as `Target`s
(`TargetKind::Character`). The result is a list of `(Who, GangEvent)`: state changes, jumps and landings, punches
with their target, flop landings (with `inferno` when Raging Inferno Flop is owned), lifts and throws with the launch
velocity, crossbow swings with the high-clip weight, darts with their end point, gadgets summoned, triggered,
started, ended or refused (sound 46), and hits taken. Effects on other objects (damage to guards, bombs, the camera)
belong to the object model.

- Hits come in through `Character::hit(&consts, &hit, &world, &mut events)`.
- Scripts use `Character::hold(level)` (Murray's held state) and `Character::enter_timed()` (Bentley's 2 s state).
- `Gang::switch_to(who)` changes the player unless the character is absent, carried or thrown.
- When Murray lifts Bentley, Bentley rides 150 units above Murray. A throw launches him with the throw's velocity,
  and he becomes the player when he lands. If Murray lets go another way (a hit), Bentley drops off with
  `spec::BENTLEY_DROP` (400 back, 600 up).

The characters move with `physics::character::move_and_slide` (capsules) under gravity −2275 (−1750 × 1.3), and
fall after 0.1 s off the floor. Animation selection and root motion stay with the caller: `XformRig::root_velocity`
gives a clip's transform-1 velocity.

### States

- **Sly** (`sly::*`): stand 0, run 1 (R1), air 2, hook 3, damage 4, fight 5 (a guard within reach without R1),
  interact 7, sneak 10, pickpocket 11 (Circle behind a robbable guard), sneak-run 12, air attacks 13 and 14,
  throw aim 23, Stealth Slide 24. Ground choices in order: jump, fight stance, binocucom (R3), pickpocket, interact.
  Shadow Power moves at 0.75 of the run speed.
- **Murray** (`murray::*`): stand 0, run 1, air 2, Thunder Flop 3, lift 4, carry 5, held by a script 6, stance 9
  (a guard, object or Bentley ahead), walk 10, punch 11, charge 12, interact 13, damage 14, throw aim 15,
  Turnbuckle 21.
  - Punches: Square starts the first pair (clips 0, 1) and Triangle the second (2, 3), the first punch chosen by
    the target's side. The other punch of the pair is queued within 0.25 s, up to five punches. The stick steers
    with blend `0.5 + 0.5 × deflection`, and ends the combo after half the punch.
  - Circle grabs a launched guard within 300 horizontally and 100 to 500 above; Square within 400 and 0 to 600
    above juggles it (clip 4).
  - The flop: Square or Triangle in the air within 0.15 s, when he will not land within 0.1 s. A 0.2 s wind-up
    with no motion, then −500 down, steering toward `0.75 × 515 × stick` with gain 2.5.
  - Held by a script, the level drops by one after 1 s without a press.
- **Bentley** (`bentley::*`): stand 0, move 1, air 2, interact 3, damage 4, near 5, holding a gadget 6, walk 7,
  carried 8, throw aim 12, timed 14.
  - Square swings the crossbow at the attackable target nearest the point 175 ahead, within 1.5 rad of the heading
    (3.15 standing, turning to face it). The target's height from −50 to 50 blends the low and high clips.
  - R1 fires a dart along the screen centre from depth 10 to 40,000, stopping at the first solid. Darts last 4 s;
    reload 2 s.
  - Bombs (7, 9, 11, 13): a press summons and holds, releasing aims, Square or Cross throws, and the next press
    triggers a thrown 7 or 11.
  - Hover Pack, in the air only: 300 × stick across, −100 down, facing the motion above 200, 0.5 to 3 s, draining
    1 per second.

### Shared rules

- **Health**: 40 per character.
  - A change is scaled by `(1 − h)·1 + h·0.5` for help `h`, and halved again for a shrunk hitter.
  - A hit of the capacity or more is fatal unless it is a touch. The 2 s flash takes no damage.
  - The reaction by kind: Murray's knock-aside (1000, ±900, 950 in his frame), thrown (600 away, 800 up),
    knock-back along the hit's vector, crush (0, 0, −1000), stun, heal.
- **Gadgets**: slots L1, L2, R2 (bits 4, 1, 2 in the executable).
  - Only owned items with button use 2 or 1, owned by that character, go on a button.
  - A press within 0.15 s uses the item. It is refused when the state does not allow it or power is short. It is
    paid at once, except items that pay at their animation event or when thrown.
  - Hold items run while held: Thief Reflexes (time scale 0.25, 2 per second), Time Rush (1.35, 1 per second),
    Shadow Power (3 per second).
  - Power starts at 30, maximum 100, and drains in whole units.
- **Throw aim**: range and flight time ×1.5 and ×1.35 with Long Toss. The stick moves the distance (800 per second)
  and the heading (2 rad/s); the body turns at 3 rad/s. Square or Cross throws; Circle or Triangle cancels.

### Sly 2 transform rigs (`anim::xform`)

`XformRig::from_list(&formats_sly2::transforms::TransformList)` builds:

- the nodes: parent, kind, ID and loaded local matrix;
- the mirror pairs;
- the two-bone chains: upper, lower and end bones, effector, handle and target, with the lengths, bind bend and
  bend axis measured at load.

Methods:

- `reset()` returns to the loaded pose.
- `set_vector(i, v)` writes by kind: 1 translation, 6 rotation `Rz · Ry · Rx`, 12 the scale diagonal.
- `apply_clip(&clip, object, t)` evaluates a `formats_sly2::anim::Clip`'s channels for one object: vector channels
  by kind, scalar channels as chain swivels.
- `update(&root)` computes the world matrices, then the mirror pairs, then the chains.
- `chain_goal(k)` and `chain_effector(k)` expose the solve.

`formats-sly2` has its own posing (`formats_sly2::rig::Rig`) for its disc tests; the disc test here checks that the
two agree.

### Tunables (`gang::consts::GangTunables`)

Per-character arrays are `[Sly, Murray, Bentley]`.

| Field | Default | Note |
|---|---|---|
| `radius`, `height` | 30/90, 45/80, 35/60 | capsules |
| `turn_rate` | 12 rad/s | |
| `dead_zone` | 0.15 | |
| `reach` | 200 | targets for fight, stance, lift, interact, punches |
| `throw_range`, `throw_time` | 200 to 1500, 1.5 s | before Long Toss |
| `aim_speed` | 800 per second | |
| `flop_windup`, `hurt_time` | 0.2, 0.8 s | |
| `combo_clip_time` | 0.5 s | Sly 3 combo attack length (its clips' lengths are not given) |
| `fishing_range` | 200 | Sly 3: the Fishing Pole tip's distance ahead of Bentley |
| `rocket_factor` | 1.0 | Sly 3: Rocket Boots' factor on the ordinary movement (the speed is to be measured) |

The move clips' lengths are `consts::clip` (characters.md 9.1): Sly's pickpocket 1.0 s (clip 280), air attacks
0.6667 and 2.0 s (190, 191); Murray's punches 0.6667 × 4 and 0.9167 s, picking up 1.0 s (452), Thunder Flop 1.6667 s
(417), Berserker clips 440 to 443, Turnbuckle 0.6667 s (509); Bentley's swing blends 0.5 s, Size Destabilizer
0.3333 s (341), Adrenaline 0.1667 s (588).

Also `physics::SolverSettings::sly2()` (at rest below 5 units/s and 0.05 rad/s, after one still frame) and
`physics::body::SLY2_GRAVITY` (−1750).

### Stick input (`player::stick`)

`StickReader` reads a stick as the games do (sly1 player-moves.md 1.2; Sly 2 characters.md 12; Sly 3 characters.md
11): the platform's axes become PlayStation bytes, the stick wakes up when its bytes change or leave 96 … 160, a
self-calibrating range in four directions (starting at ±0.75) gives the raw deflection, u = clamp(2·(e − 0.35), 0,
1). Sly 1 and 2 give the direction normalised × u; Sly 3 gives (x, y) × u × |v| with a release fade of 0.2 a frame.
The Sly 1 player (`Player::stick_reader`) and the gang (`Gang::stick`, Sly 3's rule with a Sly 3 item table) use
it; `GangInput::deflection` carries u. The 0.15 dead-zone tunables are gone.

### Collision for the gang

The Sly 2 session's gang collision covers each surface with its polygon (`formats_sly2::collision::with_polygons`,
a marked hook). The Sly 2 layout is Sly 1's, so that function is `CollisionMesh::with_polygons`: the convex hull of
the corners and the edges naming the surface, stored under it or under the neighbouring surface. `formats_sly3`'s
still takes the edges stored under the surface only.

`formats-sly2` exposes Sly 2 collision parts as `formats::collision` meshes and trees (`Solid::collision`). The
hub disc test builds its `CollisionWorld` from them: one body per collision part of every in-world solid, at the
solid's world transform from `World::load_sly2`, without the characters and what they hold.

### Gaits and jumps (characters.md 1.1 and 1.2)

`consts::gait` holds the gaits measured on the nightclub hub as (root travel, length) per clip. Their speed is
`Gait::speed(u)` = `((1 − u)·d_slow + u·d_fast) / ((1 − u)·T_slow + u·T_fast)`:

| Character, state | Speed |
|---|---|
| Sly run (1) | 640 × 1.3 (0x2BF3D4) = 832 |
| Sly move (12, and the sneak 10) | 225 to 510 by the stick (Shadow Power: the weight × 0.75) |
| Murray run (1), walk (10), carrying (5) | 800; 225 to 510; 125 to 516.7 (800 with Atlas Strength and R1) |
| Bentley move (1), walk (7), timed (14) | 750; 165 to 510; 1,500 |
| Sly's combat dodge | 1,500 for 1/3 s |

**Jumps by kind:**

- 1, 7 and 15 bring the base point to 215 above the last floor (989.1 standing).
- 6, Sly's double jump (Cross in the air, once per jump), peaks 315 above the first jump's floor.
- 13, 14 and 9 bring the base point to 500, 250 and 1,200.
- 2, 3 and 18 launch at 700, 800 and 900.

Air steering aims at 515 × stick. Murray's flop is refused after jump kinds 0, 11, 15 and 16.

**Drops:**

- When Murray drops what he carries (a hit), it gets (−400, 0, 600) in his frame (`GangEvent::Dropped`).
- Bentley, when a toss ends without a throw (a hit or a cancel), flies at 400 along the direction from Murray to
  him (+X at the same spot) and 600 up, then becomes the player when he lands.

Adrenaline Burst is Bentley's state 14 for 2 s at 1,500, his heading following the stick (gadgets.md 5.1).

**Move items** (gadgets.md 5.1 and 5.2; the constants are in `GangConstants`):

- **Feral Pounce:** jump kind 14 with air-steering × 1.75. With the stick under 0.2 it adds a push of
  515 × 1.75.
- **Mega Jump:** jump kind 9, steering × 1.5, Sly at 0.75 of his size until he lands.
- **Paraglide:** in the glider's frame the forward speed eases to 300 to 800, the sink to −200 to −400 and the
  sideways speed to 0, all by the stick's forward part. The easings are (800, 0, 0.1) and (5000, 0, 0.1). The
  acceleration is capped at 8,000, and the easing never pulls downward. It turns at a rate blended from 5 (stick
  back) to 12 rad/s (stick forward) × s, with s = stick magnitude × sin(stick heading − body heading); headings run
  counter-clockwise, so a stick to the left turns Sly left (gadgets.md 5.4).
- **Combat Dodge:** circles the target at 1,500 with the radius eased toward 250 by (500, 0, 0.5). The side comes
  from the stick, else the last side. It ends with the clip, the velocity halved. The target
  (`Character::dodge_target`) is chosen again every frame from all active guards with no distance limit: the lowest
  d − c·(500 + 0.5·d), with c = clamp(0.5 − 0.5·k, 0, 1) and k the stick's deflection times the cosine between the
  stick and the direction from the guard to Sly (gadgets.md 5.4). With no guard the clip plays without circling.
- **Knockout Dive** (Sly state 9): a rush at the target at 720/s for 0.917 s.
- **Berserker Charge:** 700/s for 0.66 s, then the stop at 250/s for 1 s; a wall ends it.
- **Diablo Fire Slam** (Murray state 8): standing still for 0.8333 s (`spec::SLAM_TIME`: its own clip, key 507, is
  missing, so it plays the carried slam, clip 492). **Lightning Spin:** 1.0 s (clip 348, `spec::LIGHTNING_SPIN_TIME`).
- **Juggle strike** (Sly state 16, `Character::juggle_strike`): 1.1667 s (clip 196), or 1.3333 s with Silent
  Obliteration (clip 198) (`spec::JUGGLE_TIME`). With Silent Obliteration Sly homes in, the distance eased toward 200
  with (1000, 0, 0.5) at half the frame step.

`gadgets::blast_of(item)` gives a bomb's blast:

| Bomb | Radius | Filter | State code |
|---|---:|---:|---:|
| Trigger | 300 | 256 | −20 |
| Snooze | 300 | 524,288 | −60 |
| Reduction | 600 | 16,777,216 | −5 |
| Rage | 600 | 33,554,432 | −5 |

The two-bone chains follow animation.md 6. A degenerate bone gives angle 0 and the axis (1, 0, 0). Parallel bones
take the perpendicular axis built from u's smallest component (`anim::xform::perpendicular_axis`). Scale channels
(kind 12) keep the off-diagonal entries.

### Gadgets (`gang::gadgets`)

From specs/sly2/gadgets.md, with the assignment screen of safehouse-and-shop.md 6.

- **Effects.** `effect::of(item)` classifies every item:
  - `Held` (12, 25, 29, 40, 42);
  - `Pocket` (26, 37, 38, 41);
  - `ThrownTrigger` (7, 11);
  - `Summoned` (9, 13);
  - `Overlay` (15, 34, 35);
  - `Activation` (8, 14, 21, 23);
  - `Jump(kind)` (30: 14, 31: 9);
  - `Move` (10, 16, 19, 20, 22, 24, 33, 39);
  - `Passive` (17, 18, 27, 28, 32, 36).

  `effect::pay_at` is `Start`, `Event` (23, 14, 21, 15, 34, 35, 8) or `Throw` (pocket items). `effect::world` gives
  the activated items' `WorldEffect`: `Smoke { resume: 2 }`, `Freeze { duration: 6 }`, `Frighten`, `Shrink`.
- **Use rules in the characters.** A press within 0.15 s of a slot button:
  - triggers a thrown 7 or 11 that is out;
  - removes an applied overlay;
  - or else is refused (`ItemRefused { item, reason }`): `State` when the state forbids it, `Power` when power is
    below the cost, `Pool` when a pooled item has fewer than 2 free copies (`GangWorld::pools`).

  State limits: the dodge only in combat; Thief Reflexes and Time Rush exclude each other and the hurt state; the
  Hover Pack only in the air; Diablo Fire Slam only while carrying.

  An item that pays at its event waits in `Character::pending` until the animation calls
  `Character::activation_event` (or `GangTunables::activation_time` passes). Then it pays and raises
  `ItemActivated`, `Overlay { on }` and `World(effect)`.

  Pocket items aim with the throw aim and pay on the throw. With Juggernaut Throw (17) owned, a throw by Murray also
  raises `Explosive(id)`.
- **Passives in the characters.**
  - Paraglide (27): R1 in the air, at least 0.3 s after landing (`SpecialJump(19)`, a slow fall).
  - Atlas Strength (18): Murray jumps (`SpecialJump(15)`) and runs while carrying.
  - Long Toss (36): see the throw aim.
- **Special jumps and moves.**
  - Feral Pounce and Mega Jump raise `SpecialJump(14)` and `SpecialJump(9)`; the Hover Pack raises `SpecialJump(17)`.
  - The Combat Dodge is a sidestep (state 6).
  - Adrenaline Burst is Bentley's sprint.
  - Knockout Dive, Lightning Spin, Berserker Charge and Diablo Fire Slam raise `Move(item)`.

  The move times are the clip lengths of gadgets.md 5.3; the pounce's forward speed is the spec's 515 × 1.75.
- **Objects for the object model.**
  - `Carryable` is the carryable's state machine, states 0 to 5. Each change gives goal 109 + state. Contacts are
    ignored 0.25 s after state 0. The Alarm Clock and TOM are used on landing; the Trigger Bomb and the Health
    Extractor are kept out until triggered; a used object fades for 0.25 s, then returns to its pool.
  - `blast_rays()` gives the blast's 92 rays (11 rings), and `blast_push` its push: `(1 − u²) × 100`, up to 1000
    along the ray.
  - `Capture` is the Health Extractor's capture: velocity × 0.5 + 400 up, springs 15 and 2.5, scale
    `1.2 − (t/3)²`, done after 3 s, search radius 400, held pose within 100.
  - `tom_target` finds TOM's guard (height counted twice, 32 searched).
  - `take_medicine` gives 10 health and 20 power, and is refused when both are full.
- **The Select assignment screen.** `grid_from_executable(exe, who)` reads the grids (Sly 18 cells at 0x2C2DE8,
  Bentley 9 at 0x2C3028, Murray 8 at 0x2C3148). `Assignment::open`, `step(dir)` and `assign(slot)` work as follows:
  - the stick moves to the nearest owned cell within 750 along and 40 across, else within 200 across;
  - L1, L2 or R2 put the item on that slot;
  - the screen answers `Assigned`, `NotOwned` or `NotAssignable`.
- `GadgetConstants::from_executable` reads the [D] values of gadgets.md 7 and 8.
- **Drawing the gadget objects** (Sly 2, `game::sly2::attached`; see renderer.md, Attached objects). The renderer
  draws every object attached under a character at its world transform while it is in the world, active and visible.
  So the object model decides what shows:
  - a copy taken from a pool should leave the pool's group (the class-6 group directly under the character that
    holds the template), either attached to the carrier's hand while held, or at the world root once thrown;
  - a copy back in its pool (state 4 done) should be out of the world;
  - a placed Trigger Bomb shows its kind's blast group while landed (state 2), and blinks it for 1.87 s
    (`game::sly2::attached::BLINK_TIME`) while triggered (state 3); a copy kept in state 3 for that long before it
    detonates and returns shows the countdown (returned at once, it shows none).

  `gang::pool` does this on the world's objects: `take` moves a copy of the item's class (Trigger Bomb 7: class
  101; pocket items 26, 37, 38, 41: class 100) out of the character's pool group to his hands, in the world, with
  the item as its kind (option 1104), state 0; `release` puts it at the world root where a throw lands (`landing`,
  a ballistic stand-in at the start height), state 2; `return_copy` puts it back in the pool group, out of the world.
  Each copy's state is in `World::shared.gadget_copies` (a marked field), for the renderer and the blast volumes.
  The Sly 2 session calls them (a marked gang hook): on `Summoned` / `ItemStarted`, `Thrown` and `Triggered`. A
  triggered bomb stays placed in state 3 for its 1.87 s countdown (`pool::trigger`, `pool::step` each frame), then
  goes off (a blast notice on the copy) and returns to its pool; the 0.25 s fade is not shown yet.

### State parts and the hook swing (`gang::parts`, `Character::swing`)

- **Parts by state** (characters.md 9.3.1): `parts::update` puts Sly's canes and each character's throw marker in or
  out of the world each frame (the Sly 2 session calls it from `write_back`, a marked gang hook; the objects are found
  once and kept in `World::shared.gang_parts`). One cane at a time: 316 (with its hook 317) normally, 318 on a pipe
  (modes 2 and 11 are the pipe climb: state 8 after the 0.4167 s grip; never in ordinary jumps), the new one taking
  the old one's pose; all out while Sly hides. The throw marker 586 is in the world only while its character aims a
  throw; `Character::aim_path` holds the predicted flight on aiming frames only, and `parts::marker_path` gives the
  trail from the landing point back.
- **Hook swing** (state 3; characters.md 9.1.1, `gang::character::swing` for the values):
  - catch: a jump starts cane-reach mode at a hook (`TargetKind::Hook`; the Sly 2 session lists class-40 objects)
    within 1,000, not more than 300 below Sly [I], reachable by a 0.25–3 s jump and with a clear path; each step the
    body centre → cane tip segment and the tip's path are tested against the hook's point, within 15 catching it.
    The tip is taken at Sly's hands [I]; the fit score, the enable flag and mask, and follow-hangs (kind 3) are not
    modelled;
  - the swing is an angular velocity ω about the hook: gravity; pumps (stick past 0.3 within 60° ahead, beyond 120°
    back) add 5·dt rad/s about the swing axis for their first 0.25 s, scaled by clamp(0.5 − 0.01·h, 0, 1), and turn
    to coasting after 1.4 s held; damping in the plane by clamp(1.5 − 0.35|ω|, −5, −0.25) and out of it by −2.5
    while pumping, else −1.0; the rope eases to 230 (the hook's offset is not read) and ω is rescaled by
    min(230, r) / max(75, new length);
  - Cross after 0.25 s jumps off with the swing's velocity, at least 700 up; Square lets go (unconfirmed);
  - `swing_angle` (θ) and `swing_stick` feed the swing blend (`anim::sly2_gang::SwingBlend`, a marked hook there).
  The Sly 3 crew has no hook targets yet.

### Pickpocketing (`gang::pocket`)

From specs/sly2/pickpocket-and-pickups.md 2 and guards.md 8. This is the API the guard behaviours call:

1. When a giver resets: `Pocket::fill(&row, &mut rng, task_done)`.
   - `row` comes from `PocketTable::from_executable(exe, GUARD_TABLE_VA)` (class 58) or `OTHER_TABLE_VA`, through
     `.row(episode)`.
   - A prize kept from the last fill stays, unless `task_done(kind)` says its task is done.
   - Otherwise a prize is drawn by the six weights, with the row's chance.
   - The coins drawn in the row's range are split over 2 or 3 entries (each at least 1).
   - The prize goes last; at most 8 entries in all.
2. Each frame for the marker: `Pocket::marker(alerted, current_is_sly)` gives `Glint` (the next entry is a prize),
   `Plain` (only coins) or `None`.
3. When Sly's pickpocket move (`GangEvent::Pickpocket(id)`) reaches its animation event: `Pocket::take()` gives the
   next `Entry` (`Coins(n)` or `Prize(kind)`).
4. `give(entry, giver, sly_centre, &GiveConstants, &mut rng)` gives the launches. Each copy goes to a point ±1.5 rad
   from the line to the giver, 100 to 150 out and 75 below the centre, with a flight of 0.75 to 1.2 s under −2250.
   Copies leave 0.05 s apart; coins are collected by themselves 0.15 s × their order after the throw.
5. On collection: `Purse::receive(entry)` adds the coins, or 1 to a loot record (kind 1114 + i is record i of
   `LootTable`). It returns false for a task item, whose task the mission system completes.

`GiveConstants::from_executable` reads 0x2C0CE0, 0x2C0CF0, and the gravity as the z of the vector at 0x2C0D60.
`LootTable::from_executable` reads the 64 records at 0x2C3288.

### The Sly 3 crew (`gang::sly3`)

From specs/sly3/characters.md, with gameplay-overview.md 3 and 4, transforms.md and animation.md, and Sly 3 data from
`formats-sly3`.

- **Members.** `Member`: Sly 52, Murray 53, Bentley 54, the Guru 55, Panda King 56, Penelope 57, Dimitri 59 and
  Carmelita 60 (`class`, `from_class`, `core`, `recruit`, `target_id`).
- **The crew.** `Crew { gang, recruits }`.
  - The core three run on `gang::Character` (Sly 2's mechanics, characters.md 5).
  - The recruits are placed and listed to the others as targets. Their moves and health are still open
    (characters.md 8), so `switch_to` and `enable` refuse them.
- **Arrival** (characters.md 2):
  - `find_arrival(checkpoints, id)` matches a checkpoint by its OID or by the ids its scripts added (default 424,
    `DEFAULT_ARRIVAL`).
  - `choose_player` takes the saved player, else Sly, Bentley, Murray, the first present.
  - `Crew::arrive` places the chosen player at the checkpoint. The others stay out until a task adds them with
    `Crew::enable`.
- **The executable** (characters.md 3):
  - `grids_from_executable` reads the three gadget grids (screens 1062 to 1064) at 0x348BE0, 0x348DC0 and
    0x348F20 (15, 11 and 8 cells of 32 bytes, Sly 2's `GridCell`), each grid's character from its items' owner.
    The crew player (`game::sly3::crew::CrewPlayer`) now gets the Sly 3 item table and answers `gang_mut` and
    `gang` (a new read-only `PlayerSystem` hook).
  - `Sly3ItemTable` reads the 67 records of 60 bytes at 0x343098 (owners 24 Sly, 25 Bentley, 26 Murray);
    `to_item_table` gives the gang's form for slots and costs.
  - `LOOKUP_TABLES` and `read_lookup` read the per-character lookup tables.
  - `constants_from_executable` reads the constants found at their Sly 3 addresses (Murray's knock-aside, the
    crush, the dart depths, the costume gravity); the others are Sly 2's until found. `sly3::shared()` uses Sly 2's
    constants and an empty item table.
- **Gadgets** (specs/sly3/gadgets.md):
  - Each Sly 3 item runs with a behaviour (`sly3::behaviour_of`, stored in `ItemTable::extra`): the number of the
    Sly 2 item whose rules carry over (for example the Smoke Bomb 25 → 23, Temporal Lock 22 → 14, now Murray's; the
    Alarm Clock 8 → 26 and the Rage Bomb 15 → 37, now Bentley's), or one of `items::behaviour` for the new items.
  - The gang's item code works on behaviours; costs, ownership and drains go through the item's own number
    (`ItemTable::actual`, `Shared::has`).
  - The held items (button use 1, items 32 to 36) drain field +16 per second (3, 2, 3, 5 on items 32 to 35; the
    Treasure Map, 36, has 0 and is held without cost), accumulated by the clock; the item stops once power is 0 or
    less. Field +12 is the entry cost (1 on items 32 to 35). The Fishing Pole (7) is a press item with no cost. The
    item record's field +36 is the usage text (`Sly3Item::usage`).
  - `sly3::slot_bits` reads the slot table at 0x349040.
  - `gadget_class` names the gadget object classes 86, 113, 114, 115, 119 and 124.
  - `Owned` holds 128 flags (Sly 3 has 67 items).
- **The core three's Sly 3 moves** (characters.md 5; the unspecified numbers are `GangTunables`):
  - Sly:
    - the cane combo: Triangle presses (up to 3), then Square, Cross or Circle give `ComboFinisher { kind, level }`
      when that upgrade (items 41 to 49) is owned; the first spin level always is. Each next press must come within
      `combo_window`, 0.35 s (the combo definitions, class 148, set it; option 1668 would override it, but no record
      uses it). The combo attack is Sly's state 23 (generic 9);
    - Shadow Power 1 and 2 make him invisible (`Invisible(level)`) while held;
    - Rocket Boots multiply his speed by `rocket_factor`;
    - the three disguises toggle (`Disguise`);
    - the Treasure Map shows the trail (`TreasureMap`), stays out at least 0.5 s, and with the stick forward snaps
      his heading to 8 directions (`MAP_DIRECTIONS`).
  - Bentley: no crossbow swing (the wheelchair); the Fishing Pole takes a pocket entry from a robbable guard within
    `fishing_range` (`Pickpocket`); the Hover Pack is passive, deployed by Cross while jumping. The Grapple-Cam's
    button deploys it (`GrappleCam`, controller `sly3::GrappleCam` in phase 4, `Character::grapple`); while it is out
    the buttons are the camera's: Cross or Square within 0.1 s, or the item's button again, go to phase 7 (the grab),
    which ends after its animation (`activation_time` without an animation driver); Triangle or Circle releases. Both
    raise `GrappleCamEnded { grabbed }`.
  - Murray: Be The Ball toggles rolling (`Rolling`). The ball moves only by its spin (`Character::ball_spin`),
    rolling without slipping on its 75-unit sphere: Square moves the spin by at most 4 toward 14 × the stick's
    magnitude about the sideways axis (about 1,050/s after four presses at full stick); entering adds a random spin
    of 1.5 to 2.5 (deterministic); Cross jumps to 315. Temporal Lock is his.
- **Pickpocketing:** the Sly 2 API with Sly 3's tables.
  - `sly3::pocket_table` reads the pocket tables (guards 0x346DC8, others 0x346BA8; a zero row, then episodes 3 to 7
    as rows 1 to 5). The row is episode − 2, an episode of −1 counting as 3; the training world (2) and Kaine Island
    (8) get the empty rows 0 and 6 (`behavior::sly3::sly3_pocket_row`).
  - `sly3::loot_table` reads the loot table at 0x349070.
  - `Purse::receive_from(entry, sly3::FIRST_PRIZE_KIND)` (kind 1255 + i is loot record i; pocket prizes 1258 to
    1284).
  - `sly3::shared_from_executable` builds the gang's shared rules.
- **Rigs.** `XformRig` takes Sly 3 lists unchanged. `apply_sly3_clip` and `root_velocity_sly3` apply
  `formats_sly3::anim::ClipData`, the scalar track winning when a channel has both (animation.md 2).
  `apply_channels` is the form both games share.

Disc tests (`tests/gang3_disc.rs`, `SLYNX_DISC_SLY3`):

- worlds with each member, over all worlds: Sly 36, Bentley 34, Murray 31, Guru 9, Panda King 6, Penelope 8,
  Dimitri 6, Carmelita 10;
- the item table: records 8, 25, 30 and 41, the held items' second costs and the owners;
- the nine lookup tables' counts and first records; the constants of characters.md 3.3; a changed executable is
  refused;
- clip counts per group (characters.md 4: clips with data driving the character's tree): Sly 342, Murray 250,
  Bentley 206 in i_trainer, v_ext and v_apt; Guru 93, Panda King 102, Penelope 115, Dimitri 83, Carmelita 134 in
  m_ext;
- v_ext's 35 checkpoints include OID 424 in `v_ext_rig`, the default arrival;
- the usage texts at field +36 (gadgets.md 1); the slot table (4, 1, 2); the two pocket tables' episode rows and
  prize IDs; the loot table (records 0 and 63, prize kinds, the zero-value copies) and the pickups' gravity −2250;
  the gadget objects over all worlds (86: 34, 124: 34, 119: 38, 113: 68, 114: 34, 115: 34); the held items, and the
  owners that moved (Alarm Clock to Bentley, Temporal Lock to Murray);
- Sly in v_apt (class 52, object 24): 146 transforms, transform 1 at (0, 0, 75), 4 chains, mirror 6 → 73. All 350
  clips in his tree are posed at four times each: finite, the mirror copied, and every chain whose goal is in reach
  on its goal;
- the core three, dropped on open floor near Sly in v_apt, land, run, jump and land; Carmelita cannot be switched
  to.

### Gang tests

- **Unit tests**, on a flat floor:
  - Sly: speeds (832 run, 510 and 320 move) and jump height (peak 215), the double jump (315), air attacks,
    pickpocket from behind, the fight stance; the gait table;
  - Murray: the five-punch combo by side; the flop (wind-up, −500, steering limit, inferno); lift, carry, throw,
    Long Toss and cancel; grabbing a launched guard; the script hold;
  - Bentley: crossbow angles and height blend; darts, reload and life; the timed state;
  - gadgets: hold drains and time scale, refusal, the Hover Pack, bombs (summon, throw, trigger);
  - damage reaction and recovery; Murray throwing Bentley, who becomes the player; switching;
  - health, items and throw have their own unit tests;
  - `physics`: the Sly 2 fall (875 units at 1750 units/s; 1137.5 for characters), the rebound ratio 0.45 to 0.55
    and the one-frame rest.
- **Disc tests** (`tests/gang_disc.rs`, `SLYNX_DISC_SLY2`):
  - gadgets and pockets:
    - `GadgetConstants` and `GiveConstants` equal the spec's (gravity (0, 0, −2250) at 0x2C0D60);
    - both pocket tables: episode 1's rows as given, row 0 empty, rows 2/3, 4/5 and 6/7 equal, prizes all loot
      kinds;
    - the loot table: values of records 0 to 5 and 62, records 30 to 35 worth 0, the sum 15,425, kinds 1114 + i;
    - the three grids: cell counts, Sly's first cell, `assignable` exactly when the button use is not −1, Long Toss
      on Bentley's grid;
    - every item's effect against its button use and usage text;
  - the executable's constants equal `GangConstants::SPEC`; item records 0 to 4, 6, 7, 9, 10, 12, 27, 29, 32, 36,
    41 and 42; slot bits (4, 1, 2); a changed executable is refused;
  - the hub's three characters: Sly 53/7 (139 transforms, 4 chains, mirror 10 to 73), Bentley 55/8 (76, 2, 75 to
    52), Murray 54/9 (145, 2, 11 to 84);
  - Sly's run clip on `XformRig`: root translation (16.0044, 0, 75) at 0.025 s, (160, 0, 75) at 0.25 s and
    (320, 0, 75) at 0.5 s; root velocity 640; swivel −0.21512; the mirror; chains in reach reach their goals; every
    transform within 0.5 of `formats_sly2::rig::Rig`;
  - the gang in the hub, on the hub's own collision: all three characters are drawn (Murray and Bentley parked near
    x = 40,000).
    - Sly is drawn perched over a gap in the collision, so the three start on the nearest collision floor within 300
      units below him. There they land and each runs for 1 s (Sly 252, Murray 504, Bentley 397 units).
    - After standing again, each jumps and lands, and Murray's flop lands.

## Tests

- **Unit tests** (`cargo test -p engine`) use synthetic data built in the tests:
  - curve evaluation, with the animation.md 9 vectors written as keys;
  - playback in every repeat mode, event order, pauses and the playback events;
  - priorities, blends, the rig, skinning and poses;
  - the geometric primitives (rays, closest points, sphere and capsule sweeps checked against each other);
  - the hierarchy, a step-shaped mesh and a two-body world;
  - convex volumes and the material formulas.
- **Disc tests** (`tests/disc.rs`) run when `SLYNX_DISC_SLY1` is set and check:
  - the four curve vectors of animation.md 9 on the stored keys;
  - every segment of the disc parses: 13,176 segments; 140,413 curves (pose curves excluded) with 3 non-increasing;
    tangent-kind counts; 7,013 root-motion channels; option counts;
  - the player lookup list: in all 41 worlds with the player, every required OID is below the player, and Paris has
    92 segments;
  - skinned vertices near their bones in Paris: 5,204 vertices;
  - the player's rig against the stream's world transforms, its skins, an animation applied and skinned;
  - The Hideout's world-mesh vectors and tree structure;
  - every solid parses, with the disc-wide counts;
  - the convex-edge rule;
  - the material tables, and refusal of another executable;
  - 63 of 75 volumes contain their own origin, and far points are outside;
  - the collision tree against the hierarchy;
  - Paris world queries against brute force.

## Object model and game loop

The rest of the crate is the runtime: the objects of a loaded world (`engine::object`, `engine::world`), their
per-class behaviour (`engine::behavior`), and the game loop with its systems (`engine::game`). It is written from
`object-stream.md`, `classes/`, `transforms.md`, `options-by-class.md`, `clock-and-loop.md`, `gameplay-overview.md`,
`scripts.md`, `pickups-and-progress.md`, `interactables.md` and `level-flow.md`. The game application that drives it
is `crates/game` (below).

### Objects (`engine::object`, `engine::world`)

- **Storage.** `World` keeps one column (`Vec`) per property, indexed by slot: class, OID, record, script module,
  parent and sibling links, local and world transforms, flags, options, behaviour. A `Handle` is a slot index and a
  generation; `World::slot(handle)` refuses a stale handle. Loaded objects are created in stream order, so slot order
  is load order. Destroyed slots (spawned objects) are reused with the next generation.
- **What becomes an object.** Every record in the world hierarchy: all 126 classes on the disc, with the layout of
  `object::class::class_info`. Stock templates (top-level OIDs 12 to 42) are not created; `World::spawn_template`
  copies one at run time. Records owned by state machines, explosion groups, warps and exits stay data of their
  owner.
- **Proxies** (classes/proxy.md). A proxy's sources, full or back-referenced, are created under the proxy's parent
  with the proxy's transform composed in (the re-parenting of proxy.md 2). A back-reference makes a fresh copy of the
  source's subtree, nested back-references included, without the source's own proxy's child list (proxy.md 3). The
  child list of a single-source proxy goes under the object it placed. Overrides are applied to their target after
  the sources; an override entry also attaches its script module to the target, the earlier module staying as the
  outer environment (scripts.md 11.3). The proxy stays as an anchor: `World::placed_by(proxy)` lists what it placed,
  and lookups "below" a proxy search what it placed.
- **Options** (`object::options`). Each object's option list is decoded by the option's encoding into an
  `OptionStore` that keeps every occurrence in order: `get` reads the last one, `all` reads "add" options. Actions
  (typed argument lists) run instead of being stored; option 2 takes the object out of the world.
  `World::set_option` is the one path for scripts and lists: it stores the value, applies the generic placed-object
  effects (21 and 22 kinematic motion, 119 real clock, 125 hidden) and tells the behaviour.
- **Identity across reloads.** `World::persist_key` is the record index, plus a load-order serial for clones; it
  names "this coin" in the progress, so a collected pickup stays collected.
- **Hierarchy and order.** Children keep the order they were added. The world keeps a preorder of the tree
  (`World::order`), rebuilt when the tree changes: it is the update order (parent before children, siblings in load
  order), and every subtree is a contiguous range of it.
- **Transforms** (transforms.md). Local transforms are what behaviours, scripts and animation write (`set_local`,
  `set_position`, `set_rotation`, `set_world_transform`); they mark the subtree dirty. `World::update_transforms`
  recomputes only dirty subtrees: the parent chain, the ancestor rotation and position override (extension bits 3
  and 2), degenerate matrices replaced by the identity at load, and the "not placed" sentinel. The same pass sets
  `ACTIVE` (in the world with every ancestor) and `VISIBLE` (active, not hidden, placed) and lists the drawables
  that changed.
- **Lookups** (`world::lookup`): `find_oid` (operation 103, whole world or below a context), `find_all_oid`,
  `find_nearest` and `find_all_nearest` (the meeting-chain rule of object-stream.md 7.4), `find_class`,
  `find_ancestor`, `children_of_class`, and the raw `slots_with_oid` and `slots_of_class` indexes. Operation 103 on
  a proxy's OID gives the first source it placed, and a source whose proxy has the same OID is found only through the
  proxy (scripts.md 11.4).
- **Queues.** Objects talk to the rest of the game through the world: `World::raise` (script events),
  `World::request` (`Request`: load a world by identity or by name and warp, the default exit, respawn, game over,
  rumble, dialogue, autosave, movie), `World::anim` (`AnimCommand`), `World::physics` (`PhysicsCommand`) and
  `World::play_sound`. Systems and behaviours talk to objects with `World::notify` (`Notice`: touched, hit, hang,
  released, impact, attack, blast), read by the behaviour on its next update; contact notices are sent every frame
  the contact lasts.

### The loop (`engine::game`)

`Game::new(world, progress, systems, config)` starts a world (gameplay-overview.md 3): it builds and runs the script
modules, attaches objects to their modules, raises event 0 for every object in load order, runs each behaviour's
post-load step (auto-start state machines, pickups already collected, key exits), starts option-23 and auto-play
animations, and computes the first transforms.

`Game::frame(&input, measured_seconds)` runs one frame; `Game::step_fixed(&input)` is the fixed 1/60 s step of the
test harness. The order (clock-and-loop.md 4):

1. game state: the sprint countdown;
2. the clocks (`game::clock`): the measured interval is clamped to [1/60, 1/30] s; the game step is that times
   enabled × debug × power-up × rate (0 while paused); the real step is the clamped step, or the game step when that
   is at least 1/60 s;
3. the real-clock pass: objects with option 119 update with the real step;
4. if game time advanced: the player system decides (camera-relative input, the time scale applied to the clock's
   power); kinematic movers move; every ticking object updates in tree
   order, each followed by its event 1 (frame time) when its module defines one; animations advance (also while
   paused, for real-clock playbacks); physics steps; the scripts' scheduled calls run;
5. transforms are brought up to date; the camera updates (every frame, real step); the audio frame is built;
6. finished animation playbacks are retired and reported to their owners;
7. the render scene lists the drawables that changed, and skinning matrices, particles and screen effects are
   computed; the player's events are applied to the progress and dialogue requests routed.

Script events raised by an object are dispatched right after that object's step, and while a script runs, the host
hands newly raised events to the interpreter at once (`ScriptHost::poll_event`), so every event is handled before the
next object updates. A chain of more than 100,000 events in one flush is cut off and counted.

`Game::arrive(warp, map_wipe)` is level-flow.md 3: it picks the warp (OID, then alias 159, then 158 after a map wipe,
then default 157), places the player, hides the warp's objects, plays its animations, raises event 2 on it, blocks the
exits until the player leaves them, and cuts the camera behind the warp (turned by option 160).

`Game::state_hash()` hashes the clocks, the progress, the random state and every object's position and flags
(FNV-1a), for the harness's determinism checks. Randomness comes only from the game's `Rng`, seeded by
`GameConfig::seed`.

### Systems (`game::systems`)

| Trait | Called | Used by the game |
|---|---|---|
| `PlayerSystem` (`load`, `decide`, `place`, `after_physics`) | `decide` first in a game frame, with the input; `after_physics` with the collision queries | `SlyPlayer` (`game::player_bridge`, over `engine::player`) |
| `AnimationSystem` (`load`, `command`, `advance`, `retire`, `skin`, `root_motion`, `is_playing`) | commands as objects queue them; `advance` each frame; `retire` at the end | `SegmentPlayer` (`game::anim_bridge`); `InstantAnimation` in tests |
| `PhysicsSystem` (`load`, `step`, `queries`, `exclude`) | after animation, game frames only | `PhysicsBridge` (`game::physics_bridge`, over `engine::physics` and `engine::collision`) |
| `CollisionQueries` (`point_in_solid`, `sphere_touches`, `sweep_sphere`, `overlap_sphere`, `line_clear`, `ground`, `collision_world`, `object_of_body`) | by behaviours, scripts, the player and the camera; given by `PhysicsSystem::queries` | the physics bridge's collision world; `NoCollision` answers "not available" and callers fall back (sphere radius, origin distance) |
| `CameraSystem` (`update`, `cut`, `configure`, `extras`, `set_placement`) | every frame, last, on the real clock, with the collision queries | `engine::camera::system::CameraSystem`; `FreeCamera` (`game::camera`) when there is no player or with `follow=0` |

`Systems::for_game(materials)` is what the game uses; `Systems::null()` is the cheapest loop, for tests. A system is
replaced by assigning its box.

- **Physics and collision** (`PhysicsBridge`). Every object with a solid or conveyor layout gets a collision body at
  its world transform with its material (option 128); clones share their source's shape. Bodies follow their objects
  each frame (one refit). Behaviours make objects dynamic with `World::physics` (`PhysicsCommand::Dynamic`,
  `Impulse`, `Release`): released pieces, thrown bombs. Every contact of the step is sent as `Notice::Touched` to both
  objects for every frame it lasts, hard ones as `Notice::Impact`; events 6 and 7 are raised when a pair starts and
  stops touching.
- **The player** (`SlyPlayer`). At load the class-7 object (OID 5) becomes `World::player`; its context (pipes,
  rails, perches, hooks, baskets, water, ledges from the collision world) and its animations go to `engine::player`
  (`PlayerWorld`, `PlayerAnimator`). Each frame the controller reads camera-relative input, moves through the
  collision world, places the object and writes its bones; damage from the world (`World::hurt_player`) goes to
  `Player::damage`; attacks become `Notice::Attack` on what they reach; `hidden_from` answers the guards; the
  controller's events (charm used, life lost, respawn, game over) are applied to the progress by the game.
- **The camera.** It gets the physics collision world (solids where they are now) with each update; animation events
  12 and 13 hand it a cutscene placement's world transform (`set_placement`, `Mode::Animation`); `extras()` gives
  the meshes it fades and the dialogue picture panels (`CameraExtras`, in `RenderScene::camera_extras`).

**`SegmentPlayer`** (`game::anim_bridge`) drives `engine::anim::Animator` on world objects. It parses segments on
first use, resolves the segment's root and channel targets with the nearest-OID lookup (animation.md 4.3), writes
local transforms, raises script events 9, 10 and 11, and handles the animation events: 0 (sound), 6 (dialogue), 12
and 13 (camera placement), 25 and 26 (wipe kind, warp OID and a 32-byte level name: a world request), 27 (default
exit), 40, 46 and 47 (animation.md), 48 to 51, 57 and 58. It gives the renderer skinning matrices
(`engine::anim::Skin` over world slots) and the guards their root motion.

### Output for the renderer and the sound engine

- `RenderScene` (`game::render_scene`): the camera (`CameraView`; option 529 is the vertical field of view), the
  clear colour (528), fog (532 to 535), the drawables that changed this frame, the game time for texture animations,
  the skinning matrices (`SkinFrame`: per skinned drawable, a range of mesh-space matrices), the camera's extras, the
  live particles, and the screen effects (`World::shared.screen`: darkening eased toward options 540 and 541,
  lightning tints, letterbox bars).
- `AudioFrame` (`game::audio_frame`): the listener, every object's ambient sound (options 101 to 109), the one-shot
  sounds raised this frame, the music intensity the guards ask for, voice lines, and the music factor of the pause
  screen.

### Scripts (`game::script_host`)

`WorldHost` implements `script::ScriptHost` over the world. Script objects are handles packed into an `ObjectId` (20
bits of slot, 12 of generation); the world object (operation 108) reads and writes the world option list. Option
values are converted by the option's encoding; an unset option reads as its encoding's zero. The options no list
stores (28 to 39, 127, 205, 844, 848, 849, 850, 880, 981, 1084; options-by-class.md 1.1) are live values answered by
the object model or the behaviour (`ClassBehavior::get_option`), and an option without a known encoding falls back to
the value's own type. The object references 205, 844, 848, 880 and 1084 are stored as the object's OID and read back
as the object (the nearest with that OID), or as the null object while unset or cleared; mass (127) is a float that
takes integer writes. The 117 action IDs of scripts.md 11.5 are run as actions. Modules attach to objects only
through override entries; an earlier module stays as the outer environment (scripts.md 11.3): the game attaches
with `Interpreter::attach_with_outer(object, module, outer)` after `load`, and counts refusals in
`Game::outer_refused` (none on the disc).
Operation 103 on a proxy's OID gives the first source it placed; a source whose proxy has the same OID is found only
through the proxy (11.4). Operation 112 uses `CollisionQueries::overlap_sphere`. `Game::script_error_kinds` counts
the error values by kind.

### Shared world state (`world::shared`)

`World::shared` holds what several behaviours and systems read: the player's state and hiding, damage events
(`World::hurt`, `hurt_player`, `take_damage_events`), the guards' alert groups and the music intensity, screen effects
and darkening, the playing dialogue's subtitle and panels, the voice line, the frame input, the camera's eye and
heading (camera-relative controls), the hiding basket, the particle pool, the player's vitals, the time scale, the
player's events and the cutscene camera placement.

Notices (`World::notify`) are stamped with the frame they were sent in (`World::begin_notice_frame`): a notice sent
during the update pass or by physics waits for the receiver's next update even when the receiver already updated
this frame; older unread notices are dropped.

### Behaviours (`engine::behavior`)

Every object has a `Behavior`: an enum with one boxed variant per class behaviour, and `None` for data-only objects
(static scenery, markers, lights, bones, segments). Only objects whose behaviour ticks, or whose module defines event
1, are in the world's ticking list. A behaviour is taken out of the world while it runs and gets a `Cx` (world,
handle, step, game time, progress, collision queries, animation system, random numbers).

| Behaviour | Classes | Spec |
|---|---|---|
| `Pickup` | 86 charm, 87 life token, 88 coin, 89 key, 90 sprint hourglass | pickups-and-progress.md 2, 3, 5 |
| `Bottle` | 46 clue bottle: spins 0.8 to 1.2 rad/s with a random sign, pulled in from 300 units with reward bit 0x20000, collected on contact | pickups-and-progress.md 4.1 |
| `Button` | 40: lists 251 to 256 and 264; off-animations from 252 and 268; goals only on a running machine | interactables.md 1 |
| `TriggerVolume` | 41, 42: lists 267, 268, 275, 276; event 12 only with option 277, on a change | interactables.md 2 |
| `Exit`, `Warp`, `Checkpoint` | 125, 116, 56 | level-flow.md 2 to 4 |
| `Machine` | 136, over `script::machine`; option 516 never starts a stopped machine | scripts.md 9 |
| `Guard` | 9 flashlight, 10 proximity, 11 to 13, 15, 17 to 19, 74, 75 (14 companions are script-driven) | guards.md |
| `Alarm`, `Sensor` | 47; 49 lasers, 50 searchlights, 51 pressure plates | alarms-sensors.md |
| `Breakable`, `Piece` | 33 to 38; 39 | interactables.md 4, pickups-and-progress.md 3.3, 3.4 |
| `Hazard`, `Water`, `Barrier`, `Conveyor`, `Basket`, `Bomb` | 54, 55; 31; 52; 57; 58; 59 to 63 | interactables.md 5 to 9 |
| `Dialogue` | 101 | dialogue-and-voice.md |
| `Emitter`, `Explosion`, `Lightning`, `Sky` | 80; 120 to 122; 145; 84 (lights, 81, are renderer data) | effects.md |
| `Vault`, `LockGroup` | 23; 93 | pickups-and-progress.md 4.2, level-flow.md 7.1 |

- **Guards.** Each guard belongs to an alert group (class 137, option 694, or its own). Flashlight guards see the
  player in their light cone with line of sight; proximity guards by range, angle and leash (options 844, 848, 849,
  850), latched once seen. Hidden players are not seen (`Player::hidden_from`). The group's level (patrol, attack,
  search, dead) drives the 17 states of guards.md 3; states play the animation bound to them (656), guards move by
  root motion and attack when 6.2 allows; a hit stuns or knocks them out, a knocked-out guard stays defeated and
  drops its reward. Alerted groups trip their alarms and raise the music intensity.
- **Attack effects** (option 661, guards.md 6.2): (effect object, damage kind), at most 4. An attack lands through
  the first effect still in the world: blunt (0), and thrown (6) from a guard that is not flying, throw the player
  at the effect's motion × 1.25, at most 1,200, at least 600 up (`World::hurt_player_thrown`, `Damage::throw`, set
  by the player bridge when a charm is lost); thrown from a flying guard throws with no velocity; fire (2) and crush
  (4) hurt without a throw. The effect is then taken out of the world. A guard without effects hits blunt. Flying
  is a per-template flag, option 673 (six class-10 templates in Vicious Voodoo), read into `Guard::flying`.
- **Alarms and sensors.** Sensors (option 290) cycle through switching on, on, tripped, switching off and off; lasers
  test their beams (from the curve shapes), searchlights their zap cycle (focus 0.25 s, zap 1 s, unfocus 0.75 s
  unless options 317 to 319 say otherwise), plates their weight. A detection trips the alarm (detect mode) or, after
  it went off, hurts the player (damage mode). Breaking all alarm boxes (289) disables it for good. The alarm's own
  goals are the fixed 538 (ready), 543 (triggered) and 544 (disabled); option 297 sets other machines' goals.
- **Breakables** count hits (event 20) to option 227, then release their pieces to physics, free what they hold, set
  off their explosion and drop coins (233, or the adaptive difficulty when negative: `game::difficulty`, tables read
  from the executable). A broken breakable stays broken.
- **Effects.** Particles are simulated on the CPU into `World::shared.particles`; emitters add them continuously,
  explosions in bursts (and hurt and push what is near, `Notice::Blast`). Lightning tints the screen; skies follow
  the camera.
- **Dialogue** plays one at a time; crucial ones (969) cannot be cut short; auto ones (968) start on load. Talk lines
  end when the subtitle is revealed, the voice line done, the minimum time passed and the button (if any) pressed.
- **Vault.** Hints by progress before all bottles are collected; then three dials (hundreds, tens, units) and the
  combination of option 1046, the placement's value over the template's (Paris: 937).
- **Key doors** (lock groups, class 93, level-flow.md 7.1): the locks are the objects option 1000 names (one entry
  per lock), then the lock objects (92) among the group's children, at most 8. Loaded with the group's bit
  (`1 << (index + 1)`, option 1002) in the episode's flags, every lock and the group show 559, else 558. Used with
  k keys and n locks: lock i shows 561 when i ≥ k, else 559 when k ≥ n and 560 otherwise; the group opens (559, the
  bit set, event 2) when k ≥ n, else shows 560.

**Adding a class behaviour:**

1. Write a struct with the class's state and implement `ClassBehavior` for it: `ticks`, `post_load`, `update`,
   `option_changed`, `action`, `animation_finished`, `get_option`, each with a do-nothing default.
2. Add a boxed variant to `Behavior` and to the `dispatch!` macro in `behavior/mod.rs`.
3. Return it from `Behavior::for_class` for its class IDs.
4. Test it on a synthetic level (`world::tests::fixture::Fixture` builds records, options, proxies, volumes and exit
   descriptors) with `Systems::null()`.

`Behavior::Custom(Box<dyn ClassBehavior>)` takes a behaviour that has no variant of its own yet.

### Sly 2 behaviours (`behavior::sly2`)

Attached to Sly 2 worlds by `Game::new` (`behavior::sly2::attach`; the Sly 2 loader attaches none). First, guards
and swarming creatures (classes 58 and 57, specs/sly2/guards.md), `Sly2Guard`:

- **Sight** (3): eye 80 above the guard; the view volume (option 315's object) is taken as its box (the guard
  volume's extents) until volume meshes are read; options 312 (bits 0 and 1), 313 and 314.
- **Hearing** (4): `World::shared.noises` (`behavior::sly2::Noise`, `make_noise` with the fixed templates 706 to 712
  or a class-117 template); a noise reaches by its height range and a radius growing from 15 % over min(lifetime,
  1) s; a guard takes, while free, the best noise by seen, kind, age and distance (kind at least option 323; alarms
  only about the player).
- **Jobs**: patrol (stands at its post: routes, option 273, are not followed yet), investigate (walks to the noise,
  looks 5.5 to 6.5 s; swarmers search after 2 s), pursue (near / far ranges 292 / 293; an alarm noise kind 4 at most
  once a second; 5 s without the target ends it), attacks (option 233's action objects: distance, height, angle
  ranges, wait after; a failed choice retries after 0.25 s), return home.
- **Hits** (7): hit points (254, default 40); a hit unseen within 0.2 s knocks out at once unless option 333;
  option 232 ignores hits; knocked out, it spills half (rounded up) of its pocket's coins
  (`World::shared.coin_drops`).
- **Pockets** (8): `gang::Pocket`, filled from the guards' row of the executable's table when the guard starts
  (`World::shared.pockets`, set by the session); `Notice::Pickpocket` takes the next entry
  (`World::shared.picked`).
- **Damage parts** (guards.md 6.3, classes/solid-object.md 2 row 7): `damage_parts` reads the body's collision parts
  with a negative contact value (in the record and the records under it): tag, contact kind, health units. Every
  guard has part 13056 (0x200, 10); swarmers several (3, 5 or 10 with kinds 0x200, 0x400, 0x800, 0x1000, 0x8000);
  bosses their own (Bison: 0x400 crush 20, 0x200 15). A strike goes to `World::shared.gang_hits` with the struck
  part's kind and value; without parts, `GUARD_STRIKE` (10, 0x200) and `SWARMER_STRIKE` (3, 0x200).
- **Actions and their clips** (guards.md 6.4): a guard's actions are its option-233 entries (kept by the loader as
  action entries, and added by scripts). An action's option 364 names its clip. The attack plays for the clip's
  length and strikes in each window its events 15 / 16 open (`Window`: on, off, the part tag in the events' second
  `s32`; up to 6 per clip, each once) while the target is within the action's distance (`action_clip`,
  `part_windows`, `Acting`). Clips without those events (shots, at event 12) do no damage yet; a state machine or
  no clip lands at once.
- **Knock-back** (characters.md 2.2): the Sly 2 session gives `0x200` and `0x8000` hits (the pop-up cobra and
  tentacle) a vector away from the sender, boosted as a walking sender's (× 1.25, at most 1,200, at least 700 up;
  the speed before the boost, 600, is a marked placeholder until guards move by root motion), and `0x8000` counts
  as a knock-back for the gang's rules (`gang::hit_kind`, `gang::knock_vector`). The held second reaction after a
  `0x8000` flight belongs to the gang's hit reactions.
- **Bosses and story characters** (classes 59 to 67, vehicles-and-minigames.md 7.1 and 7.2) run on the same
  behaviour (`Sly2Guard::boss`): a hit is absorbed by the block (option 257) before the hit points, and no surprise
  hit knocks them out. Their fights have no phase table: they are staged by tasks and scripts through options 254 /
  255 (hit points), 256 to 258 (block), events 23 / 24 (knocked out), the busy flag 231 / 1350 and escape records
  1340. A hit
  raises event 11 (object, attacker, value); a hit counts (`counted_hits`) when not by Bentley and the hit points
  went down (after the block). Before an action the guard raises event 24 (object, action). Jean Bison (vehicles-and-minigames.md
  7.5; 900,000 hit points from option 254): his second action (32373) is refused until 12 counted hits, then used
  at most once per 2.5 to 3.5 s (`behavior::sly2::allowed`, applied by the guard because the script host gives
  events no answers); the job scripts request the tasks at 4, 12, 16 and 20 counted hits.
- Placeholders (marked): walk and chase speeds (Sly 2 guards move by root motion, not read yet), turn rate, the hit
  strength of the gang's attacks on guards, the reach of area attacks and of coin collection.
- Option 233 called by a script adds an attack object to the guard.
- **Noise templates** (class 117, `NoiseTemplate`): option 1095 makes a noise at a position for an owner and gives
  back an object (`World::action_result`, returned by the script host; the Sly 2 host makes it a run-time noise
  object).
- Option 26 called by a script on a Sly 2 object takes it out of the world (our reading of "removed at start").
- Script action arguments name Sly 2 objects by their `s32` IDs.
- **Lasers, touch pads, detectors** (`behavior::sly2_sensors`, alarms-sensors.md 2 to 4): laser beams (class 85, option
  455) between two ends moving along curves (modes 8 loop and 16 back and forth with eased turns) or fixed at
  objects; a character touching a beam takes 10 units of the stun kind (`World::shared.gang_hits`, applied by the
  gang). Touch pads (class 83): contact pads pressed while a character stands on them, hit pads (1, 2 toggling,
  re-arm option 419); events 5 and 6. Detectors (class 16): the targets of option 349 seen through option 345's
  volume; event 28 (target, old, new) on every change.
- **Pickups** (`behavior::sly2_pickups`, pickpocket-and-pickups.md 3 to 6): coins, task items, medicine, loot items
  and clue bottles collected within their radii of the played character's centre; coins and loot go to the purse
  (`World::shared.picked`), task items to `World::shared.task_items`, medicine to the gang (taken unless health and
  power are full), bottles set bit *n* of the level's bottle record and stay gone.
- **Reactive props and trigger volumes** (`behavior::sly2_props`, interactables.md 3 and 4): props build their
  event lists from options 1025 to 1045 and run them on hits (adds, removes, explosions, drops of 2 to 3 coins for
  the played character's hits, script event 4 values, task requests; noise 706); after the last event script event
  5 and task event 0x11. Trigger volumes (24, 25) use the box of their collision points: enter (event 5, task event
  0x1A, the task requests of option 440), hold, leave (event 6, task event 0x1B), tracking (event 9).
- **Volume shapes**: a Sly 2 volume's collision points give its box (`sly2_props::volume_box`); guards and detectors
  use it for their view volumes, the spec's guard box when it cannot be read.
- **For the job system** (coordination with the Sly 2 host's owner): task events go to `Sly2Level::task_events`
  (0x11 prop done, 0x1A / 0x1B volume entered / left); task-state requests (task, state) to
  `World::shared.task_requests` (applied by `game::sly2_jobs`); collected task items to `World::shared.task_items`.
- **Sequence starts** (`behavior::sly2_commands`, dialogue-and-voice.md 2.1): the sequence objects take script calls
  613 (start with a starter), 614 (start with the current character) and 615 (stop); trigger volumes start the
  sequence of option 441 with the entering object, interaction spots (class 35, option 1070) with the character
  using them (`GangEvent::Interact`), guard command lists signal alarms (command 15). All go to
  `World::shared.sequence_requests`, which the Sly 2 session hands to its sequence player. A clip's timed type-4
  event whose object ID names a sequence starts it with no starter when the clip crosses its frame
  (`animation_sequence_starts`, after the poses each frame; `Sly2Poser::event_of`). For the safe-house system:
  `safe_house_action(world, house, state, pressed, character)` finds the house's option-1338 action for the shown
  state and buttons, starts a sequence target with the chosen character and returns any other target (the shop 888,
  a script object); `safe_house_actions` lists the house's and its placements' actions.
- **Clue bottles and the vault** (`behavior::sly2_vault`, pickpocket-and-pickups.md 6 and 6.1): bottles are
  recorded in the save progress as the level's `afClue` flags (and read back so a collected bottle stays gone); the
  episode's count is the hub's record (`clue_bits`). The vault (class 78, `Sly2Vault`) reads the options its
  package's script sets per episode when it is used: 1439 the combination (default 123), 1441 the missing-bottles
  line, 1442 the reward item, 1444 the "use" method. Cross near it (or 1444) with all 30 bottles steps up (state 1)
  and dials (2); the left stick selects the nearest of the nine keys (`KEYS`, the current key's distance × 0.7);
  Cross or Square enters a digit, and the last three are compared each time; Triangle or Circle gives up (4, then
  0). The right combination (3) opens it (5): the reward item owned, the level's `fVault` set, event 2. States 1 to
  5 start sequences 1616 to 1620 with the played character; states, digits and the missing-bottles line go to
  `World::shared.vault_events` (`Sly2Session::vault_events`) for lines and the dial's screen. The reach (250) is a
  marked placeholder.
- **Guard command lists** (class 113, options-by-class.md 2.2): options 595 to 612 append commands in stream order
  (at load and from scripts); `sly2_commands::run_commands(world, guard, list)` makes a guard work through one
  (context, look at, wait, go to at the given speed, follow a path or a ladder, pipe or rail along its curve (6, 13;
  start to end with direction flag 1, facing along it), labels and jumps, sequence alarms; messages, clips and
  sub-jobs pass until their systems exist). Commands 1 and 2 give random run and pause times: an idle guard
  alternates between running its list and standing still.
- **Generic actions** on Sly 2 objects (options-by-class.md 2.1): 20 set the parent (keep flags 3 and 15 keep the
  world placement), 24 move to another object's place, 25 add to the world, 44 / 45 show / hide meshes by mesh object
  ID (`World::shared.hidden_meshes`). Not yet: 64 texture scroll, 66 / 73 / 74 / 106 / 368 (texture-animation and
  clip / state-machine playbacks: no Sly 2 animation system in the session).
- **Music** (class 152, `sly2_world::SoundManager`): action 146 queues the world's music stream *n*
  (`World::shared.music_requests`); the Sly 2 session puts it on the sound engine's music stack
  (`audio::sly2::MusicQueue`). No action is known yet for the queue's stop.
- **Thrown objects** (79, 81, 82; `sly2_world::Thrown`, interactables.md 8): dynamic in the physics bridge
  (`PhysicsBridge::from_collision`, built from the gang's collision world); on its first contact it hits characters
  within 384 and objects within 383, pushes with 500, makes noise 709, raises event 5 and leaves the world; kind 1
  sticks where it lands. The flight radius (20) is a marked placeholder.
- **Effects, barriers, water, barrels** (`behavior::sly2_world`, effects.md 1, interactables.md 5 to 7):
  - continuous emitters (class 29) with the Sly 2 option numbers into the particle pool, within their activation
    radius (option 13, default 3,000), stopped for good by option 479;
  - explosion groups (31) set off all their parts (32, 33) on a blast (props, scripts); a part bursts its count (555)
    and plays its sound (589);
  - barriers (86): `barrier_blocks_characters` (mode 0: the lists collide; mode 1: the lists pass) decides whether
    the gang's collision includes them;
  - water (89): its collision parts are sensors (left out of the gang's collision); a character falling in faster
    than 100 splashes (sound 19, explosion 874); a contact value of −1000 or less is a lethal hit;
  - hiding barrels (88): a hit makes noise 706, knocks it over and raises event 11 (getting in, carrying and
    hiding belong to the gang).
  **For the Sly 3 behaviours** (aliases): barriers (`barrier_blocks_characters`), water (`Water`, `water_box`) and the
  barrel's hit reaction (`Barrel`) use only the option numbers listed; so do `SoundManager` (146) and `Thrown`.
  Use points and perches: interactables.md names no Sly 2 class for them (class 35 interaction spots start
  sequences, option 1070; climbing surfaces belong to the gang), so there is nothing to alias yet.
- **Patrol routes**: a guard's option 273 names a command list (guards.md 5); a guard on patrol runs it (with its run
  and pause times), and starts it again when it ends.
- **Sub-sequences**: a sequence's option 636 (sequence, starter or −1, no-wait flag) starts another sequence, and
  waits for it to end unless the flag is set (`game::sly2::talk::SeqCommand::Start`).
- Not done yet: lights (class 4, the renderer's `stage` lighting), skies (97); the vault's sequences (open
  questions above).
- **Visibility volumes** (camera.md 7.1): the camera's selected mask comes to `World::shared.visibility_mask` each
  frame (`CameraExtras::visibility_mask`); inside a volume (mask other than `0xFF`), Sly 2 objects whose zone mask
  (`World::sly2_zone_mask`, their transform header's) shares no bit with it are not updated. Drawing by the mask
  needs the static draws per record (the renderer's `stage` merges them); not done.
- **Two-character framing** (camera.md 2.1): option 1438 called on Rajan (class 61) with 1 sets
  `World::shared.camera_pair` to (Murray, Rajan); 0 clears it.
- **Timed camera moves** (camera.md 2.1.1): a sequence's options 682 (open: position, Euler degrees, field of view,
  duration, curve), 683 (end: position, angles, field of view, "end the timed view here", "cut") and 684 (end the
  sequence's view) become `talk::SeqCommand::Camera*`; an open takes its matching end's state as B. Played, the open
  sets `World::shared.camera_move` from A to B (near-zero parts and a field of view of 0 take the camera's current
  value), and an end that removes the view, or 684, clears it. A duration of 0 is the block's contents summed
  (`Sly2Sound::block_length`): waits for a line last the line just played (its longest track; a non-negative time
  instead), nested blocks their own durations; lines are timed only with the world's sound loaded. Not done: the focal-length lens (a clip scalar channel on
  camera objects; the animation and camera owners).
- **Sequences in the session** (dialogue-and-voice.md 2, level-flow.md 4.1): a started sequence raises script event
  5, an ended one event 6 (their modules answer, often by asking the current task for its next state); option 642
  (command 0x11) sets a task's state through `World::shared.task_requests`; 670 adds an object to the world and 671
  removes one; 634 raises script event 4 on the sequence with its value (missions.md 4.1: task 1696 is finished
  this way, by sequence 1697's module); 635 plays a clip (on the object given, else the object its first channel
  animates) at the clip's speed (option 109); with the no-wait flag 0 the sequence goes on only after the clip is
  retracted (animation.md 2: a looping, back-and-forth or holding clip only when its run stops). Threads (625 … 626)
  run beside the line that opens them; 627 stops a thread of its own run, and a stopped run retracts the playback it
  waits for; 631 stops another sequence by name (all its runs, like script ID 530); a sequence ends when none of its
  runs is left, and starting one that runs (636, script IDs 235 and 638) does nothing (animation.md 2). Without a sound engine the session runs the commands itself
  (`SilentRun`): lines are skipped, clips are waited for.
- **Clips that move objects** (missions.md 4.1, a marked hook in `anim::sly2_pose`): a script clip's channel on an
  object's transform 0 moves the object itself (its loaded local transform times the change), carrying what is placed
  under it, and the object keeps its last place when the clip ends (the van's carrier 150849 along the street). The
  loaded transforms are kept with the handle they were read for, so a freed or reused slot reads its own.
- **Trigger volumes that watch objects**: the objects a volume's option 432 names are tested by their positions as
  well as the characters (150658 waits for 150849).
- **Clip add and remove events** (camera.md 7.2.1): a clip's events of kind 7 add an object to the world and kind 8
  remove it, as they fire (apply list on applying, retract list when a non-looping, non-holding playback ends;
  `sly2_commands::clip_object_events`). This is what ends cutscene camera objects' views (row 0: clip 150489
  removes camera 150484 about 1.67 s after sequence 1682 plays it). Without a sound engine a sequence ends
  the frame after it starts, and its task commands and sub-sequence starts apply as it ends.
- **Episode openings** (level-flow.md 4.1): a task restored as available because it has no prerequisites raises its
  "after state change" event (21; a marked hook in `sly2_jobs::Jobs::restore`), which the episodes' macro modules
  answer by starting the intro sequence; the Sly 2 host reads option 1286 (script ID 342) as the task's state (a
  marked hook in `script_host/sly2.rs`).
- **The safe house** (`crates/game/src/sly2/safehouse.rs`, safehouse-and-shop.md 1 and 2):
  `Sly2Session::enter_safe_house` (called when a script sets option 884 to 1 on the safe house, as each hub's
  `_ext_rig` module does on arrival at point 393; leaving sets it back to 0) makes it the current player (`World::shared.safe_house`: the gang takes no damage
  and refills every character's health and power on entering), shows the current character's state (7 Sly,
  8 Bentley, 9 Murray, 10 the computer; option 1339 lists the selectable ones), raises event 5 and task event 26.
  Left and right step, wrapping; Cross acts through `safe_house_action`: the computer opens the shop
  (`Sly2Session::open_shop`), a character's state leaves (event 6, task event 27) and switches to that character.
  Not done: ending a running job, removing the gadgets' objects, the seating state machine, the take-out scripts.
- **Job route** (`tests/smoke_run`'s `run_sly2_job`; `smoke --game sly2 --job`, test `smoke_sly2_job`): a new game,
  then scripted input; a task that does not move for 12 s is journalled with what names it, then requested done
  (its first job successor, else any available job task, made current); a task with no successors leaves by an exit
  (an exit whose destination does not resolve goes on to the row level-flow.md gives); with nothing available the
  locked graph's head is started. Before finishing a task by request the route plays for it as a player would: it
  walks into a trigger volume whose task requests (440) or sequence (441) finish it, or uses an interaction spot
  whose sequence (1070) does (`TriggerVolume::visit`), or leaves by an exit whose task states (788) name it; a task
  already done by play, or a reminder outside jobs that leads nowhere, only has the next task made current (the walk
  to its marker). Over 900 s from a new game it plays `m0_intro` and `m1_sat` with one task finished by request
  (below), 9 played for and 8 advanced.
- **Sly 2 from episode 3 on** (`SLYNX_SLY2_EPISODE=3` to `8` with the job route; add `SLYNX_SLY2_JOBS=10` for all of
  episode 3, since the route stops after two jobs without it):
  - *Result, episode 3*: all 10 jobs finish, with four tasks forced (2292, 2308, 2331 and 2339).
  - *Result, episodes 4 to 8*: each enters its hub and finishes its first job, with 0, 3, 1, 7 and 2 tasks forced
    there. Nothing after the first job is claimed.
  - *Starting at an episode* (`save::sly2::Progress::finish_episodes`, level-flow.md 4.2, missions.md 7): the save's
    own values are set as they are when the episodes before it have been played: their tasks closed and complete,
    their jobs complete, their end markers (`t<n>_complete`) available and no more (nothing completes them), the
    episodes at 100 %, the last one current and best. The route then enters the world the way the episode's first
    start does. No task of the chosen episode is touched. *Not set*: coins, bought gadgets and loot stay as in a new
    game. The route buys the gadget a job waits for (2745 the Paraglide, 3190 the Alarm Clock) by the shop's rules;
    *stand-in*: it does not collect coins, so the purse is filled up to the price first.
  - *Reading the route's result*: each job gets a `tally` line. `played for` counts the tasks the route played;
    `forced` are tasks finished by request; `started` are tasks the route made current itself although no marker or
    exit led there. A task that finishes as soon as it is current can hide behind `started`: it is not real play.
    A task left three times as a reminder that leads nowhere is forced, and a follow of one task counts as a stall
    after 600 s: both used to go on for ever and hid what came after.
    After a done task the route also takes the current job's other available tasks. A turret's target may take
    hundreds of shots; the route goes on while they land.
  - *Carried treasures and their stands* (`behavior::sly2_treasure`): taken with the interact button, carried, put on
    their stand, and lost by the rules of their options; those flagged for a job are in the world only while it runs.
  - *Barrels* (class 88, `gang.rs`, `sly2_world`): the character gets in and out with the interact button, carries it
    and leaves it standing; the TNT barrel's fuse, blast and new barrel come from its scripts.
    *Stand-in* [I]: a volume counts a barrel by its body's middle. The specs have the object's origin
    (interactables.md 4, episode-3.md 7), but here 95742's box starts above the floor the barrel is left on, so its
    origin is never inside. Open: the barrel's resting height, or the volume's box.
    *Stand-in* [I]: the barrel leaves the world with its charge. In the game it is hidden, without collision, from the
    explosion on, and a type-8 event of its clip removes it 1.0 s later (episode-3.md 7). Option 832 at −5000 only
    stops Sly getting back in.
  - *Fresh and copy placements* (classes/placement.md 2.1, scripts.md 5): a script that searches for a fresh placement's
    ID, or asks a leased object for its placement (script ID 31), gets the placement itself, an object of class 6; only
    a copy placement stands for its copy's root. Before, both gave the root, so the boardroom's wave script (2031) never
    counted a creature out (it compares the placement's ID) and stopped after its limit of 4.
  - *Operation 112's third argument* (scripts.md 4.3): it names the object whose package copy is searched; 31 calls in
    seven modules give one, all with a null context. The barrel's lease event finds its own charge with it.
    *Stand-in* [I]: the engine uses it as the search's context, which misses objects of that copy that are not below it.
  - *Placements' leases*: a copy that was detached from its placement (a TNT barrel, by its own lease event) still
    takes the placement's lease methods, since its dispenser keeps the copy's root.
  - *Bound modules* (scripts.md 1): a module a placement binds continues in the object's own copy's frame of the
    module it had, as in Sly 3. Before, all copies shared copy 0's frame, and m3_tntbarrel's two dispensers had one
    barrel between them. The table of modules with an event 1 is read again once those frames are set.
  - *Machines*: a state's second value is the state that follows by itself (animation.md 8; 3,888 states on the disc
    have one, each a state of the same machine). *Not done*: the value 32 (600 states) draws one of the transitions leaving
    the state by their weights; the engine treats it as none, so the machine stays there. A machine's clip with a script
    gets a clip playback: event 2 at its start, 3 at its end; one playback for all the rounds of a state that follows
    itself [I]. An ended playback keeps its target until its event 3 has run (337 different clip-end handlers on the
    disc ask for it, script ID 251; before, they failed). Method 74 finds no machine that is not on the target,
    unless it is on at load (option 370).
  - *Hits a script stops* (interactables.md 3.2): a prop with a script takes one waiting hit a frame. Event 16 runs
    first; the hit's items and count follow a frame later, unless the script set bit 1 of 935. m3_turret's dam 97628
    stops all but four of its 400 hits, and the ruby's mount 97818 all of them until its task is on.
  - *Trigger volumes* answer scripts for their state (script ID 528) and a tracking one's members (533)
    (interactables.md 4). Over 200 comparisons on the disc read 528; m8_tntbarrel failed as its barrel blew up in the
    right place, because 17273 did not read as occupied.
  - *Shots* hit a Sly 2 prop on its collision body, not its origin (the dam's origin is the world's). A machine is
    driven while its option 884 ("played") is true; the guess "the first driveable machine that became active" stays
    for machines that never set it.
  - *Collision parts* of a solid are placed through their own transforms (the dam's and the barrel's bodies stand
    away from their objects' origins).
  - *Command lists* (guards): a curve is joined at its nearest point, movement along a rail keeps the rail's height,
    and an arrival counts once.
  - *Open*:
    - the cane can break the laser fences of tasks 2266 to 2269, which only the exploding barrel should: a hit is not
      checked against the prop's trigger classes (option 1025; episode-3.md 7), and the response bytes a
      prop's record sets at load (option 53) are not applied; either alone would keep the cane out;
    - guards do not take turns attacking;
    - a clip playback's `seek` (method 123) in mode 2 sets the clip's length minus the given time; the specs say plus
      (options-by-class.md);
    - ended clip playbacks give `NoClass` script errors once their event 3 has run;
    - one `OutOfSteps` script error in `m2_recon`, around object 1981 as its world starts.
- **Trigger volumes' task requests** (option 440) are action entries on the disc (typed argument lists); they are
  read with the stored values (`sly2_props::volume_requests`).
- **Characters' parts removed at load** (characters.md 9.3.1, `sly2::remove_flagged_parts`): the objects the
  characters' lookup tables mark with flag `0x200` (the second cane 318, the throw marker 586, object 685, the
  target-ring placements) are taken out of the world when the world loads, each only below its own character. The
  cane swap, the marker while aiming and the ring copies on targets are the gang's and the prompts'.
- **The route** now plays episode 1's intro and first hub job with no task finished by request. The stall timer runs
  at normal speed, slowly only while a sequence waits for a clip played once (journalled); the route also walks Sly
  through volumes added at run time that have a script module (150312 and 150314, which start and stop 1676).
  `SLYNX_SLY2_JOBS` asks the route for more jobs than the default two, and `SLYNX_SLY2_FROM=<row>:<job>` starts it at
  a job (with the tasks before it not done, so later jobs may differ from the full route); a task with option 1271 (done while
  available) is walked on from, to its successors' volumes.
- **Job worlds** (episode 1's `m1_recon`, the nightclub cellar, row 3):
  - an exit with no volume (the hub's job door 1735) arms on its own updates and fires only when a task, job or
    script fires it (level-flow.md 5.5): 123860's module sets its point (779 = 397) and fires it;
  - the read-only job and task options of missions.md 3.1 are answered (task 1268 done, 1269 current; job 1251 last
    task done, 1252 current), so the cellar's arrival point 397 makes 1773 current;
  - script ID 3 (stream option 2) called with a class number is the class test (object-stream.md 3.1;
    `world::sly2::is_a` holds the classes' ranges): `((op111 x 3) 26)` asks whether x is a door;
  - task events 26 and 27 carry the volume that raised event 5 or 6 (missions.md 4.3), so the m1 jobs' door check
    does not start 1751 on every volume entry; task events go to the job system with their object
    (`Sly2Level::task_events`);
  - command 639 shows a screen (user-interface.md 2.1). The job prompt (class 127, "Job Failed!") takes control from
    the player (`World::shared.job_prompt`); after more than 0.5 s any face button gives it back, restarts the
    current job at its checkpoint and hides the screen; a 639 with no-wait 0 waits until then. Other screens are not
    drawn by sequences yet;
  - a swarming creature killed raises task event 24 with itself; a guard knocked out raises 24 when the current
    player character did it, 23 otherwise (missions.md 4.3: the brawl's rats);
  - a reactive prop's event with no hit count advances on one hit; props with events left are attack targets of the
    gang (the vent panel 120985);
  - a copy placement's root patch with a script index binds the copy's root to that module of the placement's
    package (the vent panel gets module 5 of `f_nightclub_cellar_rig`, whose event 5 asks 1789 for states 4 and 2);
  - placing the played character (arrival points, warps, the route) puts it at rest facing the transform;
  - the binocucom's photo mode (`sly2::photo`, on the shared `crate::photo`): class 46 targets with Sly 2's options
    1195 to 1201, a 640 × 492.8 screen; a good picture asks the target's task for state 2;
  - the binocucom raises task events 7 then 9 on opening, 8 then 11 on closing, and 10 for a picture accepted, with
    no object (missions.md 4.3; radio-talk mode's 12 and 13 are not entered);
  - **signals** (dialogue-and-voice.md 2.1): each sequence has a set of up to 8 values
    (`World::shared.sequence_signals`); 630 adds a value to a named sequence's set, 629 waits until its own set holds
    it (a non-zero flag removes it), script IDs 640 / 641 / 642 on a sequence add, remove [I] and test a value, guard
    command 15 adds one; the set clears when the sequence ends or stops;
  - doors: option 789 (script ID 771) answers the destination's level-table row, and firing a door broadcasts task
    event 26 with it (missions.md 4.3);
  - guard command 4 (599) raises event 4 on its list's module with its value; script ID 441 (317) on a character
    (classes 56 to 67) runs a command list; script ID 108 (366) on a volume (classes 22 to 27) tells whether a
    position is inside;
  - an interaction spot used by a character (the gang's interaction, or script ID 235 / option 1071, which works out of
    the world) runs the "used by" routine (`sly2_commands::use_spot`, dialogue-and-voice.md 2.1): event 5 on the spot
    (task event 26 with it), then its sequence (1070) with the user. Row 0's 80398 gets 1070 = 1675 from 150360's copy
    patch, so 1674's call starts 1675, which signals 1674. The user is stored (1068), the spot's state-machine goals
    (1075) and task-state requests (1076) apply first; the notice (message 6) has no effect here;
  - a fresh placement's blocks for targets other than 5 are read and applied: 6 to the copy's root (Dimitri's route,
    273 = 1826), other IDs to that object of the copy;
  - a placement's lease methods (1017 to 1024, stream 1174 to 1180) answer with its one copy's root; taking the
    lease (1019, or 1021 with none) puts the placement and its copy in the world and raises event 14 on both
    (`World::shared.leased`). A search for the placement's ID finds the copy's root, so the interpreter tries the
    placement's class map (6) for an option the root's class does not list (`ScriptHost::fallback_class`). The
    lease methods without arguments (1017, 1019, 1021: flag 1, no arguments) read as methods on a placement or its
    root, since the scripts call them (`((op111 s3952 1021))`). In general a Sly 2 stream option reads as a method
    exactly when its table entry has flag `0x1` (`script::is_sly2_method`, scripts.md 5);
  - a fixed placement (its root block sets 1178 = 1) keeps its pool copy, its first child, out of the world at load:
    Dimitri's bullets (`npc_dimitri_bullet`) are not in the world until fired (placement.md 2.1);
  - a guard command's or generic action's object argument that names a placement means its copy (scripts.md 5): the
    leash 123878 is parented to Dimitri's copy and moves with him;
  - sequence command 711 has a character (a placement: its copy) run a command list; a list's module hears event 2
    when a run starts and 3 when it ends.
  - The route fights swarming creatures for a task the job's script names, attacks props whose script asks for the
    task, takes a door whose script asks for a task of the job, photographs targets, and walks no more once placed
    in a volume of a world; when a sequence waits for a signal it walks into the volume or uses the spot that sends
    it, and it opens the binocucom when the job's photo targets wait. Episode 1's first three jobs play with no task
    finished by request, `m1_follow_dimitri` included. The route follows: while a trigger volume is attached to a
    character (the leash) it sends no pattern input, records the character's trail (every 50 units) and keeps the
    played character on its newest point that is out of the character's view volume, inside the leash and at least
    1,300 units away (farther than the view reaches to its sides, so a turn does not bring the follower into it),
    holds the stall timer (journalled), and on the list's last leg puts it on a floor inside the volume the list's
    script names, out of view;
  - after the follow the route goes on (`SLYNX_SLY2_JOBS=6`): it also finds objects a declared custom property ties
    to a task (option 8: a box prop's 1374 holds its task, `m1_waterpump`), and for a task that starts at a checkpoint
    in another world it uses the interaction spot whose sequence's script fires a door to that checkpoint (`m1_bug`:
    spot 123837's 132610 fires door 1734 at 1811's checkpoint 398). None is forced in the six jobs;
  - each package copy past the first runs in its own clone of the package's module frames (scripts.md 1;
    `world::sly2::copy_ordinals` numbers the copies per package in load order and leaves out the objects a
    placement's patch bound, `level.bound`, which keep the shared frame; the attach loop calls
    `Interpreter::attach_copy`). The second box of `m1_waterpump` now asks for 1881 itself;
  - the water main (missions.md 4.3, 1884): trigger volumes count the objects of the classes their option 433 names
    in both games (no longer Sly 3 only) and remember the first one found on entry (option 447, script ID 534). The
    host answers the parent field (option 19, script ID 32; a copy root's parent is its placement's parent [I]), the
    leasing placement (option 18, script ID 31, given as its copy's root), and the methods 25 / 26 (script IDs 39 /
    40: into and out of the world) and 11 (script ID 12: raise script event 5). Murray lifts a guard or creature
    (`GangEvent::Lift`): it is held (`Sly2Guard::held`) and rides above him until he throws it, when it flies under
    gravity 2275 from his hands with the throw's velocity (`Sly2Guard::flight`) until a sphere of 30 meets a surface,
    passing through characters and, for 0.1 s, what it starts inside; a drop without a throw gets (−400, 0, 600) in
    his frame (characters.md 4.6). The route tosses for a task whose script names a creature's placement and a
    volume counting its class (`sly2_toss_target`, `sly2_toss_input`; below);
  - the rat generator 17346 (missions.md 4.3, classes/placement.md 2.1): a Sly 2 object gets script event 1 whenever
    its module binds it and it is in the world and active (`World::raises_event1`; Sly 1 keeps its placed-class
    rule), postponed by operation 107. Operation 120 finds a class's whole range, with a context the
    context and what lies below it, else the whole world, at most 384, and leaves out copy placements, which are no
    objects in the game (`sly2_find_by_class`). Leases go by the copy's grade (classes/placement.md 2.1): 0 locked
    (1023 / 1024), 4 held by no placement, 1 held with an object in the world, 3 all removed; 1019 needs a
    single-root prefab and at least 2 (a non-fixed placement re-takes its own copy only at 3), 1021 at least 1. A
    copy is held from load by a non-fixed placement and by any placement once leased (one copy per placement), so
    the generator's loop passes the placements whose copies are in use and leases rat pool 125315 (fixed, 1178). The loader keeps each placement's copy root, its top-level count and the root's
    matrix (`Sly2Level::placed`): a lease puts a detached copy back under its placement at that matrix. A null object
    passed to a method keeps its place among the arguments (`((op111 copy 33) null-object 3)` detaches the copy
    keeping its world matrix; dropped, the rat was put at the origin). Volumes count a class's whole range
    in Sly 2 (19960's 56 counts the rats, and its event 6 releases the spawn);
  - guards and creatures (classes 56 to 67) are left out of the gang's collision world: their bodies stayed where
    they were loaded and were floors and walls that were not there;
  - after a hit a character flashes for 2 s and takes no further damage (characters.md 2; `GangPlayer::flashing`);
  - a character whose health ran out gets up once it lies on the ground past the reaction time, with its counters
    refilled: a stand-in for the defeat of characters.md 2.1 (task event 0x10, then the job restarts at its
    checkpoint, or the world reloads at its arrival point with wipe 778), which is held back until the controller
    returns characters from drops to safe ground (physics.md 5.1): without that, a knock off a ledge ends the job.
  - swarming creatures walking along a curve (a path command) take steps with gravity and floor probes (guards.md
    5): on the floor under the step within 50 up or down (a ray at the centre, else at four points 30 around it,
    else the collision trees' one-sided rule; guards' and creatures' own bodies left out), else falling at 2,275
    until they meet one; until a floor was ever found under them they keep their height. Three deviations from
    guards.md 5: guards keep their height (with step physics Dimitri's walk drops to the street below and the follow
    does not end), so do pursuits (rats chasing Murray walked off ledges and were lost), and a creature fallen 3,000
    below where it was loaded is taken out of the world (nothing specifies what ends such a fall);
  - the gang's controller in Sly 2 (physics.md 5.1; `gang::character`): floors are contacts above normal z 0.7; a
    blocked contact takes away only the velocity going into it, so the character slides and a wedged one no longer
    gathers fall speed; the last floor stood on is remembered (`Character::safe`); in a jump, fall or hit reaction,
    off the floor, from 1 s into the state and at most once a second, the stuck test combines the last contact
    normals with non-negative weights to cancel "down" (each one alone and each pair) and calls the character stuck
    when what is left has z above −0.1; it is then returned to its safe point by a jump (the ordinary jump's speed
    [I]: jump kind 10's is not given), or placed there when that jump would take more than 1.25 s (the camera cut
    and fade are not done). Sly 3 is gated out. Not handled: a character wedged against a near-vertical wall whose
    sweeps along it meet it again at once (`physics::character::move_and_slide`) holds still without the stuck test
    seeing it (the two walls' normals cannot cancel "down"); easing it off the surfaces regressed `m1_recon`, so the
    route's toss puts Murray back on his spot instead;
  - crawl spaces (class 27, interactables.md 9; `game::sly2::gang`): Circle near one starts the crawl, script event 5
    on it and task event 26 with it; the crawl ends when nothing is over the character within 150 (a cover test by a
    ray up) once it has been covered, with script event 6 and task event 27. The crawl's states (7 crouching in, 8
    standing up), clips and movement are not played. The route crawls for a task whose volume a crawl space's script
    brings in: Sly is put in the crawl space, presses Circle, then is put in the volume (m1_bug: 124027 brings in
    133043, which asks for 1813);
  - the route uses an interaction spot of class 36 or 37 whose task requests (1076) name the task (m1_bug's
    17366 asks for 1815), so 1814 is done by play;
  - the rest of episode 1 (`SLYNX_SLY2_JOBS=11`, through `m1_heist`): `m1_brawl`, `m1_moulin_power` and `m1_disco`
    play through. Script ID 28 (option 15) is the object's own ID, and 29 (option 16) the ID of the placement whose
    copy's root it is, else −1 (scripts.md 5; the moulin's fan sequences find the sequence they signal by it). A
    sequence's signal to sequence −1 goes to itself [I]. A placement's copy root is recognised by the root it was
    loaded with (`Sly2Level::placed`) even when their IDs differ: for leases, the lease methods' fallback class,
    and command lists (`sly2_commands::placed_root`; m1_neela's 8436 has Neyla, 8438). Lease grades refined: a
    non-fixed placement holds its copy from load only while it is in the world, and grade 2 is a copy flagged in the
    world but not active;
  - task items (pickpocket-and-pickups.md 5): a collected one now asks its task for its state (option 906 the task,
    898 the state, 2 by default; on the item or on its placement), which nothing did before; a guard whose option
    309 names a task item holds it as its pocket's last entry (`Sly2Guard::pocket_item`, entry kind −1), and a
    pickpocket collects it;
  - an escort job (guards.md 4.4; script ID 970, stream 1117, `sly2_commands::start_escort`): it runs its list
    until the player is outside its detector's second volume (option 316; Neyla's 8570), then stops and faces the
    player until the player is back in the view volume (option 315; 8566), and waiting longer than option 1121 (the
    job sets 5 + 15 × the difficulty help) it gives up with task event 51. Its path speed is scaled by
    `a + d(b + d c)` of option 1119, clamped to option 1120, with d its distance to the player
    (`behavior::sly2::escort_speed`). Without option 316 the view volume serves for both. An escort does not react to
    the player;
  - route plays added: leaving by an exit to the current task's row when it is not this world's; the walk to the
    marker of a task the route came to the world for; the escort follow (in the escort's view volume, on its level,
    at least 250 from it); a pickpocket of the guard holding the task's item (behind it, R1 held, Circle); volumes
    whose script starts (first) or signals a sequence that sets the task; fights for a task whose script counts
    knock-outs (task events 23 and 24). The route's script search ignores a number in a property position (the
    second argument of operations 108, 109 and 111);
  - a lease gives each object of the copy the placement's zone mask, passed down to every child that does not keep
    its own (option 32; clock-and-loop.md 3.1, 3.2): `Sly2Level::masks` holds the run-time masks, which
    `World::sly2_zone_mask` prefers to the record's. 8436's 0x2 makes Neyla (record 0x1) active in 1855's view. The
    placement's activation radius is not copied: activation by radius is not modelled;
  - adding and removing an object raises no script event in Sly 2 (working choice; Sly 1's events 4 and 5 are a
    Sly 2 sequence's value and a volume's entry, scripts.md 6). Raised on removal, 5 ran row 2's volume 124131's entry
    handler when task 1902's switch took it out at load, starting the rendezvous 1903 during `m1_neela` (it took Sly
    out, and 124131 had removed itself before 1902 was reached);
  - without a sound engine a sequence's sub-sequence started with no-wait 0 (636) is waited for while it runs
    (`SilentRun::sub`): `m1_neela`'s 1854 starts 1856, which starts the escort, only after 1855 has Neyla run 124079;
  - each running sequence's starter is kept (`Sly2Level::starters`; a start's starter, the player for a start with
    the current character, a 636's own starter or else its parent's), and script ID 643 (stream 620, a getter) on a
    sequence answers it [I, from its uses]. A 636 starter that names a placement means its copy's root. Row 2's
    safe-house sequence 27254 takes every character but its starter out of the world: with no starter it took Sly too;
  - a sequence's 670 / 671 on a placement's ID also add or remove its copy's root (scripts.md 5): `m1_heist`'s intro
    1891 removes Sly (7) and adds Bentley (8) and Murray (9), the copies of placements 7, 8 and 9;
  - props' contact response bytes (characters.md 2.3; `sly2_props::Prop::responses`): script ID 125 (stream 53) sets
    the byte of each kind bit of its first argument; with bytes set an attack counts only when the OR of its kind
    bits' bytes has a bit of 0xF8 (8 and 16 count; 1, 2 and 4 are harmless), and an attack of unknown kind (Notice
    kind 1) does not. Stand-in: the bytes a record sets at
    load are not applied (m1_brawl's alarm boxes 125050 take only kind 0x10000, which no gang move is known to be).
    The gang's attacks carry kinds: strikes 0x2 (Murray's Triangle punches, 0x200000, are not told apart), Sly's air
    attacks 0x4 and 0x20, the flop 0x4, the crossbow 0x100, the dart 0x40000;
  - the Bentley toss: script ID 939 (stream 1051) on Murray has the gang put him in the throw aim (state 15) holding
    Bentley (`Gang::hold_bentley`); a thrown Bentley is a thrown object, and a reactive prop he passes within 200
    (stand-in for his collision against the prop's) takes contact kind 0x100 once per flight. The route throws him at
    a prop that takes thrown objects and not strikes (`sly2_bentley_toss_target`): Murray is put 700 from it (no
    path-finding), takes Bentley again (the placement put him at rest) and aims at it. 1895 is done by play;
  - route: a volume that counts one of the gang (432 = 7, 8 or 9) is walked into by that one (the route switches when
    it places the character; 124142 counts Bentley, so 1904 is done by play); the crawl reaches its volume by the
    volume's visit flag while the crawl lasts (putting Sly in the volume's middle, out of cover, ended the crawl and
    removed the volume before it saw him; the removal's event 5 used to do the work);
  - command 606 (13, "use") branches on its target (options-by-class.md 2.2): a curve is got on at its nearest point
    and travelled without gravity (sitting on class 13, climbing class 11 and hanging from class-19 bars are walked
    along it, a stand-in); anything else (a class-3 marker) is the floor under it, searched from 100 above to 150
    below (`sly2::floor_under`), which the guard moves to under step physics (`CommandRun::ballistic`; stand-in: it
    walks there and drops off edges under gravity instead of jumping, and has arrived only once on that floor). A use
    and a 607 … 608 lock (`CommandRun::locks`) keep the guard active whatever the camera's zone mask
    (`World::sly2_kept_active`, clock-and-loop.md 3.2);
  - guards walking a path (601) are under step physics too (guards.md 5), no longer at the height they were loaded
    at; *stand-in*: a guard does not fall more than 400 below the point it walks to (`PATH_SLACK`, for the jumps
    over gaps that are not played), and only swarming creatures are taken out after falling 3,000 below where they
    were loaded. Neyla walks 123907 from the roof to the street and on, and 1857 is done by play; Dimitri's follow still
    plays;
  - a knocked-out swarming creature leaves the world 2 s later (`SWARMER_LINGER`, *stand-in*: what becomes of it is
    not specified), and a pool copy leased again comes back up (`Sly2Guard::revive`);
  - script ID 39 on a copy's root also adds its placement when the root hangs under it (m1_boss: Dimitri's placement
    122332 starts out of the world, and he stayed inactive), and writing an object's position (script ID 34, option
    21) moves it in the world [I] (m1_recon's photo target 122764 is put above Dimitri and rides on him);
  - route: the photo play keeps the character at the target's framing distance until the shutter (a target that
    moves);
  - sequence command 632 makes the character it names the player (missions.md 4.3; `SeqCommand::SetPlayer`,
    `Sly2Level::play_as`): the session switches the gang to it (`632 8` hands play to Bentley; m1_heist's 1910 to
    Sly for the siege);
  - script ID 41 (option 27) is the in-world flag: the siege generator counts only its spawns in the world as alive;
  - a gang hit takes its part's contact value from the guard's hit points (characters.md 2.3; `gang_hit_value`):
    Sly's strikes and air attacks 10 (the Silent Obliteration juggle 100), Murray's punches 20, his flop 5, his charge
    10, Bentley's strike 5, the dart 0; a thrown object, a blast or a hit of no kind keeps the placeholder 20. The
    reaction's scaling (shrunk ×4, ignore-damage, surprise knock-out) is as before. An escort hit keeps leading (task
    event 21 is its job's to answer; in pursuit its list stopped for good);
  - pursuits keep to the floor (*stand-in*, guards.md 5: pursuers plan over navigation regions with step, jump and
    drop links, not built): with a floor within the step up or 600 down ahead (`PURSUIT_DROP`, for the drop links) a
    pursuer moves onto it, with none it stops at the edge. The route's toss fetches Murray to a free rat within 4,000
    of the volume (they wait at the ledge above the water main);
  - route: a boss (classes 59 to 68) is attacked until the next play rather than for 3 s;
  - clip playbacks raise script event 4 with the value of each timed type-12 event their clip fires
    (`sly2_commands::clip_value_events`, animation.md 2): the clip's module answers, with the playback as its object.
    A playback's object options (its clip, script ID 250 = option 116, and its target) answer the objects themselves
    (`Sly2Anim::object_option`): a search for the ID found the first copy's clip, so every valve's turn moved the
    first valve;
  - route: the valve puzzle (`sly2_turn_valve`; missions.md 4.3, 1896): the module whose recompute asks for the task
    gives the pipes (pipe, level) and links (from, valve, direction, to, sign); every ±1 setting of the valves is
    simulated, and Bentley turns the first valve whose sign is wrong (put beside its spot on the side it answers and
    using it, a stand-in for walking up and pressing Circle; a use flips the valve, its sequence's clip stepping 1737
    ten times by 0.2). All five flip and 1896 is done by play;
  - route: no creature within 1,500 of a prop that asks for a task not available yet is fought (props start
    unsealed, interactables.md 3.2; 123934, which asks for 1895, stands by 1893's fight), so 1895 is done by play;
  - script ID 454 (option 330) on a guard is a full reset (guards.md 7; `Sly2Guard::reset`): script event 15, hit
    points and block back to their start values, every job cleared (a knock-out included), its place and heading its
    new home, its pocket refilled, then event 14. The knock-out's task event is not re-armed (`ko_noticed`; a
    release of the copy clears it). A list a sequence or script gives a guard that is up takes it out of a pursuit
    (its reaction job's message 5), and a guard running such a list does not react to the player (*stand-in*: the
    reaction job's handling is not specified). m1_boss's 1732 resets the knocked-out Dimitri and walks him through
    lists 1726 to 1729, and 1931 is done by play;
  - route: an attack ends when another task becomes current (the fight's attacks went on into the closing scene);
  - the siege 1911: the generator's candidates (op120 class 6 under 141788) are the four rat placements 141790 to
    141796 and, inside each rat copy, the fresh fixed placements nested in it (the ammo placements 19815 and 19872,
    and 693 in a nested package). *Stand-in* (the pools' sizes are not traced, classes/placement.md 2.1): 1019 on a
    fixed placement with a character (classes 56 to 67) among its ancestors fails, so the generator's leases go
    to rats; 1911 is done by play. In the run with it, `m1_waterpump`'s toss (1884) did not finish: the one rat
    out keeps hitting Murray, who stays in his hit reaction and does not lift it (the route's toss is fragile; the
    spawn order changed). The route's toss now waits out Murray's hit reaction, puts him behind the creature
    (`SLY2_TOSS_BEHIND`) while it faces him, and round it while he is off the ground (a seam that is no floor to the
    gang); 24 tosses a run. Murray then lifts and throws, and the rat lands in the water main and leaves the world,
    but 1884 still does not finish: only the pool's one rat (#423) comes out, leased again after each toss;
  - 1884 by play again (the handover of the bullet above): the water main counts the pool's one rat each time it
    comes back. Volume 125273's module (module 0 of the tank package) raises event 5 on the tank root and removes its
    first object inside (option 447, then 40); the rat leaves the world, the volume empties (event 6) and is ready for
    the next entry; the root's bound module starts 1883, whose end calls 1884's 1887, and 1888 restarts the
    generator, which leases the same rat again (grade 3, all removed). So one rat counts once per splash, and the
    nested ammo placements were not what brought the count up. What failed was the route's toss: from beside the
    generator a throw was stopped by a surface overhead (the rat lifted again and again), or landed the rat on the
    tank's rim (z 387, above the volume's box), where it is not counted and where its post went with it. The route
    now throws only when a frame-by-frame run of the creature's own flight (from above Murray, with the aim's
    velocity, gravity 2275, a sphere of 30 against the collision world, as `Sly2Guard` flies) has a frame inside the
    volume's box (`sly2_flight_enters`); otherwise Murray is put on the first spot round the volume, 0.6 rad on each
    second, with a floor near the volume's height (`SLY2_TOSS_TURN`). Five splashes in three tosses, and 1884 is done
    by play; the nested-placement stand-in stays (1911 keeps working);
  - route robustness, found with 1884 done earlier (the route's later jobs ran at other times): a current task
    already done by play counts towards the stall while the route follows, and the stall then only walks on to the
    successor (no other play): m1_neela's 1856 starts the escort as 1852 is done, and the chase 1857 must be current
    while Neyla leads. The escort follow uses a 9 × 9 grid over the volume, and while the escort walks it falls back
    to its detector's second volume (option 316, which keeps it walking) when the view volume holds no floor on its
    level (on a roof the player fell behind and Neyla gave up, task event 51). An attack's stand-by takes the side
    toward the character, else the first side round the target with a floor at its height (m1_boss: Dimitri at a
    platform's edge with a drop of 700 on the character's side, where Sly fell and his strikes missed);
  - route: a boss attack ended by another task becoming current puts the character 600 back from the boss and keeps
    the pad quiet for 3 s (a last hit on the reset Dimitri put him back in pursuit, his lists 1726 to 1729 stopped and
    1931 waited for 1732 to end);
  - the episode's end (missions.md 5, "Complete", correction 2026-11-28): a completed job requests a next task only
    among its last task's successors that have their own task exit (option 1278); with none, the job's exit (1259)
    fires (`Jobs::complete_job`; Sly 3 keeps the earlier rule). So `m1_boss` (1915) passes over `t1_complete` 1934
    and fires 1933, the door to the menu world with the ending movie 2010. On the episode menu the menu world opens
    (`game::sly2::front`) the route picks the next episode (Up, then Down once per episode ended, then Cross;
    episode 2's hub is row 8), and an exit the route takes in the menu world is the next episode's
    (`SLY2_EXIT_ROWS` gives the hub rows of 1329 to 1336, whose destinations do not resolve);
  - task option 1282 (script ID 1082) is the task's change mode (missions.md 4): 0 play, 1 the world-start restore,
    2 a checkpoint restart, 3 after a level change, 4 forced by a script (1290 to 1293). `Jobs::mode` is set for each
    state-changing call and every task changed in it keeps it (`Jobs::change_modes`, read by the host); the state
    stays option 1286 (script ID 342). A restore with no carry (a load, a continue) is mode 1, and in Sly 2 it is
    live: every task's event 21 runs (not for a new game's restore, whose queued task lies past the attract-mode
    tasks); a restore after a level change is mode 3 and raises none. *Working reading*: "outside a world change"
    taken as the carry. So 1895's seal of prop 123934 runs at a load, but not when the route arrives in row 2 by an
    exit, and the route's rule keeping fights away from it stays. 2010's event 19 starts 2011 only in mode 0;
  - in Sly 2 a postponement (operation 107) delays only an object's script update (event 1); its class's own update
    runs every frame (`Game::update_objects`) and it keeps moving (`World::integrate_movers`), as the turret's
    module, which postpones it between its 0.25 s ticks, needs. Sly 1 and Sly 3 postpone the whole object. Route:
    driving a turret, the attack play aims it at the target and holds R1 as the heat rule allows, and 2016 is done by
    play with the scripted fire (see "Vehicles and minigames");
  - Sly 2 props raise script event 16 on every hit (vehicles-and-minigames.md 3.3 and 5.2; `sly2_props::Prop::hit`):
    the chopper's handler lowers its health 1774 and the watcher (module 2 of `i_palace_ext_turret`, every 5 s) sets
    the carrier machine 118371's goal by it (119835 full, 119813, 119814 at half or less), so the carrier now moves
    as the chopper is hit; before, 1774 stayed at 102 and the goal never changed;
  - route (m2_elephant_rampage, vehicles-and-minigames.md 5.2): a task in an object's task list (property 1841) is
    played by attacking the prop below that object whose hit handler counts hits while a volume's 1476 is set, the
    character riding there (`sly2_list_target`). A reactive prop keeps its last
    hitter (script ID 929, stream option 1028) and that hit's flags (935, 1046: `0xE` from the current player, 8 for
    kinds 0x100, 0x10000, 0x20000 or a sender of class 59, else 0), set as the hit is accepted, before
    its event 16 (interactables.md 3.2; answered by the host). The headdress is attacked whether or not its own event
    list is done (its hits go on raising event 16).
    All six jewels (2076 to 2081) are done by play: see "Riding" below;
  - forced tasks on the long route (24 jobs in 5,200 s): none in episodes 1 and 2. "Forced" counts only the tasks the
    route sets done by a request, plus forced starts. It does not mean the route plays without help: in that run it
    made the next task current itself 72 times, where a task was done by play but its follower wasn't made current in
    time (2016's among them; its log counts these as "done by play then advanced"), and it places the characters
    beside their targets, in volumes and above the elephant instead of walking there;
  - **Riding** (vehicles-and-minigames.md 5.2, `game::sly2::gang::Ride`): a character whose option 710 (stream 717,
    `Sly2Level::supports`) names an object is carried by that object's movement each frame, and the object's
    collision bodies move with it in the gang's collision. The ride ends when the character stands on another body
    [I], found by a probe of 40 below its feet [I]. *Stand-in*: the route puts Sly above the elephant's back
    (volume 118720), standing in for the leap from a roof; he lands, rides and strikes from the air. Sly's cane swing
    on the ground (contact 0x2, clips 179 to 186) is not in the engine, so the route's strikes are air attacks. Why
    2076 to 2081 failed before: the hits counted, but (1) a script's object argument was turned into its ID, and
    both elephants' roots have ID 106972, so the first copy got what was meant for the second; (2) events queued
    behind a running handler ran inside it, in the wrong order, which left the elephants standing; (3) a sequence's
    starter was forgotten at its end. An object a script passes to a method now stands for its own ID while the
    method runs (`World::action_objects`), a sequence keeps the exact starter it was given, and
    `Game::flush_events` (all three games) nests only what the handler itself raises;
  - **Copies and bound modules** (scripts.md 1): an object whose module a placement's patch bound still continues in
    its own copy's frame of the earlier module (`copy_ordinals_with`; Sly 3 did this already). The boardroom's four
    desks 91471 shared one frame, and the last desk's empty task replaced the first one's 1589;
  - **The boardroom** (m2_boardroom_brawl, missions.md 4.4) is done by play. 2022: Sly crawls (Circle) in one of the
    desk's crawl spaces (class 27), whose event 5 calls the desk's property 1800. 1591: the fight's scripts run as
    they are (creatures leased every 2 s, knock-outs counted, stages timed by 2028), and volume 106922 answers its
    members (script ID 533, stream 444), so 2028 hears that no creature is left. *Open*: Bentley's walk to the
    computer (662) ends at once, he is not attacked and the health screen is not drawn; a placement has one copy, so
    fewer creatures are alive together than the script's limit of 4;
  - **Sequence commands** (sequence-commands.md): 628 waits for named blocks, 633 sets the current object (taken in
    stream order), 644 and 645 are a label and a jump to it (a jump goes on in the next frame), 647 puts an object at
    a target's position and heading, 660 waits in game time. Script ID 639 on a sequence tells whether it runs [I].
    *Not done*: 660's turn toward an object, 647 onto a crawl space, the walks 661 and 662 and the jumps 668 and 669
    (they end at once);
  - a character put somewhere (an arrival, a warp, 647) is at rest and out of a hit reaction it has the health to end
    [I]; Bentley put somewhere or handed to the player (632) leaves Murray's hands [I]. Before, a hit just before
    1812's play left Sly reacting beside the vent, and a Bentley still held from the pipe room kept 1904 from
    seeing him;
  - route: a job task with no successors, no script and nothing naming it is a reminder like the ones outside jobs:
    the route walks on to the next available job task without asking it for "done" (m2_steal_tuxedo's 2040, "sneak
    attack" hint);
  - Sly 2 shots hit reactive props as an attack of kind 0x100 (vehicles-and-minigames.md 3.3: the chopper 106716's
    root 118349 accepts only that kind; `vehicles::shots`);
  - the dance's music clock (vehicles-and-minigames.md 5.1, a port without sound): both sequence runners, the silent
    one (`game::sly2`'s `step_silent`) and the sound one (`talk::Sly2Sound`), hold each beat (700) and music-time
    wait (704) until the music clock reaches its time (read from the command's first argument,
    `SeqCommand::Music::time`). The clock starts at 0 at the sequence's first such command [I: the dance's music
    stream starting] and stops when the sequence ends; the silent runner advances it with game time (so it stops while
    the game is paused), the sound runner with its frame time [working choice], and the session gives it to the world
    (`World::shared.music_clock`, the music time). The dance commands (699 to 701) go to the director in order, and
    the director scores against that clock. Beats whose time went by while the director was not playing (state 1, its
    prompts shown: 1947's first beats, from 8 s, before it plays from 11 s) are not scored when it starts [I]. The
    director's task events 52 to 54 carry it as their object, and its live options (1354, 1355) answer the scripts
    (a marked hook in `script_host/sly2.rs`). Job method 1238 (script ID 1067) broadcasts task event 0x1D with the
    job and raises the help by 0.1 (missions.md 3.1), without the job's own restart, so m2_dance_audition's handler
    stops 1947 and starts the retry 1948. Disc test `vehicles_disc::sly2_dance_without_presses_fails`: with no
    presses the dance fails (1948 starts, 2059 is not done); the route presses each beat's button on the frame after
    the clock reaches it (mean about 0.93) and holds the stall timer while the clock runs, and 2059 is done by the
    dance at 1947's end. The gap is closed for both runners;
  - route: the pattern's face buttons are held back within 600 of a reactive prop that asks for a task not available
    yet, by an event item or by its module's request (script ID 1104) (m1_disco's laser box 132709 was broken before
    1861 was available, and 1861 was forced);
  - route: a current task with no row of its own whose marker is not in this world is travelled for to the
    episode's hub, where the job markers stand (m2_dance_audition's 2057: marker 106961 in row 8; its event 19 starts
    1945, which only row 8 holds, and arriving there makes it current again);
  - route: a trigger volume already used is used again, once empty, for the current task it asks to be done
    (m2_heist_bomb_bridge: 106823 asks for 2091 and 2102 done; entered for 2091, 2102 was not yet current);
  - route: the same play for the same task more than 20 times counts as a stall (`SLY2_PLAY_REPEATS`), so a task
    whose play does not work is forced rather than tried for ever (as m2_turret's 2016 was while the
    chopper was attacked as a prop; driving the turret now does it by play);
  - route: the objects already used are kept per world (a handle names a different object in another world: episode
    2's winch photo target 105901 counted as used and 1986 was forced), and an interaction spot of class 35 itself
    whose task requests (1076) name the task is used as those of 36 and 37 are (episode 2's 106714 and 2010);
  - the route's toss: Murray waits on a floor 1,000 from the volume toward where the creature was loaded, for the
    rats that pursue him, or is put beside a free one on a floor within 2,000 of the volume; the nearest free one in
    reach he turns to and lifts, then he steers the aim onto the volume and throws; a toss lasts up to 20 s and holds
    the stall timer. Hung in a hit reaction off the ground for 2 s (wedged between two steep surfaces near the generator,
    neither counting as ground), or fallen 400 below the creature's height, he is put back on his spot. Five rats go
    in and 1884 is done by play;
  - a guard's walk counts as arrived within 0.5 of its stop distance (`behavior::sly2::ARRIVED`): the last step lands
    on the stop ring and rounding left a remainder above 0, which stalled path following (Dimitri's list 1825);
  - the world's option 926 (script ID 844) is the current character, and an object's option 21 (script ID 34) its
    position (1826's end test asks volume 123886 about the current character's position);
  - a guard raises task events about itself (missions.md 4.3): 19 when its detector's entry for the player goes to
    "seen", 21 when it enters a hit reaction, 22 when it enters investigate (`behavior::sly2::task_events`), so being
    seen fails the follow as in the game.
- **Hack station** (vehicles-and-minigames.md 10.3): with the script host's recursion fixed and the job system's
  exit ordering (event 19 before the exit's load), `t4_hack_station1`'s handler starts sequence 2410 in row 14, its
  command 670 adds the ship, and the job hands it over; the vehicles stand-in in `shots::follow_job` is gone.
- After two jobs the route saves the progress to an in-memory slot and continues it, and compares the task states by
  ID. Findings are journalled.
- **In the Sly 2 session** (`crates/game/src/sly2`): the characters' skinned parts are posed again when the
  character's object moves or the `Sly2Poser` version of it or of a bone object changes; texture animations advance
  by the time played since the last rendered frame (`StaticLevel::animate`); the scene build adds passes 7, 11 and
  13 (shadow hulls and light-and-shadow volumes), which `gang::collision_from_scene` leaves out (shader kinds 2 and 3).

### Progress (`game::progress`)

`Progress` outlives worlds: lives (5 at the start, at most 99), charms (0 to 2), coins with the 100-coin rule, keys
per episode, the per-level records (visited, key, vault, sprint and boss flags; bottle and checkpoint bits; collected
pickups; remembered buttons; defeated guards, broken breakables, played dialogues; the adaptive difficulty level; the
best sprint time), vaults and episode flags, the respawn warp, the sprint countdown, and the completion percentage of
pickups-and-progress.md 6 (114 tasks on the disc).

### Sly 2 worlds (`world::sly2`)

`World::load_sly2(bytes, &option_table, Sly2Options { row, info, max_depth, builtins })` loads a decompressed Sly 2
world into the same columns as a Sly 1 world. It is written from `specs/sly2`: object-stream.md, world-file.md,
transforms.md and classes/placement.md. What only Sly 2 has is in `World::sly2` (`Sly2Level`):

- the parsed header and package bodies;
- each object's `s32` ID, package, copy, transform list and bone attachment (`Sly2Object`);
- the actions of the option lists;
- the load counters (`LoadStats`).

```rust
let mut disc = formats_sly2::Disc::open_path(path)?;
let bytes = disc.read_world(row)?;
let opts = Sly2Options { row: Some(row as i16), builtins: BuiltinTable::from_executable(&disc.executable).ok(), ..Default::default() };
let world = World::load_sly2(bytes, &disc.options, opts)?;
let config = GameConfig { option_map: OptionMap::from_sly2_executable(&disc.executable).ok(), ..Default::default() };
let game = Game::new(world, Progress::new_game(), Systems::null(), config);
```

- **Packages.** Packages with the keep flag are created where they are stored, in package order. Every other
  package is a template, created once per placement (classes 6 and 7) under the placement object, up to `max_depth`
  (8) placements deep. Each package instance is a **copy** with its own serial.
- **Records.** Every record of a created list becomes an object under the object whose body holds it. That includes
  solid children, copy extras, explosion-group parts, and the lists of tracks and state machines (clips are
  objects).
- **Level rows** (object-stream.md 2.3). A record whose conditions exclude the row is left out with its subtree.
  Classes 132 and 133 are created anyway, out of the world.
- **Clone kinds.** A kind −1 record is skipped when its ID already exists in the same copy. A kind −2 record is
  skipped when its ID exists in any copy of the same package.
- **Options.** Options are decoded with the executable's option table (`world::sly2::options`). Value types follow
  object-stream.md 1.2 (the spec's working meanings). Typed argument lists have lists flattened, and the `u16` lists
  of type `0x16` are `Args` of `Arg::Short(0x16, _)`.
  - Values go to the object's `OptionStore`. Actions go to `Sly2Level::actions`.
  - Option 26 takes the object out of the world.
  - A fresh placement's kind-5 block applies to the placement object.
  - A copy's patches apply to the placement object (targets 5 and 6), or to the first object of that copy with the
    target ID.
- **Transforms.** The reference rules of transforms.md 1: −1 is the copy root (the placement matrix, or the
  identity), `n` the object's own transform, `0x1000 | n` the enclosing solid's transform, and `0x2000` the owner
  (the explosion group for its parts, the copy placement for its extras).
  - A solid's object transform is its transform 0. Its whole list is kept relative to it (`Sly2Level::pose_of`).
  - Locals are the loaded world matrices made relative to the parent object, so `update_transforms` gives back the
    loaded matrices.
  - An object hung from `0x1000 | n` records the bone and its matrix in the bone's frame (`Sly2Object::bone`).
    `World::sly2_follow_bone(h, &bone)` moves it with an animated bone.
- **Columns.** The class column holds the record's class and the OID column its ID when the ID fits in 16 bits; −1
  otherwise. 82,570 objects over the 43 worlds have wider IDs; `World::sly2_id`, `slots_with_sly2_id` and
  `find_sly2_id` (same copy first) use the full ID.
  - The record column indexes `Sly2Level::record` (a path into the package bodies), and `World::sly2_record` returns
    the record.
  - The module column is `Program::package_module(record package, script index)`, at every depth.
  - Persist keys are (copy serial << 32) | the record's header offset.
- **Not done yet.**
  - No behaviours are attached, so Sly 2 objects are data.
  - No drawables are registered; the renderer draws Sly 2 from `formats_sly2::scene`.
  - Sly 1 option meanings are not applied: generic option effects, option 2, option-23 animations and the script
    host's live options are skipped for a Sly 2 world.
  - `LevelData` holds the world bytes with an empty Sly 1 layout and stream, so a Sly 2 world needs
    `Systems::null()` (or Sly 2 systems) until the physics, animation and camera bridges read `World::sly2`.
- **Scripts.** `Game::new` builds the program with `world::sly2::program` (every package's script block) and gives
  the interpreter the executable's built-in and option tables (`world::sly2::configure_interpreter`). Objects attach
  to their module and get event 0 as in Sly 1.
- **ID index.** `Sly2Level` (and `Sly3Level`) keep the slots of each object ID, built at load. A destroyed object
  leaves the index and its slot's ID is cleared, so a run-time object reusing the slot has none (hook in
  `World::destroy`). `World::find_sly2_id`, `find_sly3_id` and `sly2_id_slots`/`sly3_id_slots` read the index
  without allocating; before, every lookup scanned all slots.
- **Script host** (`game::script_host::sly2`, used when `World::sly2` is set):
  - The world object is class 1.
  - Options are read and written by the executable's option table. A never-set option reads as its value type's
    zero: false, 0, 0.0, a zero vector or range, or an empty list. Writes have no Sly 1 side effect, and a write of
    an error value stores nothing.
  - An unset option with value type `0x12`, or with flag `0x1` and arguments, reads as a method. The table marks
    neither as an action, but the scripts call them. Calls go to `World::run_action` and are counted in
    `World::unhandled_actions`.
  - Searches (operations 112, 113 and 115) take the full `s32` ID through the script crate's wide-ID hook. They look
    below the context first, then in its copy, then in the whole world. A placement's ID names its copy's root
    (scripts.md 5): a search that matches a placement record finds the first object of the copy it placed instead.
  - Game operations, from scripts.md 4.2:
    - 97 is the level row and 99 its episode.
    - 100 to 102 are the current job, the current task and the checkpoint task, which the job system keeps in
      `Sly2Level::job`. Until it sets them they are the null object.
    - 103 is the difficulty help (`Sly2Level::difficulty_help`, 0 to 1) and 104 is always 0.
    - 114 maps a list of IDs to the objects found, in order, with the null object where nothing is found.
    - 118 is the sound manager (class 152) and 137 the HUD prompt (class 154), made on first use. 118 reaches the
      host through the player hook, because the script crate runs it as Sly 1's operation 107.
    - 121, 123 and 124 find nothing.
    - 131 reads a saved progress value from the job system's progress block, by its path of name symbols (the
      symbols are the save names' IDs, with an index for an array). A missing path, or no job system, gives nil.
    - 138 and 139 read and set the owned-item flags (`powerUps/mppukfAcquired` in the block). Setting one queues
      task event 59 in `Sly2Level::task_events` for the job system.
  - Options of value type `0x2000` + c hold the ID of an object of class c (for example 1243 a job's first task,
    1264 a task's job, 1259 an exit). Reading one gives the object, searched from the reading object, or the null
    object.
  - With the job system attached, the host answers task options 1282 (state) and 1267 (play count) and runs the
    methods 1280 and 1281 (task requests), 1238 and 1239 (end or restart a job), 786 (fire an exit) and 778 (warp);
    see "Sly 2 jobs and progression" below.
  - Option 1095 on a noise template (class 117) is run by the template's behaviour (`behavior::sly2`), which makes
    the noise. The host then returns a new noise object: a class-147 object with no record (147 is the class whose
    option map holds script option 959, the investigation point 1098), kept in
    `Sly2Level::noise_objects` and destroyed on a later call once its noise has expired. Setting its option 1098
    (the investigation point) moves the noise there (our choice).
  - Custom script properties declared by option lists are given to the interpreter before any script runs
    (`world::sly2::custom_properties` and `seed_custom_properties`): stream options 3 (boolean), 4 (integer), 5
    (float) and 8 (an object ID, kept as the integer the scripts search for), each with the property ID as a
    tag-21 argument. A placement's go to its copy's root. Without them the aim managers' searches by properties
    1314 to 1317 found nothing and called the undefined procedure 1533 (`Unbound(1533)`, 2 to 48 per world in
    the smoke route).
  - Over the 90-frame runs of all 43 worlds no error value is the host's (`ScriptError::Host`). 49 error values
    remain (4,329 before the noise class and the custom-property seeding), from handlers that recurse until the
    game's state changes (`TooDeep`) and values the scripts get from actions no behaviour runs yet.

Hooks in shared files, each marked `Sly 2 hook`:

- `world/mod.rs`: `pub mod sly2`, the `World::sly2` field, and the two option guards;
- `game/mod.rs`: the program and the interpreter tables come from `world::sly2`, the declared custom properties
  are seeded (`Sly 2 script hook`), and option 23 is skipped;
- `game/script_host.rs`: `mod sly2`; `class_of`, `get_option`, `set_option`, `player` and the new
  `find_object_id`, `find_objects_id` and `game_operation` go to the Sly 2 host; `call_action` hands the job
  system's methods and option 1095's result to it; the live options are skipped.
- `crates/script` (`host.rs`, `builtins.rs`, marked `Sly 2 wide-ID hook`): `ScriptHost::find_object_id` and
  `find_objects_id` take an `s32` ID (defaults use the 16-bit searches), and the Sly 2 operations 112, 113 and 115
  call them.

#### Sly 2 world tests

- Unit tests: value types, the `u16` list, and typed arguments with a list and an unknown tag.
- Disc tests (`tests/sly2_worlds.rs`, `SLYNX_DISC_SLY2`):
  - All 43 worlds load at their level row: 280,356 objects in 2.6 s.
  - The objects per class, the creation order, the IDs and the world matrices after `update_transforms` equal an
    independent walk of `formats-sly2`'s records and placements. The matrices agree within 2e-3, translations
    relative to their size.
  - Every record column resolves to its record, every module equals `Program::package_module`, and the persist keys
    are unique.
  - No option fails to decode, no placement is cut by the depth limit, and no loaded placement names a missing
    package: the 378 that do (classes/placement.md 1.3) are all excluded by their own level conditions.
  - Level conditions are tested against the **level-table row** (`Sly2Options::row`), as every loader caller passes
    it. Disc test `sly2_worlds::level_conditions_use_the_level_table_row`: in row 14 (world `0x82`),
    `p_prison_macro`'s sequences 2408, 2410 and 2411 (conditioned on row 14) load in the world with their modules
    (missions.md 4.1); 240 records of row 14 are left out by their conditions.
  - Each world runs 90 fixed frames with `Systems::null()` twice without scripts and twice with them. The state
    hashes match, and 1 to 1,876 objects per world are attached to modules.
  - No error value comes from the host. The test prints the actions no behaviour runs yet, by count: 44 (338),
    74 (123), 233 (104), 66 (98), 20 (83), 45 (77), 106 (77), 479 (54), 73 (51), 146 (43), 368 (26), 64 (21),
    25 (18), 77 (14), 24 (7), 595, 606, 1126, 1128 and 1130 (6 each), 1043 (5) and 1422 (4).

### Sly 2 jobs and progression (`game::sly2_jobs`)

Written from `specs/sly2/missions.md`, `level-flow.md`, `saving.md` and `safehouse-and-shop.md`. The system is
attached to a loaded Sly 2 world (`sly2_jobs::attach`) and lives in `Sly2Level::jobs`; without it a Sly 2 world runs
as before.

- **Graph** (`graph`). Every world of an episode carries the whole episode's jobs (class 132) and tasks (class 133).
  The single options come from the option store, the typed lists from `Sly2Level::actions`: object switches 1287,
  state-machine goals 1288, the job-complete screen 1258, the ending and closing events 1236 and 1237, and the
  jobs' load-time switches 1255. The
  prerequisite and successor lists and the internal names are read after the option list. Each save key (options
  1260 to 1263 and 1295 to 1299, paths of save name IDs) is identified by the last name of its path
  (`focus_count`, `complete_count`, `is_complete`, `state`, `from_memcard`, `time_played`, `suck_value`).
  - On the disc the job keys are 1260 time played, 1261 difficulty help, 1262 play count and 1263 completion. This
    differs from the order missions.md 2 gives, so the names decide.
- **Progress.** The live block is `save::sly2::Progress`, and it is the only saved state. Task states, play and done
  counts, job play counts, completion, timers and help are written into it as they change, along with
  `widCurrent`, `episodeCurrent`, `episodeBest`, total and per-episode play time, and the episode's
  `percent_complete`.
  - The episode's group is the `episode` group's child chosen by the level table's episode byte, for example
    `episode/nightclub` for episode 1.
  - The current job, current task and checkpoint task are not saved. A world change carries them with the job timer
    and help (`Carry`, returned by `detach` and given to `attach`).
- **Restore** (missions.md 7, 7.1). The tasks go in prerequisite-first graph order (`Graph::prerequisite_order`).
  The saved states are read, and a restarted task that was available without its
  prerequisites goes back to locked. A task with no saved state is available if it has no prerequisites, otherwise
  locked; the restore does not propagate, so a saved locked task stays locked even when its prerequisites are met,
  as in live play (successors are re-evaluated only when a task becomes done or closed). An earlier fixed-point
  pass opened such tasks: task 1776 (`t1_recon_brawl`) came back available after a save and continue. Every task's
  switches are then applied for its state, and every job's load-time switches (1255)
  for the job's state (0 not begun, 1 current, 2 complete; our choice). The current job, task and checkpoint task
  come from the carry (session memory; none after a card load). On every world start a task with option 1273
  restored as available replaces the remembered task, the last in graph order winning. The remembered job then
  begins again and the task becomes current (which begins its own job when that is another), the carried timer and
  help go on, and every task is saved again. Option 1272 acts only on state changes outside the restore. Sly 3
  has no 1273; its own world-start pass (`game::sly3::jobs::attach`) follows.
  - A queued task is requested forced. A new game queues task 1583, which lies past the attract-mode tasks (our
    choice).
- **Task rules** (missions.md 4):
  - requests go one step up or from 1 to 3, a forced request skips the checks, and a closed task never changes;
  - a refusal sends task event 0x27 to the job;
  - done or closed raises the prerequisites, and done tasks of another job close;
  - successors are re-evaluated, and option 1272 makes a successor current at once;
  - switches are limited to their row, and groups 4 and 5 are "became" and "stopped being" current;
  - the marker (1279) is present only while its task is available;
  - the percentage counts closed tasks among those with successors (1 to 99 unless none or all);
  - outside a job, a done task whose successors all belong to jobs asks for an autosave.
- **Jobs** (missions.md 5):
  - a job begins when its task becomes current;
  - the timer runs only while the controller was touched in the last 10 s;
  - on completion the screen is reported, the last task closes (unless 1242), the job ends, an autosave is asked,
    and the next task is requested, else the job's exit fires;
  - ending saves the timer and help, shifts `suck_history`, and resets the hub respawn point to 393;
  - a restart at the checkpoint makes the checkpoint task current and asks for its world at its point.
- **Help** (missions.md 6): +0.1 on task events 0x10 and 0x1D, −0.2 the first time a task of the job is done,
  clamped to 0 to 1. During a job the value is the job's own, otherwise the mean of `suck_history`.
  `Sly2Level::difficulty_help` follows it, as does `Sly2Level::job` for operations 100 to 102.
- **Events.**
  - Task events from operation 139, the props and volumes (`Sly2Level::task_events`) and the job system are
    broadcast as script event 17 (event, object) to the current job's available tasks, then the current job.
  - A task that becomes current gets script event 19 and one that stops being current gets 20. A state change gets
    22 before and 21 after. A job gets 19 when it begins and 20 when it ends.
  - Requests from props and volumes (`World::shared.task_requests`) are applied every frame.
- **Script methods**, as script ID → stream ID:
  - task 1104 → 1280 requests a state `(state, by)`, and 1105 → 1281 does the same forced;
  - task 1284 raises script event 23 on the task, 1290 to 1293 force state 0 to 3, and 1294 makes the task
    current;
  - job 1067 → 1238 counts a failure (help +0.1; the job goes on), 1068 → 1239 restarts at the checkpoint (every
    job's handler for event 16 calls it), 1240 ends the job, and 1250 resets its tasks' play counts.
- **Worlds** (`flow`, level-flow.md 5 to 7):
  - Exits (class 26) take their destination and movies from the file records after their collision mesh and tree
    (classes/paths-and-volumes.md 6), read in order. Reading them back from the body's end misplaced the
    destination whenever a movie record's last byte equalled a smaller count (exit 150652 gave `0x80642` for
    `0x39`, exit 1329 a garbage identity for episode 1's hub), so no row was found and the intro never ended.
  - An exit fires when the player enters its volume box after having left it (`behavior::sly2_props::volume_box`).
    Task 1278, job 1259 and the scripts' 786 also fire exits.
  - Firing applies the exit's (task, state) pairs (788) and asks for a load: row, point (779, default 393), wipe
    (780) and up to 4 movies.
  - **Timing** (level-flow.md 5.5): only an **armed** exit fires; firing one in any other state does nothing
    (`fire_exit_id`, the scripts' 786). A task's or job's exit (1278, 1259) is *wanted* (`want_exit`): it fires
    now if armed, else as soon as its own updates arm it (an exit whose volume is not read counts as not entered).
    Firing does not load: the request waits in `Jobs::exit_pending` for the option-785 delay and is made in a later
    update (`Jobs::step_exit`, from the Sly 2 session's `follow_load_request` on the real clock), while the game is
    paused; a firing while one is pending or requested is dropped. The wipe-out is not drawn yet, so the load
    follows the request at once.
  - **Becoming current** (Sly 2, missions.md 4.2): the previous task stops being current; the new one is current, its
    checkpoint remembered and its job begun; then its play count, event 0x23, switch group 4, goals and prompt,
    and event 19 to its script; only then its exit (wanted, as above).
  - **Row 14 and the door to row 15** (2379): a script's 786 on 2379 right after the world started fired it and
    loaded row 15 (whatever task was current, so it looked like task 2414's doing). 2414 has no exit; with the armed
    rule the call is ignored, as in the game.
  - `arrive` finds the last class-42 point answering to the ID (its own, or 393, 394 or its argument by options 790
    to 792) and places the player there. It then applies the point's lists: 793 a state-machine goal (object,
    machine, goal, instant; the field order is our inference), 794 a task-state request, 795 a move of an object to
    a target. It resets the exits, sends script event 5 to the point, and broadcasts task events 26 and 5.
  - Warp points (class 41) move the player with their method 778.
- **Safe house** (`shop`):
  - the Buy page lists open, unowned items 7 to 42; buying pays the price, sets the flag and sends task event 59;
  - the Sell page lists loot held with a value, and selling one adds its value;
  - coins are capped at 9,999;
  - the job help lists open jobs with a check mark when the last task is done, and up to 4 goals for a job.
- **Notices:** the "job complete" screen and the autosave are reported as `Notice`s; the session shows them
  (`crates/game/src/sly2/screens.rs`, `ui::sly2`). State-machine goals go to `game::sly2_anim` through
  `Jobs::machine_goals`.
- **Session** (`crates/game/src/sly2/progress.rs`):
  - every loaded row gets the system attached with the carried block and arrives at the pending point;
  - a load the system asks for is performed after the frame;
  - `new_game` (row 0, point 393, task 1583), `continue_game` (the saved episode's hub, or the menu world at 100 %)
    and `save_game` go through `save::sly2::Sly2Store`.

Hooks, each marked `Sly 2 hook`:

- `engine/Cargo.toml` depends on `save`;
- `game/mod.rs` declares `pub mod sly2_jobs` and runs `sly2_jobs::step` after the scripts when a system is attached;
- `world/sly2/mod.rs` adds the `Sly2Level::jobs` field;
- `script_host.rs` adds the `call_action` pre-hook;
- `crates/game/src/sly2/mod.rs` adds `mod progress`, the pending state, attaching after `load_row`, and following
  load requests in `update`;
- `crates/save/src/lib.rs` declares `pub mod sly2`.

Tests:

- unit tests (`sly2_jobs::tests`) of the restore, the request steps, a job from beginning to completion with the
  help, the next job, close events, a restart at the checkpoint, the carry over a world change, option 1273 after a
  load, and the script methods;
- the disc test `tests/sly2_jobs.rs` (`SLYNX_DISC_SLY2`):
  - the tree is 5,461 records, layout 20,632, checksum `0x2767B4`;
  - a new game in row 0 makes task 1583 current in job 1671 (`m0_intro`), with operations 100 and 101 filled;
  - a task request completes the task, opening its successor and counting it done;
  - coins and an item are set, the progress is saved to a slot and loaded into a fresh world with every state back
    (the current task only through option 1273);
  - exit 1733 of row 3 asks for row 2 at point 393, and the hub is entered there with `widCurrent` 2 and
    `episodeCurrent` 1;
  - in the hub, buying (refused, then paid) and selling, episode play time, and no host errors in any of the runs.

### Sly 2 state machines (`anim::sly2_machine`, `game::sly2_anim`)

Written from `specs/sly2/classes/animation.md` 2, `animation.md` 8, `options-by-class.md` 2 (options 73, 74, 106,
368) and `dialogue-and-voice.md` 4, with Sly 1's run rules (`../sly1/scripts.md` 9).

- **Record** (`anim::sly2_machine::MachineDef`). A class-111 body is read after its member list: the states (state
  ID, object; −1 and 32 mean none), then the transitions (from, to, flags, an unused word, a probability, a clip).
  A transition whose clip is not a member is dropped. All 2,603 machines on the disc read exactly to their option
  list: 16,127 states and 28,766 transitions are kept.
- **Run** (`MachineRun`). A goal different from the state starts the first step of a shortest route (two-way
  transitions walked backwards). Among equal first steps the run picks by probability, or the last one when all
  are 0. A step lasts its clip's duration; one without a clip is taken at once; with no route the goal is cleared.
  A goal set "instantly" jumps there. The transition groups (flag bits 2 to 12) are not used yet.
- **Playbacks are objects** (`game::sly2_anim`, in `Sly2Level::anim`). Applying a machine (368) or a clip (106)
  makes a run-time object of class 136 or 134, the classes the option results name (`0x2088`, `0x2086`). Option
  74 on a target finds a machine's playback by the machine's ID, and 73 a clip's.
  - A machine with no playback on the target gets one at its first state when it is looked for (our choice: the
    scripts set a goal on what 74 returns at once).
  - Machine playback options: 372 goal (the scripts' 478), 375 state, 376 goal read back, 371 target, 377 speed, 379
    jump to a state, 380 remove. A jump walks the route at once, entering every state on the way.
  - Clip playback options: 116 clip, 117 target, 118 time, 119 speed, 123 seek (mode 0 set, 1 add, 2 from the end;
    time; speed), 124 remove. Script ID 236 is 123 on clip playbacks and 379 on machine playbacks.
  - Option 106's flags (animation.md 7): 8 loops, else 16 plays back and forth, else 32 holds at the end; with none
    of them the playback ends and is removed. Flags 1 (ease), 2 (start events) and 4 (snap to the start pose)
    concern the pose and the clip events, which are not applied here.
  - Events (scripts.md 6): a playback runs its clip's or machine's module. The script host gives the interpreter
    that module on the object's first event (`ScriptHost::module_of`, a marked hook in the script crate). A playback
    gets event 2 when applied and 3 when removed; it is destroyed on the next step, after event 3 has run. A machine
    playback gets event 8 (from, to) on every state change, its first state (from −1) included; events 14 and 15
    are not raised.
- **Goals from elsewhere:**
  - the job system's goals (task option 1288, arrival option 793) go through `Jobs::machine_goals`;
  - voice lines' timed records reach the speaker (the session's `cues.rs` from the talk's `fired` list): targets 0,
    1, 2, 4 and 5 set goals on its machines 1548, 1549, 1550, 1551 and 1552 (5 is the mouth), and target 3 sets
    `Sly2Anim::eyes`.
- **For the `engine::anim` owner:** the clips are not applied to the targets' transforms yet.
  `Sly2Anim::playing()` lists (target, clip object, local time) every frame for the animation system to evaluate
  (`formats_sly2::anim::Clip` on the target's transform list), and `Sly2Anim::eyes` holds each speaker's eye
  closure. State changes are also logged in `Sly2Anim::entered`.
- **Hooks** (each marked): `anim/mod.rs` (`pub mod sly2_machine`), `game/mod.rs` (`pub mod sly2_anim` and its
  frame step after the job system's), `world/sly2` (the `Sly2Level::anim` field), the Sly 2 host (playback
  options and methods), and `crates/game/src/sly2/talk.rs` (the `fired` list).
- **Tests:** unit tests of routes, choices and a run; the disc test `tests/sly2_anim.rs`, which checks that every
  machine reads to its options and that the hub's safe-house machine 27339 walks to its computer state 10. Sly, Bentley
  and Murray each have all five speaker machines, and take a mouth goal and an eye value.
- With playbacks answering options 74 and 368, and nil and "no value" stored as no object and as nothing, the
  90-frame runs of all 43 worlds go from 4,334 script errors to 49; with seeking and the playback events, 44.

### Sly 2 job screens (`ui::sly2`, `crates/game/src/sly2/screens.rs`)

Written from `specs/sly2/user-interface.md` 2, 5.4 and 6.3.

- Screens go through the show, idle and hide phases on the real clock. The label lengths are in the screens'
  pictures, which are not drawn yet; 0.6 s and 0.3 s stand in for them (the prompt's labels).
- **Job complete:** shows each part of the job's screen (option 1258) for 2.5 s or until Cross (our choice), then
  hides. The game pauses meanwhile (the clock's rate is set to 0).
- **Autosave:** at an autosave notice the session stores the timer and help and calls the platform's saver. The
  Switch program saves to slot 1 through `Sly2Store`. The saving screen (1492) shows during the save and for 1 s
  after.
- **Job help** (1248) opens from the pause menu.
  - Page 1 lists the open jobs with a check mark; Up and Down move, and Right or Cross opens a job.
  - Page 2 lists its goals; Left goes back.
  - Circle or + closes it, and the game pauses while it shows.
- **Pause menu** (880), opened with + (Start) during play: Keep Playing, Save Game (when a saver is set), Job Help
  (inside an episode, with screen 1248 in the world), Abandon Job (while a job runs), Exit to Episode Menu (ends the
  job and loads row 1), Quit Game (ends the session). Triangle or + closes it; the game pauses.
- **HUD:** the gauge from `Sly2Level::hud` (the gang writes the current character's vitals; `game::sly2_hud`), the
  coins of the progress block, and prompts. Prompts are the prompt object's methods 1300 (show) and 1301 (end, our
  inference), queued by the host in `Sly2Hud::prompts`. The talk's subtitle shows in its speaker's colour.
- **Drawing:** the session's 2D layer (`render::ui2d` through `UiLayer`) is made with the level's resources. Its
  glyph sheet is the two fonts of object 884, read once (`crates/game/src/sly2/layer.rs`, `ui::sly2::font`).
  `Sly2Session::ui_draw_list` lays out the HUD, subtitle, job screens and pause menu with the world's strings; the
  frame draws them before rendering. See `docs/ui.md` ("Sly 2").

### Sly 3 worlds (`world::sly3`)

`World::load_sly3(bytes, &option_table, Sly3Options { slot, context, info, max_depth, multipliers })` loads a
decompressed Sly 3 world into the same columns, built like `world::sly2` from `specs/sly3` (world-file.md 6,
object-stream.md 2.3, transforms.md, classes/placement.md). What only Sly 3 has is in `World::sly3` (`Sly3Level`).
Sly 2's hooks are shared, not forked: the `World::sly3` slot sits beside `World::sly2`, and `World::sly1_meanings()`
(false for Sly 2 and Sly 3 worlds) replaces the `sly2.is_none()` checks before Sly 1 option meanings (generic
option effects, option 2, option-23 animations, live script options). Options reuse Sly 2's `Decoded` and
`args_of` with Sly 3's value sizes (`world::sly3::options`).

```rust
let mut disc = formats_sly3::Disc::open_path(path)?;
let bytes = disc.read_world(slot)?;
let opts = Sly3Options { slot: Some(slot as i16), multipliers: disc.tangent_multipliers, ..Default::default() };
let world = World::load_sly3(bytes, &disc.options, opts)?;
let game = Game::new(world, Progress::new_game(), Systems::null(), GameConfig::default());
```

- **Groups.** Shared groups are created where they are stored. Others are created once per class-8 placement
  naming their group id, under the placement, up to `max_depth` (8). Mode-2 placements (spawners) create only the
  placement object.
- **Placements.** A copy placement's extra objects are created with the copy. A fresh placement's data is skipped.
  Placements past a group's copy count after option set 0 are counted (`LoadStats::over_copy_count`).
- **Selection.** Mode-1 records whose world filter or conditions fail in the context (default: the slot and option
  set 0's condition) are left out with their subtree. Modes 2 and 3 skip IDs already in the group or copy.
- **Options.** Values go to `OptionStore`, actions to `Sly3Level::actions`, and option 27 removes the object.
  - A bind applies to the placement (target 7), the copy's first object (8), or the copy's object with the target ID.
  - Grouper objects start out of the world.
- **Transforms and columns.** These work as for Sly 2.
  - The per-class index is widened to 256 classes.
  - Effect components are not objects.
  - The module column is the program-wide module the record's script index names in its own group (the group's
    first module plus the index, as `script::Program::from_sly3_bodies` numbers them; −1 for none). The index is
    also kept in `Sly3Object::script`.
  - Scripts (specs/sly3/scripts.md): `world::sly2::program` builds a Sly 3 world's program from its group bodies,
    and `configure_interpreter` passes the option table with `set_sly3_tables` (no built-in table: the spec's argument
    rules equal it). The game gives the option map read with `OptionMap::from_sly3_executable`. Hooks marked
    `Sly 3 hook` / `Sly 3 script hook`: `world/sly2/mod.rs` (`program`, `configure_interpreter`) and
    `world/sly3/load.rs` (`first_module`, `module_of`).
  - The Sly 3 host's searches treat a placement (class 8) as its copy's root, as Sly 2's do (assumed for Sly 3;
    `script_host/sly3.rs`, `sly3_copy_root`).

Tests: `tests/sly3_worlds.rs` (skips without `SLYNX_DISC_SLY3`) loads all 39 worlds. It checks per-class counts, IDs,
records and world matrices against an independent walk of `formats-sly3`'s records. It also checks persist keys and
groupers, and runs 90 deterministic frames with and without scripts (the executable's option map). With scripts,
14,792 objects in the 39 worlds are attached to modules, and no world has a script error, the host's or any other
(before the placement rule, 810: three worlds setting option 133 on placements). No keyword, form or operation is
unknown.

### Sly 3 behaviours (`behavior::sly3`)

Sly 3 runs Sly 2's behaviour engine for its guards, sensors, props and pickups, so `behavior::sly3::attach` (called
from `Game::new` after the Sly 2 attach, one marked hook) gives Sly 3 objects the Sly 2 behaviours unchanged. Before
a behaviour is made, the options whose meaning carries over are copied from their Sly 3 IDs to the Sly 2 IDs the
behaviour reads (the Sly 2 IDs are cleared first; `sly3::aliases`):

| Sly 3 class | Sly 2 behaviour | Options (Sly 3 → Sly 2) |
|---|---|---|
| 58 guards and swarmers | `Sly2Guard` | 937 → 254 hit points, 265 → 233, 309 → 292 and 310 → 293 (ranges), 329 to 332 → 312 to 315 (sight), 344 → 327, 349 → 333 |
| 96 lasers | `Sly2Laser` | 508 → 455 |
| 15 detectors | `Sly2Detector` | 395 → 345 |
| 93 contact triggers | `Sly2Pad` | 459 → 413, 468 → 419 |
| 111 reactive props | `sly3::stages::Stages`, over Sly 2's prop events (`sly2_props::Prop`) | 1128 to 1143 read as 1030 to 1045; 53 and 1125 read by `Stages` itself |
| 21 trigger shapes | `Sly2Volume` | 478 → 443, 491 → 441; lists 480 → 432, 483 → 433, 489 → 440 |
| 103 coin, 104 task item, 105 medicine, 106 pocket prize | `Sly2Pickup` (classes 91 to 94) | 964 → 902, 970 → 907 |
| 97 barriers | `sly3::interactables::Barrier` (contacts) and Sly 2's `barrier_blocks_characters` | 513 → 458; lists 510 → 456, 512 → 457 |
| 101 water | `Sly2Water` (its box through a marked hook, `interactables::solid_box`) | 930 → 874 [I] |
| 139 noise templates | `sly3::devices::NoiseTemplate` (method 1189) | 1184 to 1188 → 1090 to 1094 |

Typed lists are kept by the Sly 3 loader as the level's actions (`interactables::lists` reads them); `attach` adds
them as values of the Sly 2 options (`sly3::list_aliases`).

Sly 3's own behaviours:

- **Bouncers** (94, `devices::Bouncer`): contact → state 1; after more than 0.05 s state 2 launches what touched
  it toward option 496's object or the local point (0, 0, 300), on the arc of `devices::ballistic` (α = θ + 0.75
  (π/2 − θ); v = (d / cos α) √(|g| / (2 (d tan α − h)))), then plays clip 497. Launches go to
  `World::shared.launches` (a marked field) for the game to apply: a character's jump kind 3
  (`gang::Character` velocity), a guard's own launch.
- **Safes** (80, `devices::Safe`) hold their tumblers (option 1610, through the tumblers' placements; at most 6).
  The combination (1606) fills the wanted positions from the last tumbler backwards. States 0 idle, 1 scrambling,
  2 in use (method 1605), 3 leaving; in use, stick left / right picks a dial (sound 54 past the ends), down / up
  turns it (state 0 / 1, waiting until it rests), Circle confirms (sound 62 when wrong), Triangle leaves; with 1608
  the safe opens as soon as the dials match. Methods 1611 and 1612 reset and snap. `devices::Tumbler` is the
  ten-position dial (states 1853 + position).
- **Use points** (33, `interactables::UsePoint`): radius 1163, command script 1164, (task, state) pairs 1170;
  tracks the playable character within the radius.
- **Treasure maps** (153, `interactables::TreasureMap`, data and helpers): the overhead view height 1901 (5,000;
  4,000 in row 31), screen 1902, arrival radius 1903 (400; default 500), the eight trail markers 1904, the eight clues
  1905 (riddle, plain hint), the script 1906. `reached` is the full 3-D distance within the arrival radius; `view`
  eases the pan with (1,500, 700, 0.5) toward stick × ½ × the view height and puts the eye that high above the player
  plus the pan, looking down. One pace is 200 units (`MAP_PACE`). The compass (125: needle 1894) is data only.
- Answers: detector option 390 links its spotlight gun; option 937 is the maximum hit points, 1,000 and above
  effectively unkillable (`UNKILLABLE_HIT_POINTS`); option 469 is probably a state-machine goal on trigger.

Marked hooks in the Sly 2 behaviours: the playable classes (52 to 54 on Sly 3 worlds, `character_classes`), the
pocket row (`pocket_row`), and `World::find_sly2_id` falling back to the Sly 3 IDs. Guards fill their pockets from
`World::shared.pockets`, which the game sets from `gang::sly3::pocket_table`.

Not attached: carry-use points 34, treasure stands 35, hiding spots 25 (shapes; the Sly 2 barrel's hit reaction does
not fit them), set pieces 37, hooks 38, and the marker factories 127.

**Combo definitions** (`gang::combo`): class 148 children of a character (938 under Sly). `ComboSet::from_world`
reads them (button 1659 as pad bits, priority 1667, window 1668 else 0.35 s, clips 1673 / 1676 / 1679, speed factors
1680 / 1681, abilities 1683, the rest raw); `Runner` is off, attack, attack while moving, follow-up after a hit,
recovery. With definitions set (`Character::combo_defs`), Sly's cane presses start or continue the runner, he is in
`sly::COMBO` (Sly 3's state 23), `ComboClip` names the clip and `Character::combo_hit` plays the follow-up.

Disc tests (`tests/behavior_sly3_disc.rs`): the per-class record and world counts of the specs over the 39 worlds
(class 93 occurs in 15 worlds against the spec's 14; the 24 records match), the attached behaviours and the guards'
hit points (40, 70, 100, and 1,000 and 100,000,000 on a few nested templates), 90 deterministic frames with
behaviours on every world, and the combo definitions, barriers, use points, trigger lists, safes and maps.

### Vehicles and minigames (`behavior::vehicles`)

Driven machines and minigames of Sly 2 and Sly 3 (specs/sly2/vehicles-and-minigames.md, specs/sly3/vehicles-and-minigames.md),
attached by `behavior::vehicles::attach` after the Sly 2 and Sly 3 attaches (one marked `Vehicles hook` in
`Game::new`) to objects with no behaviour yet:

| Module | Sly 2 | Sly 3 |
|---|---|---|
| `turret` | 69 | 68 |
| `hack` (ship, enemies; docks by class) | 72, 73 (75) | 74, 75 (77) |
| `car` | 77 combat car (108 ammunition) | 81 truck, 85 remote cars |
| `air` (player and computer flight, shots, 7.2 to 7.2.2) | | 82 biplanes |
| `craft` (raft and jolly boat 7.3; swimmer strokes and states 7.4.2; ships' sailing records and throttle polar 7.5.2) | | 83, 84, 87, 88 |
| `dance` (scoring, director) | 121 | |
| `boss` (hit points 254/255, block 256 to 258, busy 231/1350) | 59 to 67 | |

**For the game owner and the Sly 3 behaviours owner:**
- A machine reads the pad only while `World::shared.driving` names it (`Vehicles hook`). The sessions set it with
  `Sly2Session::drive(Some(class))` / `Sly3Session::drive(Some(class))`, which take the first **active** object of
  the class, and clear it with `drive(None)`. While it is set the gang players (`game::sly2::gang`,
  `game::sly3::crew`, marked hooks) get an idle pad. Jobs that put the player in a machine should call `drive`.
- Camera: `drive` also sets `World::shared.camera_follow` (the camera follows the machine); a driven turret sets
  `World::shared.camera_mount` to its mount (option 1008, else itself; no eye offset [I]) and clears it when no
  longer driven (`camera::sly2`).
- **Jobs** (`vehicles::shots::follow_job`, marked hooks after the job step: Sly 2 in `Game::frame`, Sly 3 in
  `Sly3Session::update`): when a job begins the machines already active are noted; the first machine of a
  driveable class that becomes active while the job runs (a task's switches or script brought it in) is driven and
  followed by the camera; when the job ends the characters are played again. On the disc, Sly 2's `t7_robot_war`
  brings the combat car in (its switches), `t2_turret_attack_chopper` the turret (a script), and the hacking ship comes
  by the station task's script (its event-19 handler starts sequence 2410, whose command 670 adds the ship's
  placement; vehicles-and-minigames.md 10.3). `Sly2Session::start_task(name)` / `Sly3Session::start_task(name)`
  request a task forced (tests and the smoke run).
- **Visibility volumes**: the driven machine updates even outside the player's Sly 2 visibility volume (a marked
  exemption in `Game::update_objects`; the hacking ship flies at z ≈ 25,000).
- **Scripted machines** (`vehicles::flight`, Sly 2 only, scripts.md 5): the pad object (class 137, script ID 810 of a
  player object) holds the frame's sticks and buttons for the object in control and nothing for others; a machine
  (class 50) flies by the velocity its script sets (RC chopper), against the collision world; a launcher (class 112)
  sends an object by method 508: missiles (81) straight at the target, 82 along its own axis, the rest on a
  ballistic arc through the target. The Sly 2 turret fires only through its own script (machine 28576, launcher 9070,
  the heat rule), so a native shot per press is gone; Sly 3's turret keeps its native fire. *Stand-ins* [I]: a
  machine's radius 60, the meaning of constraint form 5, a flight's life of 6 s, a character reached within 80.
  Operation 2 multiplies vectors and matrices from left to right, a matrix moving the vector as a point (Sly 2 and
  Sly 3; scripts.md 4.2). *Not done*: class 82's homing, the launch
  spin (549), option 410.
- **Projectiles** (`vehicles::shots`, `World::shared.vehicles`, one marked step after the game-clock pass): Sly 3 turret
  shots fly along the barrel at the missiles' default speed (800), Sly 3 biplane shots at option 1703's speed (Sly 2 has no biplane), and combat-car shots on a 45° arc whose
  speed is solved for the distance to the target under gravity (1,750, clamped to 200 to 2,000 [I]); the homing
  limit is 1,500. Each shot hits what lies within its blast radius (200): guards (`Notice::Hit`), the gang's
  characters (a contact of kind `0x100`, 10, through `World::shared.gang_hits`) and other machines (`Notice::Hit`)
  (specs/sly2/vehicles-and-minigames.md 10.4). No projectile objects are spawned: the Sly 2 and Sly 3 sessions draw
  each shot as a placeholder streak (`game::shot_marks`, see docs/renderer.md), since no spec names a projectile
  mesh or effect the port can draw yet.
- **Results to the task** (10.1, 10.2): the hacking ship (100 hit points on the disc) queues task event 15 for a hit
  it survives and 16 when destroyed, which the job's macros answer by resetting the hack and restarting it; a
  killed enemy queues 24; docking queues 57, which no script handles (the hack ends through the dock's sequence).
  The dance director (class 121) reads its early and late windows (options 1344, 1345; 0.2 s on the disc), the
  penalties (1350 to 1353) and the mean count (1348); the sequence (class 114) passes it the commands 699 (state),
  700 (a beat: music time, button, move, dancer) and 701 (a dancer's default move). It queues task event 52 when a
  beat passes, 53 on each press and 54 on each score; option 1354 is its state, 1355 the mean score (the jobs fail
  the dance below −0.75 themselves) and 1356 clears the scores.
- **Sly 3**: no task of the machine worlds brings a machine in (tried in o_quarry, h_dogfight and p_ext); they come
  with command scripts or world changes, so the Sly 3 smoke stages drive the machines already there. For the Sly 3
  session owner: `Jobs::force_state` panics on a Sly 3 task index (`states` shorter than `graph.tasks`, found with
  p_ext's 109 tasks). A destroyed Sly 3 hacking ship is not reported to the jobs yet (they live in the session).
- The Sly 3 safe (80) stays `behavior::sly3::devices::Safe`; the lock (79) has no rules in the spec; Sly 2's class-50
  machines (RC chopper, tank) are flown by their scripts (`vehicles::flight`).
- Working assumptions are marked [I] in each module: smoothing and drag values not in the spec, damage per hit,
  the swimmer's water drag, the ship's wind angle (0) and rudder easing, biplane firing zone and ammunition.

Disc tests (`crates/game/tests/vehicles_disc.rs`): each machine type, after one settling frame, driven through the
session for 120 frames, moves when active, deterministically (active at load: the truck, the raft, the swimmer); and
the three Sly 2 jobs above hand their machines over when their task is started, the machines move under the pad and
the turret's script fires while R1 is held. The smoke routes end with the same machine stages (`SLY2_VEHICLES` started
through their jobs, `SLY3_VEHICLES`; "job", "driving" or "no active machine" in each stage's name).

### Sly 2 clips and skinning (`anim::sly2`)

These cover points 4 to 6 of `docs/formats-sly2.md` ("What `engine::anim` would need for Sly 2"). Points 1 to 3 are
`anim::xform`.

- `ClipPlayer::start(&clip, time, speed, Wrap, &mut fired)` starts a playback. The caller chooses the wrap mode,
  since Sly 2 clips do not store one: `Once`, `Loop`, `PingPong` or `Hold`.
  - `advance(&clip, dt, &mut fired)` fires timed events as their frame is crossed, in either direction.
  - A type-5 event jumps to its frame at its speed. This gives the explicit loop of animation.md 7.
  - Starting fires the apply list, and `retract` fires the retract list.
  - Fired events are reported as `Fired::{Apply, Timed, Retract}`. No Sly 1 event meaning is applied.
- `SkinPalette::new(&mesh.bones, mesh_bind, |object, reference| bind_world)` gives one matrix per bone,
  `W_bone · W_bone,bind⁻¹ · W_mesh,bind`.
  - `matrices(&mesh_now, |bone| world_now, &mut out)` computes them each frame. A bone that does not resolve uses
    the mesh transform.
  - `blend(&matrices, &weights, vertex)` mixes a vertex's slots at `w / 255`.
  - The weights come from `formats_sly2::geometry::Group::weights(data, bones)` (`SkinWeights`).

### Gang and crew clips (`anim::sly2_gang`, `anim::sly2_pose`, `anim::sly3_pose`)

Written from `specs/sly2/characters.md` 1.1, 1.2, 5.3, 9 to 9.3, `specs/sly2/animation.md` 2 and 8,
`specs/sly2/camera.md` 2.1, and `specs/sly3/characters.md` 5 and 12.

- **Tracks** (`sly2_gang::Track`, `Motion`): per character, the state's motion is a gait (two clips, weight `1 − u`
  and `u`, both at the same phase of a cycle of `(1 − u)·T₀ + u·T₁`), a clip once (holding its end), a loop, a clip
  at a given time, or a looping blend of up to five clips (`Blend5`). A new motion cuts (the specs give no
  cross-fades); gait to gait keeps the phase. Events start overlays that play once over the state until they end or
  the state changes (Murray's throw 490, landings, Sly 3 chair melee clips, the paraglide's opening clip); the
  crossbow swing's overlay survives state changes. A gait's rate is the horizontal speed over its footfall-weighted
  speed (`Gait::speed(u)`, 0.5 to 2), so Sly's run plays at 832 / 640 = 1.3.
- **Sly 2** (`sly2_motion`, `GangClips::drive`): run and move gaits 125/126 and 276/277, Murray 416/414, 489/488,
  482/483, Bentley 416/414, 489/488 and 588; air attacks 190/191, pickpocket 280, Knockout Dive 189, juggle strike
  196, dodge 281 (left) / 282 (right) by the gang's dodge side; Murray's punches by `combo.index`, flop 417, slam 492,
  pick-up 452, charge 441/443, Turnbuckle 509; Bentley held 522. Clips are found with `find_sly2_id(id, character)`
  and must be class 109.
  - **Jumps** (1.2): a launch plays the take-off set (Sly 152/156/155/153/154, Murray 590/594/593/591/592, Bentley
    590/594/593; Sly's double jump the second set 160/164/163/161/162) at the launch's time, from index 0; within
    0.15 s the first frame with the stick past 0.5 picks forward (< 1.0996 rad), back (> 2.0420), else left or right
    (`sub_kind`), swapping the clip at the same time. A plain fall plays take-off 0. A missing clip falls back to
    index 0 of its set, then take-off 0. Landings 158 (Sly), 478 (Bentley).
  - **Blends** (9.1.1): Stealth Slide 259 / 260 / 261 by the yaw rate (`slide_weights`); the hook swing (`SwingBlend`)
    plays 165 / 166 / 167 at `(a·p, a·(1 − p), 1 − a)`, activity and pump eased toward the sub-state's targets
    (pumping ahead or back by the stick, coasting after a 0.25 s release or a 1.4 s hold), its time steered by the
    swing angle at most 3 per second (the gang has no swing pendulum yet, so the angle is 0: the middle time); Bentley's crossbow plays
    pair `2·mode + side` from 560 (mode 0 standing, 2 near an object ahead, else 1; side 1 when his weapon marker,
    object 580 on transform 52, is on his left in the current pose, `weapon_side`) at weights `1 − u`, `u` from the event.
  - **Standing** (9.2, `IdleRun`): the idle machine (Sly 124, Murray and Bentley 418, class 111 read with
    `MachineDef`) runs as a random weighted chain of one-shot clips from Sly's start 373 (the others: the first
    state); only transitions whose mask (flag bits 2 to 15) includes 8 or is empty are taken (no look targets).
    Without the machine: loops of 5543, 17782, 7602.
  - **Paraglider** (9.3): jump kind 19 plays 1518, then the glide blend 1519 (centre), 1520 (left), 1521 (right),
    1523 (forward), 1522 (back) by the stick (`sly3_pose::glide_weights`). `Sly2Poser::gliding` holds the gliding
    characters' slots; `sly2::skin::glider_mesh` marks Sly's meshes on transforms 3 to 8 as `SkinnedDraw::accessory`,
    drawn only while he glides.
- **The pose step** (`sly2_pose`): `Sly2Poser::driven` (`Driven { target, clips: (clip, time, weight), lock_root }`)
  is filled by the gang player each frame and evaluated before the scripts' playbacks (which then win), with
  `XformRig::blend_channels` (weighted sums by transform kind, Euler angles unwrapped to the first member's).
  `lock_root` holds transform 1's x and y at the loaded value (the gang moves the object). Poses are written as
  `B₀⁻¹ · W_i` (transform 0's loaded local matrix), the loader's convention. Driven blends fire no clip events.
- **Lens**: a clip's extra-curve records of kind 0 that name a camera object (class 44) are its focal length (151 on
  the disc, all kind 0, 15 to 220). `Sly2Poser::fov_of(slot)` gives `2·atan(17.996 / f)` clamped to 0.01 … 3.0;
  `camera::views::camera_object_view` prefers it over option 1054 (a marked hook). A camera no clip has driven keeps
  its option.
- **Sly 3** (`sly3_pose`): `Sly3Level::poser` (`Sly3Poser`, a marked hook in `world::sly3`) with `version_of`, filled
  by `CrewClips::drive` from the Sly 3 session's crew player, which also runs the step. Clips are looked up by ID in
  the character's own group (`Sly3Poser::clip`).
  - Standing: the idle machine (172, 451; class 132 read with Sly 2's layout) runs as Sly 2's `IdleRun`.
  - Moving (12.3): the full-speed gait (Sly 173/174, Bentley and Murray 449/447) at weight 1 in the run states, the
    stick-driven gait (307/308, 535/534) in the walk states, Murray's carry gait 528/529; rates as Sly 2's.
  - Jumps and falls by sub-kind (chosen at take-off, `sly2_gang::sub_kind`), missing clips falling back to index 0;
    dodge 312/313; the swing blend (213, 214, 215, as Sly 2's); the glide 1727, then 1728, 1729, 1730, 1732, 1731 by
    the stick (`glide_weights`); Sly's combo runner's clip at the runner's time; Murray's punches 457, 458, 468, 467, 244 (his
    table's records 5 to 9) by punch index, as Sly 2's; Bentley's chair melee clips.
  - The ledge hang (Sly 217, Murray 706) needs a ledge catch the gang does not do. `ACCESSORY_RECORDS` lists the
    flag-`0x20` records of 12.3; nothing of the crew is hidden, since the specs do not say which are state
    accessories.
- **Bad data**: clip lengths that are negative or not finite read as 0 (`sly2_pose::sane_length`, also in
  `game::sly2_anim`'s length cache), so the playback clamps cannot panic; the binocucom ignores a bad step and leaves
  an angle unclamped when its limits are not numbers; a timed move whose duration is not a number ends at once.
- **Session hooks** (marked): `crates/game/src/sly2/gang.rs` (`GangPlayer::clips`), `crates/game/src/sly3/crew.rs`
  (`CrewPlayer::clips`), and `sly2/skin.rs` (the parts' pose version also counts the Sly 3 poser's; accessories).
- **Tests**: unit tests of the tracks, directions, blends, fallbacks and state tables; `tests/pose_disc.rs` (both
  discs): every clip ID of the tables is a clip in the character's package or group, Sly 3's lookup tables hold
  them, the pose versions change and bones move over frames, transform 1 stays put, the idle machines play 9.2's
  chains, the glider shows only while gliding, and clip 642 gives camera 4332 the field of view of 15.

## The game application (`crates/game`)

`crates/game` is SlyNX itself: platform, engine, renderer, sound and frontend.

- `game::session::Session<B, R>`: the disc, the running `Game`, the renderer, the sound and the frontend.
  `load_world(index, warp, wipe)` reads, parses and starts a world, uploads it and arrives at the warp.
  `update(&input, seconds)` runs a frame (the pause menu stops the game clock), updates the renderer (changed
  instances, faded meshes, bone matrices, fog, darkening, the UI layer), feeds the sound engine and handles the
  world's requests: another world through a wipe (by descriptor identity or by name and warp), the default exit, a
  respawn at the last checkpoint, game over, a movie. `start_title()` begins the start sequence from Splash (the
  start-up logo movie, then the title with the last slot loaded); `continue_save()` is Start with a save loaded.
  Loading is synchronous behind the black screen. Dialogue picture panels (`CameraExtras::panels`) are drawn with
  `Renderer::set_panels`, 4:3 rectangles 0.3 of the screen high centred at their screen position (the size is a
  placeholder); the iris wipe (kind 1) is described below; the other kinds fade. In worlds without Sly the free
  camera stands in for the player (the world's
  *probe*). `SessionOptions` turns off wipes, the frontend, the follow camera, and the probe's triggering and
  collecting.
- `game::level`: one renderer instance per drawn submesh of every drawable. Meshes, textures and materials come from
  the world's `formats::scene::Scene`; materials follow textures.md 4 (unlit). Submeshes of mesh sets with bones are
  added with their influences (`add_skinned_mesh`); each frame their instances get the drawable's bone matrices
  (`LevelGpu::skin`, from `RenderScene::skins`) and a culling sphere grown to cover the pose. `LevelGpu::fade` hides
  the meshes the camera fades.
- `game::frontend`: the HUD from the progress (with the auto-save icon), the pause menu with its `PauseContext`, the
  title menu and the slot lists (new game, load, save, erase), subtitles, fade wipes, lightning tints, letterbox bars
  and the movie card, drawn with the `ui` crate's draw lists through `game::ui_layer` (the renderer's `ui2d` layer).
- `game::saving` (docs/save.md): the progress in the `save` crate's slots. `Session::set_saves(files)` takes any
  `SlotFiles` (`save::SaveStore` over the platform's file system: the PC's user folder, `SLYNX_USER_DIR`, or
  `sdmc:/switch/SlyNX/user/` on the Switch). Each frame `Saves::track` brings the slot state up to date: new keys,
  vaults, sprint results (`LevelRecord::best_elapsed`) and bosses go through the save session's events, which decide
  the auto-saves; bottles, checkpoints, difficulty, lives, charms, coins and play time are copied. Loading a world
  other than the one last saved auto-saves. `saving::restore` turns a slot back into a `Progress`. The title loads
  the last slot used. The first auto-save of a new game in a slot (or of a loaded slot that never accepted it) waits
  for the auto-save notice: the session calls `Menus::before_autosave()`, which opens prompt 20, and writes the save
  when `Action::Answer { prompt: 20, .. }` arrives. Placed pickups, broken breakables, defeated guards and played
  dialogues are not in the slot format and last only while the game runs.
- `game::movie`: `Request::Movie(identity)` through the `video` crate. `Session::set_movie_source(opener)` takes a
  function that opens the disc image again, so a movie streams from its own reader. While a movie plays the world
  gets no frames and no input; + skips it; the game resumes when it ends. Without a source, a movie table, the
  movie, or with a read or decode error, the request is dropped. With a sound engine the soundtrack goes to an
  `audio::pcm` stream (resampled to 48 kHz by the player) and the frames follow its clock (frames mixed); without
  one, or once the sound has run out, the real clock. Each new frame goes to the renderer's video layer
  (`set_video_frame`, `VideoLayer::show` letterboxed with `VideoLayer::fit`), with black bars drawn around it.
- Rendering also: the player's projected shadow (`level::player_projector` from options 43 to 48 and the shadow
  shader's alpha, its origin moved with the player every frame; the player's instances are casters, receivers by
  the mesh flags 0x01 and 0x02); the iris wipe (kind 1) as `render::iris::IrisShape` from the world's screen mask
  (`game::iris`, the five triangle sets coloured by shaders 1166 to 1170; none is an opening), centred on the
  player's screen position and scaled from `2 × width / 70` to `4 / 70` pixels per mask unit by
  `iris::iris_placement(player, u, target)` for the closing amount `u` (`IrisShape::set(centre, scale, u)`); dialogue picture panels (`set_panels`; the panel size and placement from HUD elements 26
  and 27 are with the renderer owner).
- `game::sly2`: `Sly2Session` on the player's Sly 2 disc. `load_row(row)` loads a world with `World::load_sly2` at
  its level row, runs it in a `Game` with its scripts (the executable's option map and built-in table) and draws its
  `formats_sly2::scene` build as static instances (`sly2::level`). The gang (`sly2::gang::GangPlayer`, a
  `PlayerSystem`): Sly, Murray and Bentley start beside Sly's drawn position and move through the world's collision
  (`collision_from_world`: each active solid's collision parts from `formats-sly2`, the characters' own left out;
  the drawn geometry when a world has none); each member's position goes into its world object and `World::player`
  is the played one; the d-pad switches (left Sly, up Murray, right Bentley) until the safe house and job tasks
  offer it. The follow camera (`engine::camera` with the spec's constants) follows the played character. Guards are
  the gang's targets; the gang's punches, crossbow swings, air attacks, flops and darts become `Notice::Attack` on
  the guards they reach, a pickpocket `Notice::Pickpocket`; guard attacks become hits on the played character; what
  is taken from pockets, and coins spilled by knocked-out guards, go to the gang's `Purse`. The characters are drawn
  by `sly2::skin`: their rigid meshes (body type 0; types 1 and 2 hold only hulls or streamed data) as renderer
  meshes with their bone weights (`add_skinned_mesh`), posed every frame by `set_bones` from the palette
  (`engine::anim::sly2::SkinPalette`) of the character's current transforms; meshes without bones follow their
  transform. The scene build's static draws of the characters are left out. Each part's bones are resolved once
  when placed, and a part is posed again only when its character's matrix or visibility changed or its pose
  version moved (the gang's clips, `anim::sly2_gang`, pose the characters every frame they animate): the Sly 2 smoke route runs at 0.29 to 0.73 ms per frame at the 95th
  percentile on the null backend (19 to 60 ms before, from a world search per bone per frame).
- `game::sly2::talk` (dialogue-and-voice.md): `Sly2Session::set_sound(engine, image)` gives the session a sound
  engine and the disc image again (`audio::sly2::Sly2Disc`); each loaded world's sound is installed
  (`WorldAudio::install`). `Sly2Session::start_sequence(h)` runs a sequence object's (class 114) dialogue commands in
  stream order, each waiting until done: play a line (`Talk::play`, voice and subtitle, quiet lines without),
  wait for the line, clear the subtitle, wait for a button (B, the gang's Cross); the other commands pass at once
  until their systems exist. `Sly2Session::subtitle()` gives the revealed text and speaker colour. What starts a
  sequence (a script, an event, another sequence) is not specified yet.
- `game::sly3` (first stage, new files plus the marked `Sly 3 hook` lines in `lib.rs` and `Cargo.toml`):
  `Sly3Session` on the player's Sly 3 disc. `load_slot(slot)` loads a world with `World::load_sly3` at its slot
  and runs it in a `Game` with its scripts (the executable's option map, specs/sly3/scripts.md).
  - It draws the `formats_sly3::scene` build statically with `sly2::level::upload_static`. Passes are mapped to
    the uploader's rule by `sly3::upload_pass`: 2 to 4 opaque, 9 blended, the rest not drawn yet.
  - It uses a fresh free camera above the middle of the drawn meshes. `Game::new` configures the first camera's
    lens from the world options by their Sly 1 meanings, which would be wrong for a Sly 3 world.
  - `with_sound(engine, audio_disc)` installs each world's bank and stream (`audio::sly3::WorldAudio`) and feeds the
    listener every frame.
  - `tests/disc_sly3.rs` checks that all 39 worlds load and render on the null backend, each one deterministic over
    60 frames, and that v_apt runs deterministically with sound.
  - Stage 2: the crew (`game::sly3::crew::CrewPlayer`, `engine::gang::sly3::Crew`).
    - **Arrival** (characters.md 2, level-flow.md 5): it matches the arrival id (`Sly3Session::arrival_id`, default
      424) to a checkpoint by OID. Checkpoints are class 40
      (`sly3::checkpoint_classes`, its range in the class table). If no OID matches, a point answers by alias:
      option 843 for 424, 844 for 425. Option 848 then places characters at markers. Without either it uses the
      world's first
      checkpoint; without checkpoints, the records' placements.
    - **Placement:** the current player is Sly, else Bentley, else Murray, placed at the checkpoint. The other core
      members stand beside it, where the spec removes them, so the d-pad can switch (left Sly, up Murray, right
      Bentley).
    - **Collision:** the in-world solids' `formats_sly3` collision parts, at their objects' matrices. Trees use
      the 32-bit `WideCollisionTree` (`TriMesh::new_wide`); three level objects' trees pass 65,535 nodes.
    - **Polygon surfaces** (the v_apt floor): a stored collision surface is a convex polygon in the plane of its
      three corners. Its edge list names the sides it shares with other surfaces, and their ends go beyond the
      corners.
      - The v_apt coffee-shop floor (surface 281, z −33) is a 10-sided polygon whose corners cover only part of it.
        Sly fell through the rest.
      - `formats_sly3::collision::with_polygons` (the shared `CollisionMesh::with_polygons`) adds each surface's
        convex hull, in its plane, of its corners and the ends of every edge naming it, its own and its
        neighbours', as a fan. The stored surfaces keep their indices for the tree. The crew's collision uses it.
      - Tests: `the_v_apt_floor_is_a_polygon_surface` (formats-sly3, the worlds.md vector) and
        `the_coffee_shop_floor_holds` (game).
      - Sly 2's collision has the same layout and may need the same.
    - **Camera:** the follow camera (`follow`, default on). With `follow` off, the free camera flies by itself
      (`FreeCamera::follow` false); before, it tracked the played character.
    - **Combos and bouncers:** Sly gets `ComboSet::for_class(world, 52)`. Each frame `World::shared.launches`
      (bouncers, `behavior::sly3::devices`) are applied: the launched member leaves the ground at the launch
      velocity.
    - **Drawing:** the scene build adds the shadow hulls (pass 6), light-and-shadow volumes (10, 14) and kind 5's pass 15,
      as the viewer does. `render` advances the texture animations (`StaticLevel::animate`) by the last frame's
      interval.
    - **Tests:** `tests/disc_sly3.rs` checks the arrival in v_ext (checkpoint 424) and v_apt (its first
      checkpoint), and walks the crew 4 s in each world with a jump and three switches, deterministically.
  - Stage 3: level flow (`game::sly3::flow`, level-flow.md) and the safe house (`game::sly3::safehouse`,
    safehouse-and-shop.md). It mirrors the Sly 2 job system's split: data read from the records, then run by the
    session.
    - **Episodes:** `first_worlds` reads the table at `0x2EDFB0`, and `episode_start` applies the exceptions:
      - China before its recon goes to `c_intro`;
      - the pirates between the treasure and the heist go to `p_at_sea`;
      - the menus before the opening go to `m_ext` with task 1798;
      - episode 8 starts task 1841.
      `Sly3Session::start_episode` loads the world at 424, or at the task's checkpoint (option 1400) when the
      world holds it.
    - **Exits** (class 24): `formats_sly3::stream::exit_body` reads the trigger volume, the destination and the
      movies. Options 834 (arrival point), 835 (wipe), 836 and 839 (delays) come from the data; the disc uses 834
      on 12 exits and 835 on all but 7.
      - `Flow` runs the walk-in states: 0 inside since the start, 1 outside, 3 armed, 4 fired, 5 load requested.
      - The game counts as paused in states 4 and 5.
      - `Flow::fire` (`Sly3Session::fire_exit`) is honoured only when armed and takes command `0x68`'s point.
      - The session performs the requested load at the top of the next frame and keeps it in `last_load`, with the
        movies' identities; movies are not played.
    - **Exit sources:** `exit_sources` lists job option 1381, task option 1406 and command `0x68` (exit, point)
      for the job and task systems and the command runner, which do not exist for Sly 3 yet.
    - **Restart:** `Sly3Session::restart` reloads the stored checkpoint with wipe 875. Its out/in pair comes from
      `WipeOrder`, a shuffled order of the three in which the pair just used never comes first.
    - **Safe house** (class 69):
      - The selectable states come from option 1518; on the disc the list is 25, 27, 24, 26.
      - Actions come from option 1517, on the object and its placement.
      - Left and right step through the states, wrapping. Cross fires the shown state's action.
      - The computer (27) opens the shop: the item table's records for this episode and earlier, not owned.
      - A character's state takes that character out. The take-out script (2061) needs the command runner, so the
        session switches to the character instead.
      - `p_at_sea`'s safe house is placed by a conditional placement (filter 32, condition 17) that the fresh load
        context leaves out.
    - **Guards' pockets:** each load sets `World::shared.pockets` from `gang::sly3::pocket_table` (the guard
      table) and `shared.episode` from the slot's episode, before `Game::new` starts the behaviours.
    - **Tests** (`tests/disc_sly3_flow.rs`):
      - the spec's per-world exits, 424 and 843 columns;
      - 81 exits, 25 jobs, tasks 1825 to 1840, and 63 command pairs, each naming a point of its destination;
      - each episode started and an exit taken to its point;
      - restarts with the three wipe pairs;
      - the safe house and the shop: Venice's 6 items for 1,700 coins, 34 for 23,700 in all;
      - the save tree.
    - **Spec differences found:**
      - exits do carry options 834 and 835 (now corrected in the spec);
      - option 1518 lists 26 as well;
      - 9 worlds hold one or two more arrival or warp points than the section 8 table (printed by the test).
  - Stage 4: jobs, tasks and command scripts (specs/sly3/missions.md, scripts.md 7).
    - **Jobs and tasks** (`game::sly3::jobs`) run on the Sly 2 job system. `sly2_jobs::graph::Ids` holds the
      classes and option IDs (`Ids::SLY2` keeps Sly 2 as it was); `jobs::IDS` is Sly 3's, from missions.md 2 and 3
      (the table is in the module docs). Sly 3 has no "resume after loading" option.
      - **Becoming current** (missions.md 4): switch group 4, the objective, the script events, then the task's
        1408 script (with the controlled character as its context), "done" at once when 1405 is set, then the
        1406 exit. The "done" requests of 1405 tasks are queued and finished in a loop by the outermost
        `Jobs::make_current` (`done_queue`), so a chain of such tasks does not nest calls; and a task whose "done"
        completes its own job does not begin that job again (`completed_now`). Sly 3 keeps its order (the job begins
        after the task's events and exit) through `Jobs::sly3_rules`.
      - **Job completion** (4.1): completion mode 2 (1367) sends the first task back to 0; 1385 grants its item;
        a following job's resume task (1366) is written to `oidCheckpointForce` / `widCheckpointForce`.
        1361 keeps the last task open. 1368's event list is kept on the job.
      - **Defeat:** `Sly3Session::defeat` (game event 12) counts a failure and restarts at the checkpoint unless the
        current job has 1362. Nothing raises it yet.
      - Sly 3 hooks in `sly2_jobs`: `Jobs::new_with`, `fired_elsewhere` (exits fired by jobs and tasks go to the
        Sly 3 flow), lookups by Sly 3 ID, the new `JobDef` / `TaskDef` fields and the switches' trailing value.
      - The session attaches the jobs on every load. The progress block goes on from world to world (an episode
        start begins fresh and requests its task), and it holds the coins and owned items (`coins`, `set_coins`,
        `owned`, `buy`).
    - **Command scripts** (`game::sly3::commands`) are run in-place as a tree of runners:
      - blocks, loops, if-branches, finish blocks, named runners and stopping them;
      - alarms and the waits (time, line, script, alarm, runners);
      - starting and stopping scripts;
      - the default target and context (0x14, 0x18; kept per script).
      What reaches the world is passed to the session as requests: exits (0x68), objects in and out (0x38, 0x39),
      task states (0x1E; 4 means current), placing the target on an object (0x22; the walk 0x30 arrives at once),
      control (0x13: a crew member is switched to; otherwise the object, or what a placement placed, is brought in
      and driven), activating an object by its class (0x12, scripts.md 7.3: exits fire, points become the
      checkpoint, screen fades come in, others get event 5), returning to the nearest waypoint (0x69), the module hook (0x15: event 4 with the value on
      the script object), and the pause (0x1F: the pad is held while the pausing script runs). Camera keys (0x45)
      wait their time with the wait flag but do not move the camera. Unknown commands (0x16 animation, 0x69 and
      the unestablished ones) complete at once and are counted.
    - **What starts scripts:**
      - the arrival point's option 845, on load;
      - a task's option 1408, when it becomes current;
      - the safe house's take-out target (44600 → 2061).
    - **Not run yet:** dialogue lines from scripts (the 2D layer shows their subtitles), state-machine goals,
      music, animations, camera keys and walks.
    - **Tests** (`tests/disc_sly3_flow.rs`, `tests/smoke_sly3_job.rs`):
      - Venice's graph: 10 jobs, 95 tasks, keys, job and task exits, completion modes and items.
      - The take-out script: 2061's four task states, the use point 15152 out and back, the script ending.
      - A script that fires its exit (2090 → 2046 at point 138289), arriving at that point.
      - The defeat restart; the first Venice job route (below).
    - **Mission waypoints** (`game::sly3::waypoints`, missions.md 4.2): walking in starts a job.
      - Each frame the player counts when its class is in the range of 1483's (default 49: 49 to 88). It is in within
        the enter radius, or within the leave radius once in (1484; defaults 300 and 500).
      - Kinds 0 and 2 (1486) do not count while a job runs.
      - On a change the waypoint gets script event 5 or 6, and task event 29 or 30 is broadcast with it.
    - **Script events:** `Jobs::script_events` maps the job system's script events to Sly 3's: task events are
      event 20, becoming current event 22, and the others are not raised until their Sly 3 numbers are known.
    - **Broadcast fix:** a task event broadcast with no current job now goes to the available tasks that have no
      job, as Sly 2's missions.md 3 says. Before, it was dropped.
    - **The first Venice job, by input and scripts** (`smoke_run::run_sly3_job`, journalled):
      1. Episode 3 starts in v_ext at 424, and the intro script 2065 runs (see below). The route presses Cross once
         a second for its prompt.
      2. The safe house takes Sly out: 2061 makes `t1_intro_outside_safehouse` (2083) current, starting 2084,
         which holds the pad for 2 s.
      3. The route then steers toward the open job's waypoint, `t1_recon_intro`'s placement 121540 (waypoint
         35785). There is no path-finding, so after 10 s of walking straight at it, the route places Sly there.
      4. Entering the waypoint runs its event-5 handler.
         - The handler checks that player 0 is not held (world method 1000) and has a controlled object (984).
         - It checks that the player's owner code (option 30) equals the waypoint's custom property 1991 (24,
           Sly).
         - It asks the waypoint's task (1364, which its load handler set from custom property 1990 = 2086) for
           state 4 through 1309.
      5. `m1_recon` begins: `t1_recon_intro` (2086) becomes current and starts its scripts 2087 and 2088.
      6. During a job, the route heads for the trigger shape (class 21) whose task request names the next task.
         Trigger shapes now read their Sly 3 volume (`behavior::sly2_props::volume_box`, Sly 3 branch). Trigger
         140617 on the Interpol roof (z 2,116; request (2089, −1)) makes `t1_recon_interpol_roof` current, and
         its script 2090 holds the pad for 4 s.
      7. The script then fires exit 2046: v_interpol loads at point 138289. Its 847 pairs are now applied on
         arrival.
      8. The trigger's task 2089 done opens `t1_recon_cell_dialog` (2091), which becomes current. Its script fires
         exit 2046, and v_interpol loads at point 138289. Then `t1_recon_key_intro` (2099) becomes current.
      9. The route heads for use point 138235 and presses Circle. 2105 becomes current and is done at once (1405),
         and `t1_recon_get_key` (2106) becomes current.
      10. 2106 is done and `t1_recon_get_to_cell` (2109) becomes current. Use point 138214 (pair (2111, −1))
          makes `t1_recon_open_cell_intro` (2111) current. It is done at once (1405), and `t1_recon_open_cell`
          (2112) becomes current and is done by its script 2113.
      11. `t1_recon_tumble_lock` (2115) opens. Nothing names it, but its switches bring in use point 138208, and the
          route heads for a use point or trigger the next task brings in. Using 138208 starts the cell lock (below).
          The route turns the stick through 85, 20 and 75, and the lock is solved.
      12. Solving completes 2115 (through the stand-in below), and `t1_recon_escape` (2116) runs script 2119. Its
          exit 2045 loads v_ext at 51427.
      13. `t1_recon_chase_start` (2123) and trigger 140652 lead to `t1_recon_chase_complete` (2128). Its exit 2135
          loads v_ext at 424 with movie 305, and `t1_chalktalk1` (1825) is reached with no job running: m1_recon is
          done (a 300 s run).
      14. 1825's exit loads v_ext before its own event 22 (which closes it) runs. In the new world, step 2 makes it
          current again in mode 1, and its request for state 3 runs at step 3. That opens `t1_post_chalktalk1`
          (2136), whose event-24 handler (state 1, mode 1) asks for state 4. 2136 becomes current, and its script 2137
          opens the next jobs.
      15. The route walks into waypoint 35785 (`t1_follow_intro`'s placement): m1_follow begins with
          `t1_follow_intro` (2237).
      16. `t1_follow_take_picture1` (2241) wants a picture of photo target 140741. The route walks to where the
          target's 300 units fill the frame, opens the binocucom (R3) and aims with the stick (prompt 4, then 7). It
          presses R: the shutter (8), accepted (9). 2241 is done.
      17. `t1_follow_lion_move_to_dump_station_2` (2242): its script 2243 gives the lion 139555 command list 2244
          (`0x62`). The lion walks path 140743 (about 46 s), and the list sets alarm 139577. 2243 then starts 2246 and
          finishes 2242. 2241's event 24 at state 2 stops the lion's idle loop 2233 (method 749, script ID 583).
      18. Trigger 140745, which 2245's switch brings in, makes `t1_follow_take_picture2` (2245) current.
      19. 2245's own module adds its photo target 139578 when 2245 becomes current: event 22 calls method 41
          (stream 26), add to world. Event 23 (no longer current) calls method 42 (stream 27), remove. The route takes
          pictures 2 to 4 the same way, between the lion's walks (2247, 2252).
      20. `t1_follow_pictures_complete` (2258), `t1_follow_move_to_ferris_wheel` (2260), then
          `t1_follow_listen_to_lion_boss_intro` (2266).
      21. `t1_follow_listen_to_lion_boss` (2268): its module answers task event 29 from path 139626 by calling
          method 733 (stream 748) on script 2269, the lion-boss scene at the wheel. Method 733 starts a command script
          with its default context, player 0's controlled object.
          - 139626 is nested in ferris wheel 139617 (class 47, group `v_ferris_wheel`), a mode-1 record with
            condition 14. v_ext's option sets add extra conditions through option 1029: set 22 adds 14 and 17, 19
            adds 14 and 16, 20 adds 15 and 16, and 23 adds 15 and 17.
          - m1_follow's tasks carry condition 12 in table B, and v_ext has no set 12, so the world loads set 22 and
            the wheel. `World::context_for_set` read the 4-byte 1029 values as typed lists (giving 0, 0), which left
            the wheel out; it now reads them as plain conditions.
          - **Stand-in** (missions.md 4.1a, open question: what raises event 5 on the path, probably a character's
            path movement reaching the listening spot): once 2268 is available, the route puts Sly at the path and
            gives the path event 5. The route journals it.
      22. 2269 plays the scene. `t1_follow_control_box` (2272) and `t1_follow_complete` (2274) follow: m1_follow is
          done.
      23. m1_gauntlet: `t1_gauntlet_intro` (2284) and `t1_gauntlet_enter` (2286) lead to exit 2049 (v_gauntlet at
          139698), `t1_gauntlet_interior_intro` (1810), then `t1_gauntlet_simuldoor_1` (2289).
      24. The simultaneous doors (2289, 2293; missions.md 4.1a). Each door's script (2290, 2294) runs the timing
          script 2291:
          - Bentley's runner shows hint 1293 for 20 s (`0x60`; `0x61` clears it) and plays the countdown lines 1288 to
            1290. It takes the door's marker as its context (script ID 741, stream 757, written by its module), records
            t1 and presses his button 139708.
          - Sly's runner waits for alarm 139709 and records t2. Sly's button sets that alarm. Its copies (under
            placements 145224, 145562 and 145571) hold custom properties 2199 = 2291 and 2200 = 139709. The
            button's use point (50450, reach 50) starts its command script 50527. That script's `0x15` gives its module
            message 4, which reads its owner's 2199 and 2200 and calls method 735 (stream 751) on 2291: set the alarm.
          - The runners meet at a rendezvous (`0x0D`). The result condition 50521 asks 2291's module: success needs
            |t1 − t2| within the tolerance, 0.25 to start (plus twice op107, the adaptive difficulty: 0 here, a working
            default), ×1.25 per attempt.
          - On success the door opens, Bentley walks through, and the task is done.
          - The route puts Sly at his button and presses Circle 0.2 s after Bentley's last countdown line.
      25. `t1_gauntlet_gauntlet_intro` (2296) and `t1_gauntlet_door_bomb_1` (2299, through use point 50450) lead to
          `t1_gauntlet_bomb_door_1` (2302).
      26. The bomb door (missions.md 4.1a): placement 140800 sets custom property 2731 = 2302 on its copy.
          - The copy root 140958 handles script event 12, a hit, whose value is a hit record (class 196). When the
            record's object hit (script ID 556, stream 1646) is the door and its hitter (276, stream 1644) passes the
            test for class 114 (a bomb; script ID 3, stream 2), it opens the door and asks for 2302's state 2.
          - Built: hit records (`World::sly3_hit_record`, `World::shared.sly3_hits`), event 12 for a bomb's blast,
            and the class test (`World::shared.sly3_class_ranges`, the classes' ranges, set at load).
          - Stand-in (gadgets.md: the gadget slots' pad path is not traced): as Bentley, L plants the bomb and L again
            sets it off. The blast (radius 300) hits every object with a script within that radius, standing in for
            its rays. The route switches to Bentley (also a stand-in), waits for the set-up scene 2303 to free the
            pad, puts him at the door and presses L twice.
          - The bomb: `bentley_mine` (group 6763, class 114) comes from Bentley's placement 623, a mode-2 spawner. A
            core crew member's spawner gets one copy of its group at load, kept out of the world as that member's
            gadget pool (`world::sly3::load`, Sly 3 hook; `sly3_worlds` counts it). The bomb stand-in takes it.
      27. Both bomb doors open (2302, then 2312 through 140808). Between them come `t1_gauntlet_tunnel_intro` (2304)
          and `t1_gauntlet_lasers_1` (2306).
      28. `t1_gauntlet_lasers_2` (2314; missions.md 4.1a): trigger 140810 makes it current.
          - Script 2315 takes instances of guard placements 139751 and 139752 (`0x6F`) and gives each list 2316
            (command 740: use anchor 140811). It adds trigger 139753, which counts guards (class 58) and tracks its
            members.
          - 139753's module answers event 9 (its members changed) by starting script 2317 (method 733) and removing
            itself. Its condition is its flag (script ID 43, stream 28) and an empty member list (operation 25 on
            ID 586, stream 479). 2317 removes the laser barrier 139754, moves Bentley and asks for 2314's state 2.
          - Operation 25 is "is the empty list", so 2317 starts once the trigger is in the world and no guard is left
            inside: the player knocks out or lures away the guards. The route knocks them out: Sly stands behind each
            guard inside (put there, no path-finding) and jumps and attacks.
          - A knocked-out guard plays its knock-out clip, whose remove event takes it out of the world (guards.md 4b,
            `game::sly3::clips`), so the trigger loses it. The three guards inside go down by 795.2 s and 2317 starts
            a second later.
      29. `t1_gauntlet_simuldoor_3` (2318), as the other two timed buttons (script 2319 runs 2291; context 139713).
          Sly is put on his button (placement 145224). He lands off it (stand-in: the route puts him back on it), and
          the press 0.2 s after Bentley's line 1290 opens the door at the first try.
      30. `t1_gauntlet_brawl_intro` (2320): trigger 140815. Its script 2321 is all inside an `0x06` whose test is
          1889 (live play) on task 2320; the cutscene plays (9 s).
      31. `t1_gauntlet_brawl` (2322; missions.md 4.1a): script 2323 sends spawner 139785 waves (message 139779; its
          module 147 on copy root 25351 takes instances with script ID 825 and hangs them with 35). Trigger 139787
          counts the guards in the arena and sets alarm 139784 on each change.
          - Each copy of group 25351 has its own module frame (scripts.md 7.4), so 139785's spawner keeps its own
            spawn points (145213, 145216) beside 140134's. The waves come out in the arena; the route knocks each
            guard out (Sly put beside it) and waits where he stands between waves. Four waves, one guard each, go
            down between 818.8 and 863.9 s; 2322 is done at 878.5 s.
      32. `t1_gauntlet_complete` (2327) closes and so stops being current (sly2_jobs, Sly 3 rule: a current task
          whose new state is 0 or 3 in live play stops being current), and m1_gauntlet ends; the exit loads v_ext
          at arrival 140590 (892.3 s) with no task or job carried.
      33. m1_canal_chase (missions.md 4.1a). Waypoint 140821 is Bentley's (custom property 1991 = 25): stand-in, the
          route enters the safe house at once and takes him out, then walks to it. 2331 (Bentley's briefing) runs
          and fires exit 2047; 1804 loads v_canal (924.1 s) and starts 2336 (the minigame) and 2337 (the hook loop).
          - 2336 hands control to player record 2003 and plays segment 139836 on its own (`0x16`, looping), which
            carries owner 139840 round the canal (`clips::Clips::play_segment`); the boat, rig 139806 under it, runs
            its own script (module 330, event 1 now raised for Sly 3 objects as for Sly 2's).
          - The pad: 2003's script ID 943 gives a pad object (class 187: stick values 1072 / 1074, button tests 1078 /
            1079, PS2 masks from the Switch buttons [I]). The boat's velocity, option 194, moves it in its own frame
            (`sly3::boat`); its drive machine's run (class 173) jumps and lands after 0.8 s (stand-in [I]).
          - Firing takes pooled missile instances of placement 150052 (projectile groups are pooled like guards');
            they fly by option 64 and hit the first active class-111 object within 300 units (stand-in [I]), giving
            it event 19 with the missile as its last hitter (script ID 1105).
          - Enemies: 2337's module brings their placements in (adding a copy root adds its placement, scripts.md 5)
            and sets their health. Stand-in [I] for their movement: each rig keeps 2337's distance ahead (1800,
            2600, 3300 units) on the owner's track. At health 0 they get event 5 once (stand-in, open).
          - Proxy overrides (classes/placement.md 1): a placement bind with a module index attaches its target to
            that module of the placement's own group, continuing in the target's earlier module, as the copy's own
            clone of it (`script::Interpreter::attach_override`). The enemy boats' overrides (modules 5, 6, 7 of the
            chase's group) answer event 5 by making 2345, 2343 and 2341 current; the boat's (335 over 330) adds to
            its hit handling. A module whose outer module answers event 1 raises it too.
          - A defeated enemy stops taking hits (stand-in [I]; whether it leaves the world is open). In the route the
            three go down between 935.0 and 976.8 s; 2347 and 2350 follow (979.3 s), which loads v_ext; chalk talk
            2 (1826) plays and m1_turf_war begins at 2141 (986.5 s with the game operations 104 / 105 below).
      34. m1_turf_war's four battles (missions.md 4.1a; 2151 / 2155 / 2159 / 2163, scripts 2152 / 2156 / 2160 /
          2164): each script gives player 0 Carmelita (the copy of pool placement 139252, class 60), sends hook 139345
          (job 2139's 2653, start battle n) and loops on hook 139266 (2658, the wave tick) until alarm 139255.
          - Game operations 104 and 105 are the current job and the current task (Sly 2's 100 and 101; they were Sly and
            Bentley, a stand-in). The hooks call 2653 / 2658 on 104's object; 2658 sets the alarm on 105's script
            (1308). The session mirrors the current job's and task's slots (`World::shared.sly3_current`).
          - Placement methods (missions.md 4.1a): a search for a placement's ID finds its copy's root, which takes the
            placement's options (Sly 3 fallback class 8, as Sly 2's lease methods). 1207 (stream 1283) takes an
            instance: a free pooled copy, else the placement's own copy, also after it was re-parented away
            (`World::shared.sly3_instance_of`), brought into the world; a taken instance whose 940 is not above 0 is
            refilled to its 939 [I: the refill was not found]. 1209 / 1210 (1285 / 1286) lock and unlock its row
            (nothing here). 1211 (1287) gives it back: out of the world, and its 33 is none. Script ID 33 (stream 19,
            value type 0x2008) is the placement row object: 2658 keeps each enemy's per-spawn properties (2664 to
            2675) there and keeps the enemies whose 33 is not none.
          - Guard command-list methods: 461 (stream 334) gives a guard a list (as `0x62`; 2146 at the spawn, 2147 at
            the defeat), 462 (335) with no list stops it [I], 463 (336) is whether the guard runs its commands
            (`World::shared.sly3_guard_commands` / `sly3_guard_runs`, run by `game::sly3::guards`).
          - Damage: on a projectile, 552 (stream 442) is the shooter (`World::shared.sly3_shooters`, set by the
            launcher) and 44 (stream 29, any object) is "is in the parent chain of" (the receiver is the argument or
            one of its ancestors [I: the direction]). 2659 zeroes the hit's amount only for the boss's shots and
            plays voice lines for Carmelita's; the damage is the hit's 124 (stream 1648), which a hit record carries.
          - Alarms set on a named script (method 735) are that script's: only its waits see them, and they clear
            when it ends (`commands::Scripts::set_alarm_of`); the four battle scripts all wait on 139255. A wait with
            the clear flag clears its alarm once every runner has run that frame [I]: 2142's runners 15137 and 4904
            both wait on 139312 (set by Carmelita's list 2144), one clearing it.
          - Carmelita (`game::sly3::carmelita`, stand-ins [I]): the crew controller plays her (the current member
            takes the pad, its position and heading are written into her, she is `World::player`); her health is her
            600 once her copy is taken (1207). Square fires her playable shot (a pooled instance of her spawn point
            6676, group 8464 class 91, now pooled: classes 89 to 92) every 0.25 s at 4,000 units/s with damage 20,
            Carmelita as its shooter, and an aim assist (0.35 rad). The projectile behaviour now covers classes 89
            to 92; Carmelita's shots also hit guards, giving them script event 12 with a hit record whose amount is
            the shot's damage. A shot hits a guard within 150 units (a boat within 300) [I]; its shooter is forgotten
            at the step after it leaves the world, once the hit's event has run.
          - Holds (scripts.md 7.3a / 7.3b): a `0x1F` pause is the issuing runner's (`commands::Scripts::holds`), and is
            released when that runner retires or its script stops, or by a release from the script. 2142's hold is
            its main runner's, which retires once runners 28 and 15137 have passed alarms 139312 and 139313 (set by
            Carmelita's list 2144), just before battle 1: she plays unheld. A wait whose clear flag passes clears its
            alarm at the end of the frame, after every runner has run [I] (15137 and 4904 both wait on 139312).
          - Frame order (missions.md 4.1a): a task made current starts its script at once, and the script takes its
            first step in the same update (`commands::Scripts::step_now`; its `0x15` hooks run at once), so a battle's
            139345 (2653) runs before any later wave tick, and 2142's ticks between battles land on the finished
            battle's script. Conditions 1891 / 1892 test the named alarm of the script (any alarm when none is
            named).
          - Route: while Carmelita is driven it heads for no waypoint, turns her to the nearest enemy that is up
            (state 0 to 2) and fires within 7,500 units. The enemies take five shots each. Battles 1 to 4 end at
            1063.0, 1073.2, 1086.2 and 1100.2 s; `t1_turf_war_complete` (2166) runs and m1_turf_war ends (1106.5 s).
            `smoke_sly3_job` asserts that 2166 became current only when `SLYNX_ROUTE_SECONDS` is 1,100 or more, so
            the check is part of the long release run, not the default 60 s one.
          - Open: Carmelita's controls, movement, clips and death.
      35. To m1_ball. With no hold left, the safe house takes Bentley out (waypoint 64924's custom property 1991 is
          25), and the walk to it (placed after 10 s) begins m1_ball at `t1_ball_intro` (2171, 1119.5 s). Its script
          2172 plays and ends, and player 0 has Murray.
      36. m1_ball (missions.md 4.1a; `game::sly3::ball`, stand-ins [I] where marked):
          - The launcher (clip 163095 under a copy of `murray_ball_launcher`, placement 139370): its module's event-2
            handler sets Murray's velocity to (0, 0, 5,000) (a crew member's script ID 64, stream 30, is a launch,
            `World::shared.launches`) and calls the job's 2677, which makes 2173 current. What plays the clip [I]:
            Murray within 120 units of the launcher, not in flight, armed again once he steps off; the run's animated
            object (script ID 265, which class 130 does not list) is given as the clip's custom property.
          - The ball [I]: in flight the stick sets his horizontal velocity at 2,500 units/s; landing broadcasts task
            event 94 (the impact), on which 2175's module makes 2175 current when the job's 2679 is true.
          - The tanks [I]: in flight or within 0.5 s of landing, within 400 units (and 800 in height) of a tank whose
            task is available, the job's 2678 is called with the tank's copy root (`Game::call_custom`): the tank's
            state machine, its effect and its task's state 2. Failure (1260) needs hits on Murray, which nothing here
            makes.
          - Route: a second after each landing Murray is put on the launcher (no path-finding); in flight he is
            steered at the nearest tank left. 2173 (1150.8 s), 2175 (1155.2 s), the six tanks between 1155.1 and
            1182.2 s, `t1_ball_complete` (2184, 1182.2 s); the job's exit 2045 reloads v_ext (1195.6 s).
      37. m1_run (missions.md 4.1a): `t1_run_intro` (2192, 1205.7 s, Sly at waypoint 35785). Using a blimp anchor
          (object 16255, class 35, in copies of `v_blimp_anchor` under placements 139451 and
          139452) makes 2194 / 2204 current through its 1170 pair. The use button and the route take
          classes 34 and 35 as use points when their use starts a script or requests tasks
          (`interactables::is_use_point`) [I].
          - State machines (class 132, `game::sly3::machines`): the tasks' 1417 goals (`Jobs::machine_goals`) and
            `0x19` drive a machine to a goal along the fewest transitions (from the record's tables after its object
            list; flag bit 0 both ways). Each transition's object is the clip it plays on the machine's object, whose
            kind-7 / 8 events add and remove objects (`clips`); an instant goal applies every transition's events at
            once, otherwise the last transition's clip plays. A 1417 entry with task state −1 follows the task's state
            (goal 1763 + state, `Jobs::follow_goal_base`), and an instant entry applies only while restoring. Lookups
            stay in the copy: a script's `0x19` names objects in its own copy first, the machine is the one in the
            object's copy, and a clip's events never reach another copy's object of the same ID (v_gauntlet's
            buttons each have root 145257 and use point 50450). Working choice [I]: a machine starts in its first
            listed state.
          - So 2194's goal drives anchor 139451's 5099 to 1764 (clip 163033 adds 16255): the route uses it (Circle)
            and 2194 runs (1250.0 s); 2198 (1254.4 s); trigger 140679 completes 2200; 2201 (1264.4 s); anchor 139452
            makes 2204 current (1292.0 s); `t1_run_gauntlet_intro` (2206, 1301.5 s).
          - The route also prefers a use point to a trigger naming the same task (v_gauntlet's trigger 139739,
            brought in by a machine, stands beside use point 50450 for 2308).
          - 2208 `t1_run_gauntlet` becomes current when the opera sign's breakable part 158868 (class 111) breaks: its
            prop model's event 5, which placement 139494's override module answers. Sly 3 props now use Sly 2's
            prop model over their own options (`behavior::sly3::prop`): options 1128 to 1143 are Sly 2's 1030 to 1045
            one for one (1130 the hit count; 158868 has none, so its one event advances at the first hit), with the
            typed lists (the level's actions) after the plain options; values in Sly 2's prop range (1025 to 1045)
            are left out, as they mean other things in Sly 3. The crew's attacks (punch, crossbow, air attack,
            flop) now also reach reactive props within 400 units of their origin [I] (`crew::PROP_REACH`).
          - Route: while 2208 is available Sly is put beside the part (no path-finding; it is up on a roof) and
            attacks; it breaks at once (1301.8 s). 2210 and 2212 follow (1316.2 s; trigger 140689 completes 2212),
            then `t1_run_chase_intro` (2214, 1326.3 s): its script 2216 starts the chase director 2217 and requests
            2214 → 2.
          - The chase (2220, completed from state 1, never current): the lion boss runs his route list 2218. The guard
            lists' runner (`game::sly3::guards`) now takes 733 (a message: script event 4 on the list's object with
            the value; 2218's module sets the director 2217's alarms from them and, on 50261, completes 2220 when
            player 0 is inside volume 139532), 736 (go to an object, walked at the runner's speed; its speed argument
            is not read [I]) and 740 (jumps and rails, walked to). A list given to a guard raises event 2 on the
            list's object, one stopped or run to its end event 3; a list replaced by another raises none [I] (the
            lion's idle list 2235 answers 3 by being given again).
          - 2218 reaches the boss through 2216's own module (missions.md 4.1a): on event 4 (raised by 2216's closing
            `0x15 −1`) it calls job 2187's 2068 with 2218, which calls the boss's 485 with 2218 and Sly. Script ID 485
            (stream 358 on class 62) gives a list with a target; working choice [I]: the list is given as 461 gives one
            and the target is not kept (2218's commands name their own objects).
          - A task made current also runs the task events queued with the change before its script's first step
            (another task's event 24, which may stop a script: the lion's idle loop 2233 in m1_follow).
          - The boss is the instance job 2187's 2687 takes from placement 139446 (class 62, under the placement,
            whose transform turns it). The guard lists' walk puts a guard of a class other than 58 under a placement
            through the placement's transform; the class-58 guards keep the local rule (working choice [I]: the
            turf-war enemies' walks were made with it and stall in battle 2 with the world rule).
          - Route: Sly is kept 300 units behind the guard running 2218 along his way, put there twice a second (no
            path-finding). The boss runs his route from 1361.9 s; 2220 → 2 at 1510.1 s; `t1_run_complete` (2221)
            plays and m1_run ends (1523.0 s). The walk to the next job's waypoint begins m1_disguise at
            `t1_disguise_intro` (2353, 1533.1 s).
          - `smoke_sly3_job` asserts 2171 with `SLYNX_ROUTE_SECONDS` of 1,150 or more and 2184 with 1,190 or more
            (the long release run).
      38. m1_disguise (job 2352; missions.md 4.1a, stand-ins [I] where marked):
          - Gates (`game::sly3::disguise`): the job's module makes a gate task current on task event 80 whose object
            is the gate guard's current instance. Script ID 1208 (stream 1284, on a
            placement or, through the placement fallback, its copy root) is the placement's current instance:
            working choice [I], the instance last taken from its pool, else its own copy root, none once given back.
          - Stand-in [I] (open: what raises event 80, and the disguise itself, methods 2707 / 2708): while job 2352
            runs and the player is Sly, each time Sly comes within 400 units of a guard (class 58, the gate guards
            139877 to 139879 among them), task event 80 is raised once with that guard, again only after Sly has
            left its reach. Sly counts as disguised throughout the job.
          - Script ID 485 (give a list with a target) is mapped on class 58 too (stream 358), and is taken there.
          - `0x12` looks its object up in the copy of the run's lookup scope (`0x18`; a placement stands for the copy
            it placed: each apartment's puzzle script names its placement, 93391, 93417 or 140048, so `0x12 15342`
            finds that apartment's safe, combinations 479, 968 and 113). On a clue screen (class 71,
            `game::sly3::clue`) or a safe (class 80) it acts with the run's target, a character: the first character
            among the target (`0x14`) and the run's object; a crew member's owner code (24 to 26, a use point's
            user) names that member.
            The clue screen takes player 0's control and shows its screen (option 1255); Triangle or Circle closes
            it, Triangle setting its 1189 (stream 1256). The safe takes control while in use and gives it back on
            leaving; leaving with Triangle sets its 1189 (stream 1609); a new use clears it [I]. Both are busy for
            the scripts while open (`World::shared.sly3_busy`, `sly3_failed`).
          - `0x51` waits while the named object is busy (missions.md 4.1a: 2363 waits on 139918 and 15342); the
            first frame always waits, as the activation is applied after the scripts' step [I].
          - Game method 1002 (the highlight on the puzzle entrances) is not drawn.
          - `0x11 −1` stops the script itself [I] (2363 ends so after its task requests). `0x43` / `0x44` (a sound
            on an object, scripts.md 7.2a) and `0x2E` (a prize: the character's animation, not played here; what the
            prize gives is not in the specs, so no reward is made [I]) are taken without effect.
          - Back to v_ext (missions.md 4.1a; level-flow.md 5.2): Bentley uses his apartment's door (139884, 139885,
            139886), whose script (2367, 2381, 2399) fires exit 2045 at the arrival point (139929, 139986, 140071).
            An arrival point's script (option 845) now starts with player 0's object; 139929's 2370 makes 2368
            current, 139986's 2384 makes 2382 current.
          - The task requests (missions.md 4.1b, `sly2_jobs` with Sly 3's rules): a request for 5 never changes a
            task's state and stops it being current when it is (`Jobs::request_stop_current`; 2386 asks 2385 → 5); a
            request for 4 on a done or closed task is ignored silently.
          - Sly 3's successor update (missions.md 4.1b), run by the state setter on a change, except during the
            world-start restore and step 2 (step 3's queued requests run it), and skipping successors with a pending
            state of their own: a new state of 0 or 1 locks the successor; a new state of 2 or 3 with any of its
            prerequisites below 2 locks it; a new state of exactly 3 with every prerequisite at 3, each with a job
            and the successor's job, closes it; otherwise a closed successor drops to 2 when the new state is 2, and
            a locked one becomes available. Option 1398 is not read there.
          - Task event 29 is not a job restart in Sly 3 (missions.md 4.1a: it is broadcast whenever an object
            receives script event 5). Read as Sly 2's restart, it reset the job's play counts and set its first task
            back to 1 each time (m1_recon's 2086 reopening 2089's lock; 2385's play count staying 0).
          - Gate 3: 2385's module starts 2387 on an event 80 from a guard other than 139879 once 2385 has been
            current; 2387's second run requests 2385 → 2, which opens 2388; the next event 80 from 139879 makes
            2388 current (2389).
          - A task's play count (script ID 1277, stream 1394) is read from the session's mirror
            (`World::shared.sly3_task_plays`, each task's focus key).
          - Route: while 2385 is available and 2388 locked with no task current, Sly is put beside the nearest guard
            other than 139879's and then 1,500 units away every two seconds; a guard whose approach made 2385 current
            within a second is passed over. 2387 starts on the first two approaches (1772.0 s, 1776.0 s), 2388 is
            current at 1793.0 s, apartment 3 is entered at 1815.6 s, 2397 is current at 1841.3 s and its door takes
            Bentley to v_ext at 140071 (1852.8 s).
          - Applying a checkpoint raises event 5 on the arrival point, after its 848 placements and 847 pairs and
            before its 845 script (missions.md 4.1a): 140071's module makes 2400 current from it. 2402 (2400's script)
            runs the escape; 2405 is made current by use point 140838 (its 1170 pair), and 2406 ends at checkpoint
            424, the safe house. Job 2352 ends and `t1_chalktalk3` (1827) opens.
          - Route: the apartment-3 door at 1851.5 s takes Bentley to 140071, 2400 is current at 1852.8 s, use point
            140838 makes 2405 current at 1874.5 s, chalktalk3 (1827) plays at 1877.8 s, and m1_heist begins with
            `t1_heist_disguise_intro` (2424, 1887.8 s).
      39. m1_heist (job 2419; missions.md, m1_heist):
          - The event-80 stand-in (`game::sly3::disguise`) runs in m1_disguise and m1_heist (working choice [I]: the
            two jobs with disguise gates). 2426's own module makes it current on event 80 from 140132's instance.
          - Route: while 2426 is available, Sly is put beside 140132's guard once a second (no path-finding); in
            m1_heist a trigger shape naming the current task is the route's target (its triggers complete the
            current task itself: (2430, 2) on 140859). 2426 is current at 1889.0 s, exit 2049 loads v_gauntlet at
            140150 (1892.0 s), trigger 140859 completes 2430, and 2433 (`double_door`) is current at 1902.1 s.
          - The stand-in raises event 80 for the lion boss's class too (62: 140133, who walks Sly through the double
            door; working choice [I]); 2434's hook alarm 140156 is set from it. Trigger option 490 (open in the
            specs): stand-in [I], entering the trigger sets the alarm named by its second argument on the script
            named by its first (140861's (2434, 50523, 50523); 2434's boss runner waits on 50523).
          - Route: Sly is put beside the boss copy while 2433 is current and 140156 is not set, then goes to the
            trigger naming 2433's script. 2433 → 2 and 2440 are current at 2012.2 s, and trigger 140868 makes 2442
            (`get_bentley`) current at 2022.4 s.
          - Trigger option 490 is (script, enter alarm, leave alarm) (missions.md, m1_heist): on enter, before 491
            and 489, the enter alarm (if not −1) is set on the script; on leave, a leave alarm equal to the enter
            alarm is cleared (held only while inside), another (if not −1) is set (`World::shared.sly3_alarm_clears`,
            `Scripts::clear_alarm_of`). The 16-alarm limit is not modelled.
          - `0x12` on a use point (classes 33 to 35) with a character uses it as the
            player's press does (`use_point_use`: user stored, 1170 pairs, event 5, its command script started with
            the user). 2443's `0x12 50450` in button copy 140186 sets alarm 139709 through the button's module. The
            crew's owner codes name the member of that class [I: Sly 52, Murray 53, Bentley 54]. m1_recon's 2113
            now starts the lock from its own `0x12 138208`.
          - The photo route's stuck stand-in also covers a character too close to the target that cannot back off
            (m1_follow's `t1_follow_take_picture4`, after the lock started earlier).
          - Reactive props (class 111) follow Sly 3's stage model (interactables.md 2.1, `behavior::sly3::stages`):
            the stages are Sly 2's prop events (1128 → 1030, 1130 → 1032), and a hit counts only when the prop is not
            broken, its response bytes for the contact's kind bits have bit value 2, and the 1125 class list is empty
            or holds a class whose range covers the sender's (`World::shared.sly3_in_class_range`; 0 covers all). The
            bytes start at 2, those of kinds 0x80001 at 0, and option 53 is applied on top, at load and when a script
            calls it (script ID 127, Sly 2's 125). An accepted hit sets 1110 (stream 1144: 14 player 0, 8 kinds 0x100 /
            0x10000 / 0x20000 or a class-59 sender, else 0) and raises script event 19; the next frame an odd 1110
            drops it, otherwise the stage counts it. Breaking raises event 5 and broadcasts task event 13
            (`World::shared.sly3_task_events`). One hit is applied a frame [I]. *Not modelled*: 1125's reaction to
            plain contact by a listed class, the jump to a stage by its key (script ID 248), and 1110's 8 for a
            class-89 body fired by the player.
          - The crew's attacks now carry contact kinds: strikes 0x2, air attacks and the flop 0x4, the crossbow 0x100
            (m1_run's opera sign 158868 accepts 0x2 to 0x40 and class 52). Bentley's bomb blast gives the reactive
            props in it a 0x100 contact (stand-in [I]: whether a blast is that kind is inferred).
          - Route: 2442 → 2 at 2030.4 s opens the six bomb tasks; Bentley bombs each task's pipe (140193, 140196,
            140198, 140200, 140202, 140206) three times (2057.2 s to 2090.5 s; the bombing counts as something to
            do for the route's idle stop). 2452 at 2090.5 s, exit 2045 to v_ext (2099.9 s), the opera tasks 2458 /
            2462 / 2466 (2110.4 s to 2245.8 s), and exit 2047 to v_canal with `t1_heist_canal_intro` (2477,
            2295.8 s).
          - The canal boss (`v_boat_lion_boss`, placement 140401 under rig 140453): stand-in [I], its rig is kept 2,200
            units ahead of the boat's owner as the canal chase's enemies are (`boat::BOSS_RIG`; its path is not in
            the specs). The canal chase's boat route fires on it; its health stand-in defeat raises event 5, and
            140401's override module completes 2485.
          - Route: 2485 → 2 and `t1_heist_canal_complete` (2486), exit 2045 back to v_ext at 51592, `boss_intro`
            (2488, Murray) and `boss_stage_1` (2500) current at 2329.6 s.
          - The canal rig: the spec's 2482 drives the rig by clip 140454 at a rate set from the distance to the
            boat's owner; the clip's rate control is not modelled here, so the stand-in above stays.
          - The Murray boss (missions.md, m1_heist): the damage routine is a stand-in [I] (`game::sly3::crew`): an
            attack of the played member within 400 units of the lion boss (class 62) takes 5 % of his maximum health
            (50, our own stand-in value [I]) from his 940, and broadcasts task event 15 while it stays above 0, 16
            at 0. Stage 1 (2500) ends on the first 15 below 500, stage 2 (2505) on 16. The real amounts, the tar gate
            and the state masks are in missions.md (m1_heist) and not built yet.
          - A job's end (missions.md 4.1, "What comes next"): the first successor of its last task with a task exit
            of its own becomes current, or is dropped if its prerequisites aren't met (Sly 2 goes on to the next one
            it can take; none of the 76 Sly 3 jobs has two); with none left the job's exit (1381) fires. 1819's
            successors 2512 and 2515 have none, so exit 2052 fires (the chalktalks after the earlier jobs have their
            own exits).
          - Route: Murray is put beside the boss and attacks in the stages, and at pool 140137's trigger 140523 in the
            transition (2503, which sets 2504's alarm 140547). 2500 at 2329.6 s, 2503 at 2340.6 s, 2505 at
            2354.7 s, `t1_heist_complete` (1819) at 2363.4 s, and exit 2052 loads `dvd_menu` (slot 0, movie 309)
            at 2376.3 s: the end of episode 1. `smoke_sly3_job` asserts 1819 and exit 2052 with
            `SLYNX_ROUTE_SECONDS` of 2,400 or more.
          - Route: closes a clue screen with Circle and dials a safe in use to its combination (each dial up its
            digit's number of times, then right to the next, a move a second; the safe opens when the dials match).
            Once an apartment's completion task is current and done, Bentley is sent to its door (nothing names the
            next task). Gate 1 passes at 1536.8 s, v_apt loads at 1549.7 s, the clue closes at 1566.0 s, the safe is
            dialled to 1, 1, 3 from 1568.5 s, 2365 is current at 1576.8 s, the door takes Bentley back at 1585.3 s
            (2368 current), gate 2 passes at 1609.7 s, apartment 2's safe opens at 1670.4 s (its safe also reads
            113), its door at 1681.8 s (2382 current), and 2385 is current at 1713.5 s.
      - Module frames (scripts.md 7.4): each object attaches with its copy's ordinal within its group
        (`World::sly3_copy_ordinals`, through `world::sly2::copy_ordinals` and `script::Interpreter::attach_copy`):
        a group's first copy keeps the module frame of the load, every further copy gets a clone (bindings copied,
        procedures re-closed). Stand-in for the leases: the guard pool's copies are cloned at load, and a copy taken
        again keeps the frame it had.
      - Conditions 1888 to 1890 (scripts.md 7.4) test the task the condition's second word names: 1888 its play
        count is 1 (the first time current, inference), 1889 live play, 1890 restoring. Another object: false.
      - Working readings [I]: a command script that runs to its end gets script event 6 (its class-135 handlers act
        as on an end: v_interpol's 88261 sets its caller's alarm); option 30 (stream 16) is any object's ID (the
        crew's owner codes are their IDs). A script started by another (747) starts on the object called, its own
        copy.
      - The binocucom view opens and closes with a script's photo mode (`0x46` / `0x6E`), so R3 afterwards closes
        both (it used to turn the view on with the mode closed, holding the stick).
      - Route stand-ins (no path-finding): a walk to a photo target that has not closed 50 units in 5 s puts the
        character at the framing distance; after a load with no target and no script running the character stands
        still, and the route stops after 30 s (or when, with no target, it has fallen 20,000 units).
      - Instances (script ID 825, missions.md 4.1a): stand-in for the pool's size. A group that spawn points (mode-2
        placements outside the crew) name, when it holds a guard (class 58) at its top level, gets the copies its
        copy count leaves after the placed ones, made at load at the top level and out of the world. 825 takes a
        free one (none of its top-level objects in the world), puts it at the placement, makes its behaviours
        afresh and brings it into the world; none free gives no instance. v_gauntlet: 144809 has 7, 3 placed, so
        4 in the pool. Script ID 35 re-parents (flags bits 0 and 1 keep the world transform).
      - Custom properties: stream options 3, 4 and 5 with a tag-21 property ID (a bool, an integer, a float) set
        them as option 8 does (working reading by shape; the spawner's 1979, 1981, 1983).
      - Not modelled (missions.md 4.1a, working choices): crew option 938 reads 0 (never 2, "down", as the guards'
        strikes do not hurt the crew); guard script ID 424 gives 0; the screen object's (class 163) 1149, 1150 and
        1153 do nothing.
      - `game::sly3::clips` (guards.md 4b): kind-7 and kind-8 clip events add and remove an object found near the
        clip's owner (a pooled guard removes its own instance); apply events fire at the start, timed events at
        their frame, retract events at the end. A removal with a fade waits out the fade first (no per-object alpha
        is drawn). Stand-in for which clip a knock-out plays: the first clip of the guard's group with a kind-8
        event on its own ID (56250: 56542; 19900: 24874). The clip also drives the guard's pose.
      - Instances (`0x6F` / `0x70`): stand-in, one per placement, the copy the load made. Taking brings the
        placement into the world (its copy stands at the placement), releasing takes it out. Flags 1 (the current
        instance) and 2 (locked) change nothing here.
      - Guard command 740 (use an object): the guard walks to the object, and the use waits as an animation does.
      - A Sly 3 trigger shape also counts the in-world objects of the classes it counts (option 433), by position.
        Scripts read its member set (script ID 586, stream 479) and its in-world flag (43, stream 28).
      - Tracking (option 478, here 443; interactables.md 6): each frame the members inside are collected (up to 64)
        and sorted. Any difference from the stored set stores the new set and raises script event 9. Leaving the
        world raises event 9 once more, with an empty set.
      - The crew's attacks (`game::sly3::crew`, as Sly 2's gang's): the in-world guards that are not knocked out are
        its targets, and its punches, crossbow swings, air attacks, flop landings and darts reach them as attacks.
        Knock-outs follow Sly 2's guard rules. The guards' strikes on the crew are not taken yet. A knocked-out
        guard's command list stops.
      - The command runner (`game::sly3::commands`):
        - A condition other than the fixed kinds (1886 to 1895) asks the script's own module (scripts.md 7.1). The
          runner queues the question and tries the command again next frame. The session answers it by raising the
          module's event 4 with the value at once (`Game::raise_now`).
        - `0x0C` counts the runners its own runner has just started (they join the script the next frame), so a
          loop that starts runners and waits for them does not go round twice in one frame.
        - `0x0D` is a rendezvous: the runners it names (`0x0C`'s layout: a count, then the names) wait at a meeting
          (the ID after the names) until every one still running is there, then all go on.
        - `0x0E` with a non-zero second argument clears its alarm when the wait passes (missions.md 4.1a).
        - A module's `0x15` message goes to the copy of the script object its run was started on. A use point's
          command script starts in the point's copy (`Scripts::start_in`).
        - `0x36` moves a character to an object, arriving at once like `0x30`. `0x77` turns a character to face an
          object. For a crew member other than the player, both go through the crew (`World::shared.sly3_crew_moves`),
          because it writes the members' objects every frame.
        - Not run yet: `0x33` / `0x34`, a character's path step and a step toward an aim point (guard AI jobs 243 and
          244), which complete at once, and `0x76` (unknown).
      - Every command script gets script event 5 when it starts (missions.md 4.1a), which also broadcasts task event
        29 with the script. Script ID 740 (stream 756) is the script's context object, written by its start.
      - Methods 41 and 42 (stream 26, 27) add any Sly 3 object to the world and take it out, the crew included.
      - The crew and player 0's control (characters.md 6):
        - Switching: the world object's method 983 (stream 985) and command 0x13 hand control over (`control_to`).
          The safe house (class 69) is entered, a core crew member is switched to through
          `World::shared.sly3_switch_to`, and anything else is driven.
        - The safe house's take-out names the member the same way. The crew switches and brings the member into the
          world.
        - There is no free d-pad switching (characters.md 6, an inference), and the route no longer masks the d-pad.
      - The take-out script 2061: its event-5 handler keeps its character, read as script ID 740 (the session mirrors
        each running script's object in `sly3_script_objects`), and hands it control (983). Its message 50177 then
        takes the other core characters out.
      - Script event 23 is Sly 2's "no longer current" (and the job's end).
      - The binocucom (shared `game::photo`, Sly 3's layer `game::sly3::photo`; interactables.md 5a):
        - Eligible targets (Sly 3 class 43, up to 16): in the world, linked object (1309) out of it, task (1308)
          available. The pick is the target in view (its radius sphere) nearest horizontally, with no distance limit
          (the search starts from the largest float).
        - Framing: centring 1 − (d − 128) / 128 from the reticle. The size (1303 or the radius) along the camera's up
          × 1/120, folded above 1. A good shot is centred with a size of at least 1 − tolerance (1304).
        - Prompt states 2, 4, 5, 6, 7, 8, 9. The shutter mask is 0x0A (R, ZR), 0xFA when ready (the face buttons too).
        - Accepting plays 1307's line, makes a checked request for state 2 on 1308 and broadcasts task event 10. The
          binocucom closes when no listed target (1306 ≥ 0) is pending.
        - Sly 3's constants (`game::sly3::photo::params`): a 640 × 480 screen with the reticle at (320, 240), the eye
          20 up, and the camera's own field of view. Sly 2's differ (640 × 492.8); each game gives its own `Params`
          and option numbers (`photo::Options`).
        - Opening: R3 on the controlled character, or command `0x46` with a scripted view (character in the first
          word, the object looked at in the eleventh: working reading); `0x6E` closes it. While open it takes the pad
          and the crew stands still.
        - Working values: the aim speed and the flash and accept times. Not done: the line-of-sight rays, the clock
          freeze during the flash, the title overlay.
      - Guard command lists (`game::sly3::guards`; guards.md 4a): `0x62` gives a guard a class-134 list whose typed
        options each append a command.
        - Run here: 735 follows a path (`formats_sly3::stream::path_points`, walked point to point), 743 waits for an
          animation, and 746 sets an alarm for the command scripts. The other commands are skipped and counted.
        - Working values: the walking speed (400), the arrival distance (25) and the animation wait (1 s). The guard
          AI job (kind 200) is not modelled.
      - A Sly 3 trigger shape out of the world does nothing and forgets who was inside (`sly2_props`, Sly 3 branch).
        Being added then counts as an entry for whoever stands in it. Before this, 140745 fired while out of the world,
        so its request was refused.
      - Task options 1416 (object switches) and 1417 (state-machine goals) were already read for Sly 3: 2241's
        switches bring 140741 in at state 1.
      - The task state setter (missions.md 4.1a): a change raises task event 42 and script event 25, sets the state,
        then raises task event 41 and script event 24 (`jobs::task_codes`, `jobs::script_events`). Off-world tasks
        get none.
        - The restore's set counts as a change for every task (they start at −1 from the load) and raises these
          events once per in-world task, in mode 1.
      - A task's mode is script ID 1280 (stream 1411): 1 from the restore until world-start step 3, 0 in live play
        (`World::shared.sly3_restore_mode`). Mode 3, a silent change, raises no events.
      - World-start step 3 (`jobs::run_queued`, `jobs::finish_world_start`) runs after the frame that runs the
        restore's events:
        - the requests those events queued run in order in mode 1 (no back-fill, no follow-ups);
        - the events they raise run while the mode still reads 1 (`Game::flush_events`, at most 16 rounds);
        - then the "current when available" pass.
      - The safe-house test plays the intro first, because a new game's intro holds the pad.
      - The cell lock (class 79, `game::sly3::lock`; interactables.md 5):
        - Use point 138208's event-5 handler calls method 247 (stream 1600) on lock 138191 with the point's user.
          The use routine stores the user, read as option 1162 (script ID 555). The lock stores the user, enters
          state 1 and takes player 0's control (`World::shared.driving`).
        - States 1 (intro 1868), 3 (solving view 1870), 2 (quit, Triangle; 1869) and 4 (solved, 1871). 2 and 4
          hand control back when their script ends. Losing control gives 0 below 4, else 5.
        - The dial turns with the stick's rotation (0.1 rad dead zone a frame, smoothed speed, 100 marks). Tumblers
          run −1 to 6, one step a frame.
        - Working choices: the gate bands (8 and 4 marks before the gate give 3 and 4, crossing it gives 5), the
          direction by tumbler parity, and the smoothing rate.
        - The completion chain: the lock's part 113853 (class 47) forwards its event 5 to its owner (script ID 34,
          stream 20) through script ID 12 (stream 11), which raises event 5 on the lock. An object receiving event
          5 has task event 29 broadcast for it (`World::shared.sly3_event5`). 2115's module tests the object with
          script ID 32 (stream 18, the object's ID) and asks for its own state 2.
        - **Stand-in** for an untraced link (interactables.md 5, open question: what raises event 5 on 113853): the
          lock raises event 5 on itself when it enters state 4. The route journals it.
      - A Sly 3 world no longer raises Sly 2's added and removed events (4 and 5) from `World::set_in_world`. In
        Sly 3, event 4 takes two values and event 5 is the use and activation event (sly3/scripts.md 6). Before this,
        every object switched out fired its use handler: 138208's started the lock with no use.
      - The default run is 60 s; `SLYNX_ROUTE_SECONDS` runs it longer. Script starts by method 747 are kept to
        one per script per frame.
      - Use points (class 33, interactables.md 5): option 1170 holds up to 4 (task, state) pairs and 1164 is the
        command script. The use button (Circle) uses the nearest point within its radius
        (`behavior::sly3::interactables::use_point_used`, a marked session hook). In order, it applies the pairs
        as checked task requests (−1 makes the task current), raises event 5 on the point and starts the script
        with the user. An unset reach (1163) is 200. Working choice (the use button's candidate search is not
        traced): the nearest active point horizontally, in reach horizontally and within 300 units vertically.
        `disc_sly3_flow` checks that using 138235 finishes 2105 (1405) and moves on to its successor. The route
        heads for a use point whose pairs name the next task and presses Circle there.
      - Every world loads all of the episode's jobs and tasks (missions.md 4.1a). The loader
        (`world::sly3::load`, Sly 3 hook) creates classes 168 and 169 whatever their world filter or conditions.
        Other worlds' jobs and tasks are out of the world, so they get no task events and no switches. v_ext holds
        `v_macro`'s 11 jobs and 150 tasks, 55 of them off-world. A prerequisite is dropped only when its object ID
        is in no record of the file.
      - The restore: a never-saved task reads 0, and 0 becomes available only when the task has no prerequisites
        at all. With `from_memcard` set, a job's task saved as 1 or 2 is recomputed: available when every
        prerequisite is done, else locked (`Jobs::restore`, Sly 3 branch).
      - The visit order (`jobs::visit_order`; missions.md 4.1a, "Visit order"): from the roots, a task is reached
        once all its prerequisites are visited. Its depth is the longest path from a root. Its job-change depth
        counts, along such a path, the steps from a task with a job into another job. The two are separate maxima
        over the task's prerequisites, taken once all of them are visited. The edges come from the prerequisite
        lists alone, each prerequisite once (`Graph::prerequisite_order` too). The sort is by job-change depth, the job's object ID
        (−1 none), the depth, then the task's object ID. The pass scans the available tasks in this order.
      - World start: after the restore (missions.md 4.1a steps 1 and 2), the pass makes the last available
        "current when available" task that is not current current (forced), whatever its job. The game repeats
        the pass while its request queue holds requests. Requests apply at once here, so the pass makes one pick.
      - New game in v_ext: only 2064 `t1_intro` is available, and no task or job is current
        (`disc_sly3_flow::the_jobs_graph_of_venice`).
      - Requests (missions.md 4.1a, Sly 3 branch of `Jobs::request`). Command 0x1E, the use-point pairs (1170)
        and the exit and arrival pairs (841, 847, `jobs::set_task`) are ordinary checked requests. A checked
        request allows only 0 to 1 (prerequisites held), 1 to 2, 1 to 3 and 2 to 3. A closed task never changes,
        and a request for 3 on a job's task asks for 2. Forced requests are task methods 1314 to 1317 (stream 1418
        to 1421) and make-current forcing.
      - Back-fill (`Jobs::backfill`, on every request path, never in the restore or world-start step 2):
        - For a new state 1 or 2, a prerequisite with no job goes to 3, one of the same job to 2, and one of
          another job to 3 (2 when that job has 1361).
        - For 3, every prerequisite goes to 3.
        - It recurses, raising only prerequisites below their target that are not already being changed.
      - World-start step 2 (the carried job begun again, the carried task made current) runs in restoring mode
        (mode 1). Events fire, but a task opened there does not become current through 1399. The restore's own
        state changes broadcast their task events too (the before and after codes, heard by the macro packages).
      - The intro (missions.md 4.1a). A live task's state change raises script event 24 on the task
        (`jobs::script_events`).
        - The restore opening `t1_intro` (2064) does so at the world start, since mode 1 counts as live.
        - The handler is in 2064's own module (v_macro module 8). It tests the task's state (script ID 525, task
          option 1415) for 1, then calls method 247 (option 747) on command script 2065, which starts it.
        - The Sly 3 host reads task states from a mirror the session keeps (`World::shared.sly3_task_states`). It
          queues script starts in `sly3_script_starts` for the session's runner.
        - 2065 plays the intro, then requests (2064, 3), which closes `t1_intro` and opens 2083 and 2408
          (`the_jobs_graph_of_venice`).
      - The take-out script 2061's requests are checked. After the intro, 2083 is made current. Closing 2138, 2227
        and 2418 is refused, since they are locked on a new game. Closing 2083 then opens `t1_recon_intro` (2086)
        (`the_take_out_script_runs`).
      - The saved job and active-task keys of step 2 (missions.md 4.1a; saving.md 3) are not saved, so a slot load has nothing to restore
        there.
      - Task-state requests from props and triggers with state 4 or −1 now make the task current.
      - What it took:
        - Custom properties from stream option 8 (`world::sly2::custom_properties`, Sly 3 branch; a placement's
          setters apply to its copy's root, after the root's own).
        - The world object's methods 984 and 1000, and the hold count.
        - The crew's owner code as option 30 (stream 16).
        - Object-ID options read as objects (value types `0x2000 + c`) in the Sly 3 host.
    - **Option sets** (conditions.md): `flow::choose_option_set` picks, from table B, the condition of the last
      task whose saved state is done (2 or 3), when the world has that set; otherwise, and on a fresh load, the
      first set. The session builds the scene, the lighting and the load context from it
      (`formats_sly3::World::context_for_set`: the set's ID and its 1029 conditions; `Sly3Options::set` for its
      1032 copy counts). Reading "reached" as done is a working choice: a new game makes many tasks available.
      Table A is not read.
    - **Machines:** `0x13` on a placement drives the object it placed, and control brings the object and what
      holds it into the world.
      - h_dogfight's biplane (script 3297) and p_ext's jolly boat (3998) come in and are driven that way.
      - o_quarry's truck is in the world from the start.
      - Test: `machines_come_in_through_their_scripts`.
    - **Macro listeners:** task events also reach the class-147 macro-package objects in the world, after the
      tasks and before the current job (`Jobs::listener_class`, missions.md 4.2).
    - **v_apt's arrival floor** is surface 401, a slope at z ≈ 46. It stores three corners and one edge, so the
      polygon builder (corners plus edge ends) covers only part of it, and the arrival point (1,586, −5,000) is
      outside that part. Adding the positions in its plane inside its sphere did not reach the point either. Only
      the collision tree (solid from −0.5 to 46) knows its extent: ground queries need the tree's one-sided rule
      (collision owner).
    - **v_apt's arrival:** script 2360 holds the pad for 2.5 s and places Sly on markers 139912 and 139914. The
      arrival point's floor (surface 352, z −1) faces down, so the one-sided crew collision lets Sly fall through.
      Spec question: are Sly 3 surfaces two-sided for characters, or does their facing come from the tree?
  - For the game owner: the same `Game::new` lens rule applies to Sly 2 worlds (`Sly2Session` keeps the configured
    camera).
- `game::sound`: the audio frame on `audio::SoundEngine`: banks and music per world, the listener, ambient sounds,
  one-shots, music intensity and voice lines.
- `game::settings`: the disc location (Switch: `sdmc:/switch/SlyNX/sly1.iso`, the `disc` line of
  `sdmc:/switch/SlyNX/user/game.cfg`, or `romfs:/sly1.iso`), the first world (`world`; without it the Switch build
  starts at the title) and `triggers`.
- PC: `game::pc::registry()` registers the harness apps `sly1` (OpenGL, captures) and `sly1-cpu` (null renderer).
  Options: `world=NAME`, `disc=PATH`, `triggers=0`, `collect=0`, `overlay=1`, `camera=x,y,z,tx,ty,tz`, `wipes=0`,
  `hud=0`, `start=title`, `follow=0`.

```sh
cargo run --release -p game --example slynx_game -- run --app sly1 --opt world=Paris --frames 600 \
    --capture 599 --out DIR --check-determinism       # headless, deterministic, captures and perf
cargo run --release -p game --example game_pc -- [disc.iso] [world | --title]   # in a window
cargo run --release -p game --example world_bench -- [disc.iso] [world | --all] [frames]
crates/game/tools/build-switch.sh [--debug]          # dist/slynx.nro (see switch-build.md)
```

Sly is played with player 1's controls (keyboard or gamepad); + opens the pause menu and skips movies, − (or Esc on
the PC) quits. In worlds
without Sly the free camera flies (left stick, right stick to look) and stands in for him.

### Object model and loop tests

- Unit tests on synthetic levels: hierarchy and preorder; proxies, overrides and module attachment; lookups by scope
  and through proxies; options and flags; movers; templates and stale handles; the clocks; progress rules; pickups
  and bottles; exits, buttons, trigger volumes, checkpoints and state machines; guards (detection, groups, attacks,
  stun and knock-out); alarms and each sensor kind; breakables and rewards; hazards, bombs and blasts, conveyors,
  baskets; dialogues; emitters, explosions, lightning and darkening; the vault; notices across frames; pause and the
  frame-step clamp; determinism; the audio frame; lens and fog.
- Disc tests (`tests/world_disc.rs`, `SLYNX_DISC_SLY1`): transforms.md 8; for all 46 worlds, one object per placement
  of the stream for every class checked, the 31 stock templates and one world mesh, and the disc totals of clue
  bottles (595), coins (950), charms (43), life tokens (55), keys (28), hourglasses (22), buttons (232), trigger
  volumes (461 and 87), volumes (98), breakables (1,728), pieces (1,609), exits (114) and checkpoints (51); every
  world's scripts, player, physics and loop run 90 frames, twice, with identical state hashes; no world refuses an
  outer module, and no write or read of options 127, 205, 844, 848, 880 or 1084 fails.
- `crates/game/tests/disc.rs`: every world uploads and runs on the null renderer; Paris runs deterministically for 240
  frames; a default-exit request moves from Splash to Paris through the wipe with the progress carried over; a
  movie plays, holds the world, decodes frames on time and is skipped (an unknown movie, or no movie source, is
  dropped); a new game in a slot auto-saves on loading Paris and on a key, and a fresh session's title continues
  it with the key and coins. `crates/game/tests/disc_sly2.rs` (`SLYNX_DISC_SLY2`): the Sly 2 hub loads, draws and
  runs 120 frames deterministically, and every Sly 2 world loads on the null renderer.

### Performance

Engine update per frame (`world_bench`, release, PC, with the player, physics and collision, guards, sensors and
effects; 600 to 1,200 fixed frames): Paris 0.039 ms mean and 0.065 ms at the 99th percentile (2,252 objects, 252
ticking); the busiest world, A Rocky Start, 0.155 ms mean and 0.31 ms at the 99th percentile (3,673 objects, 368
ticking); Boneyard Casino 0.086 ms; most worlds 0.02 to 0.06 ms. Starting a world (objects, behaviours, scripts,
collision and physics bodies, post-load) takes 0.2 to 33 ms, 75 ms for The Swamp's Dark Center. The harness's
`sly1-cpu` run of Paris (600 frames): update 0.069 ms, renderer build 0.049 ms, whole frame 0.15 ms mean, and a
second run matches.

### Sly 1 from start to finish

`crates/game/tests/smoke_sly1_route.rs` plays the 46 worlds in story order in one session and prints one row a world.
It sets the player down next to each target (**placed**) and lets the game's rules do the rest; what play cannot
complete is **forced** and counted (`FORCED`, which may only go down). Placing says nothing about whether the way there
can be walked. `SLYNX_SLY1_EPISODES=1,3` and `SLYNX_SLY1_WORLD=<n>` limit it.

- **Works**: every world loads; every level key (outside the minigames), every vault
  but world 18's, and every hub door; every exit but those of
  worlds 40 and 42 (and 9, whose exit needs its win); the Hideout's selector; the bosses of worlds 11, 20, 29 and 38; every
  row's progress survives a save and a reload.
- **Forced** (18): the 13 minigames (worlds 9, 15, 16, 25, 27, 28, 34, 35, 37, 39, 40, 42, 43: classes 20 to 22, 24 to
  26, 29, 66 to 69, 72, 95 and 104 have no behaviour), the exits of 9, 40 and 42, and the boss of 45
  (classes 27, 74, 75).
- World 18's vault is forced as well: 8 of its 40 bottles come out of a slot machine whose hook the player hangs from.
  The machine works, but the guards there kill the route's player before all are collected.

**The rhythm duel** (world 29, `behavior::sly1::rhythm`; its state is `World::shared.rhythm`): the figure (class 28)
runs the beat clock, throws what the sequence (class 144) lists, and answers with the pad while it has control
(`World::shared.driving`, so the on-foot player is idle and unhurt); the boss (class 19) is a guard that fights only in
the machine's four fight states, on the beat, and loses one hit in each. A tempo starts with the next measure. The route
plays every note; a second test loses a turn (a charm, then a life), restarts at the checkpoint with one hit kept, and
wins.

What Sly 1 alone does (`World::sly1_meanings`): nothing hurts the player while "hands off" is on (a jump guide
without option 1130 = 0, a clip with option 180, world methods 578 and 579, a confrontation), and most guards do not see
them; moving solids carry the player, and perches, pipes, hooks and ledges
follow their objects (`SlyPlayer::follow_world`); water hurts inside its own shape, not its bounds; contact buttons,
hazards and barriers work from the player's touch; a barrier stops only what it is meant for, the player as well as
guards, thrown objects and what they see (`QueryFilter::through`), and nobody stands on one; water, trigger volumes,
searchlight beams and hazard volumes stop nothing (`Body::volume`), and trigger and hazard volumes test the player's
origin, 90 above the feet; guards patrol, keep their footing and hit through their effect
objects; an attack hurts a guard if its reaction (option 110; 111 to 114 by attack) has bit 32; a script can force a
guard's state (stream method 663) until it lets go; events raised while a handler runs are handled before those
already queued; a script that locks the player (131) or takes their contacts (139) keeps them safe and in
place; hanging from a hook presses the hang button it belongs to; the dials need every bottle.

Stand-ins [I], each marked in the code:

- **Guards**: a guard walks the route of his segment 404, at the segment's own time; the sweep covers 100 degrees to each
  side, and reaches 277 ahead (measured on the disc's cane shape, OID 126, through segment 251); an attack effect hits within 60 of its shape (120 from its position without one), and guards without effect
  objects hit at once, blunt; a guard a script moves more than 200 gets a new post there. A guard within 120 of his
  route is back on it, keeps 60 from walls and stands at most 300 above the ground.
- **The bosses** (`behavior::sly1::bosses`, guards.md 8). **Raleigh** hops from pad to pad toward the player and, from
  the pad next to them, onto them (each hop at most 1,100 long and 300 high); his body's bottom is 32 below his origin;
  he walks back to his perch and is put there after 5 s at the latest. The roof of **Muggshot**'s world is fought from
  the perch points around it: its crystals are in the cane's reach from nowhere else. **Muggshot**'s gun is a launcher (class 140),
  which has no behaviour: the first of his four shots counts for all, is there at once, goes to where the player was
  half a second before, reaches 150, and puts out a crystal it hits. He shoots when a line to the player is clear, a
  simplification: the original clears a cylinder of radius 150 and, if that is blocked, one to where the player will be
  in 0.25 s. The frames of his aim and first shot (37 and 70) come from his clip 1732 in world 20 and the shot's OID
  (1715) from his launcher's record there; that 37 is the aim is a guess. The 1.4 s between his attacks in the second
  fight are a stand-in. **The Panda King**'s attack effects are out of the
  world until a clip brings them; his thrown fire (a launcher too) does nothing yet. Two hits on a boss are half a
  second apart at least.
- **Perch points**: the player can swing from one, and one he is put on (by a guide) holds him.
- **Ledges** of characters cannot be grabbed (beside a boss that jumps, the player went along).
- **Jump guides** (class 143): the moves are read from the kinds of their objects; the player goes straight or in an arc.
- **Rhythm duel**: a sequence starts at once, not when the music reaches its section, and the music's section is not
  chosen; the notes fly straight from the boss' hand to the figure and arrive when their window closes; a playback bound
  to the beat takes its speed from the segment's length; which throwing clip goes with which button.
- **Dialogues** without an anchor that proxies place are remembered by the proxy's OID: worlds 8, 20 and 29 have several
  with one OID.
- **Scripts**: playback options 191 root, 192 time, 193 speed; option 13 as "is below"; option 152 as the world position;
  555 to 557 as visited, goal done and vault open.
- **Props**: the vault's dials are in the order of the record; objects joining or leaving through animation events do it
  at once; a touch is within 4 units of the capsule; the Hideout's selector states are read from its script.
- **Riding**: the solid that carries the player is at most 15 below his feet; one that jumps more than 300 in a frame
  leaves him behind.

### Open questions

1. **Actions without a meaning.** Script action calls no behaviour implements have no effect and are counted in
   `World::unhandled_actions` (not script errors). In a 90-frame run of each of the 46 worlds, by option (calls; worlds):
   90 (1; 8), 126 (6; 41), 228 (1; 21), 282 (4; 27, 35, 43, 45), 283 (2; 12), 613 (27; 17), 737 (1; 17),
   738 (1; 39), 888 (5; 1, 17, 36, 41, 43), 913 (29; 24, 27, 35, 42), 914 (156; 15, 38, 40, 42), 915 (2; 38, 40), 1087
   (30; 16, 37), 1088 (15; 37), 1147 (1; 45). Longer play adds 677 (16, 37), 606, 607 (20) and 732 (3, 11, 38).
2. **Options read as nothing.** Script reads of options with no encoding that nothing set return `()`. World options 555
   to 557 and 563, 176, 152, 185, 186, 514 and 1103 are answered now. Not known: 916 (class 140), 7 (class 123), 624
   (bottles), 686 / 688 (proximity guards), 229 (breakables), 8, 266, 283, 12, 11, 151, 1078 and 6.
3. **Remaining script errors.** The 90-frame runs of all 46 worlds have 3: two `TooDeep` in world 15 (a handler that
   recurses until the game's state changes) and one host error for option 932 in world 40.
4. **Saves.** A slot keeps the level flags, bottles, keys, vaults, episodes and script values. The dialogue flags are not
   filled (their mapping to dialogue anchors is not described), nor are the lock groups' bits. Start skipping a movie is
   our choice.
5. **Placeholders** left (marked in the code): the clue bottles' touch radius without option 133. Replaced from the
   spec answers: the walkers' turning (physics.md 5.1: F = 25·r, T = 0.25/√r), the emitters' distance (the
   drawable's maximum draw distance × max(1, k / field of view), unparented emitters always, groups as one),
   hazards (no reach, no repeat timer: the player's immunity), sensors (beams against the player's mesh,
   searchlights the origin, plates real contacts; the probe as a sphere of 60 centred 15 up), the vault (250 from
   its marker, OID 892), the attacks (the four effect shapes and the aiming rule, player-moves.md 6), pickups (the
   collect-radius sphere against the player's shape).
6. **Bomb actions.** Script actions on bombs (detonate, light) are not described; bombs go off from hits and blasts.
7. **Sly 2 and Sly 3 world options.** Their lens and fog stay at the defaults: the Sly 1 option IDs are applied only
   to Sly 1 worlds (`World::sly1_meanings`) in `Game::new`, the free camera and the follow camera.
