"""blender -b -P rig.py -- <name> <folder with ham/ hiza/> <out folder> [sheet]
Gives a generated model its skeleton and writes <name>.fbx and its three paintings; `sheet` shows every move instead. The moves themselves go to the game by moves.py."""
import bpy, sys, json, os, math
import numpy as np
from mathutils import Matrix, Vector
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from cast import CAST, WEAPONS, TRIM
from body import *
name, src, out, *more = sys.argv[sys.argv.index('--') + 1:]
body, moves = CAST[name]
bpy.ops.wm.read_factory_settings(use_empty=True); S = bpy.context.scene; S.render.fps = 30

def load(n, extra=Matrix()):
    old = set(bpy.data.objects); bpy.ops.import_scene.gltf(filepath=f'{src}/ham/{n}.glb')
    o = next(o for o in set(bpy.data.objects) - old if o.type == 'MESH'); M = extra @ Matrix(json.load(open(f'{src}/hiza/{n}.json'))) @ o.matrix_world
    o.parent = None; o.data.transform(M); o.matrix_world = Matrix()
    for q in set(bpy.data.objects) - old - {o}: bpy.data.objects.remove(q)
    bpy.context.view_layer.objects.active = o; o.select_set(True)
    if n in TRIM:
        import bmesh
        b = bmesh.new(); b.from_mesh(o.data); bmesh.ops.delete(b, geom=[v for v in b.verts if TRIM[n](extra.inverted() @ v.co)], context='VERTS'); b.to_mesh(o.data); b.free()
    # The cuts of the texture split it into hundreds of shells, and weights need one skin.
    bpy.ops.object.mode_set(mode='EDIT'); bpy.ops.mesh.select_all(action='SELECT'); bpy.ops.mesh.remove_doubles(threshold=0.01); bpy.ops.object.mode_set(mode='OBJECT')
    o.data.use_auto_smooth = False; o.data.polygons.foreach_set('use_smooth', [True] * len(o.data.polygons)); o.data.free_normals_split() if o.data.has_custom_normals else None
    m = o.data.materials[0]; m.name = n; o.name = n; return o
def paint(o, n):
    """base colour, how rough and metal and shaded it is, and its small shapes"""
    m = o.data.materials[0]; b = next(x for x in m.node_tree.nodes if x.type == 'BSDF_PRINCIPLED')
    def img(sock):
        todo = [sock]
        while todo:
            for l in todo.pop().links:
                if l.from_node.type == 'TEX_IMAGE': return l.from_node.image
                todo += list(l.from_node.inputs)
    for sock, t in (('Base Color', 'd'), ('Roughness', 'm'), ('Normal', 'n')):
        i = img(b.inputs[sock]); i.filepath_raw = f'{out}/{n}_{t}.png'; i.file_format = 'PNG'; i.save()

me = load(name); os.makedirs(out, exist_ok=True)
arm = bpy.data.armatures.new('Armature'); rig = bpy.data.objects.new('Armature', arm); S.collection.objects.link(rig); bpy.context.view_layer.objects.active = rig
bpy.ops.object.mode_set(mode='EDIT')
for b, (par, h, t) in body.bones.items():
    e = arm.edit_bones.new(b); e.head, e.tail = Vector(h), Vector(t); e.parent = arm.edit_bones[par] if par else None
    e.use_deform = b not in ('root',) and not b.startswith('hold')
bpy.ops.object.mode_set(mode='OBJECT')
# ---- weights: by heat, and for whatever the heat doesn't reach by distance
bpy.ops.object.select_all(action='DESELECT'); me.select_set(True); rig.select_set(True); bpy.context.view_layer.objects.active = rig
bpy.ops.object.parent_set(type='ARMATURE_AUTO')
deform = [b for b in body.bones if arm.bones[b].use_deform]; X = np.array([v.co for v in me.data.vertices]); W = np.zeros((len(X), len(deform)))
at = {g.index: deform.index(g.name) for g in me.vertex_groups if g.name in deform}
for v in me.data.vertices:
    for g in v.groups:
        if g.group in at: W[v.index, at[g.group]] = g.weight
lost = W.sum(1) < 1e-3
def far(b):
    _, h, t = body.bones[b]; d = t - h; u = np.clip((X[lost] - h) @ d / (d @ d), 0, 1); return np.linalg.norm(X[lost] - h - u[:, None] * d, axis=1)
if lost.any(): D = np.stack([far(b) for b in deform], 1); w = 1 / np.maximum(D, 1)**6; W[lost] = w / w.sum(1, keepdims=True)
print('AGIRLIK', name, 'isiyla', int((~lost).sum()), 'uzaklikla', int(lost.sum()))
from cast import REFINE
if name in REFINE: W = REFINE[name](X, W, deform)
# Four bones a corner, that is what the engine takes.
i = np.argsort(-W, 1)[:, 4:]; np.put_along_axis(W, i, 0, 1); W /= W.sum(1, keepdims=True)
me.vertex_groups.clear(); G = [me.vertex_groups.new(name=b) for b in deform]
for v in range(len(X)):
    for b in np.nonzero(W[v] > .004)[0]: G[b].add([v], float(W[v, b]), 'REPLACE')
paint(me, name)
parts = [me]
for n, (bone, M) in WEAPONS.get(name, {}).items():
    if n[0] == 'w' and not os.path.exists(f'{src}/hiza/{n}.json'): print('EKSIK', n); continue
    o = load(n, Matrix(M)) if n[0] == 'w' else M(bpy, n); paint(o, n) if n[0] == 'w' else None
    o.vertex_groups.clear()
    for b, idx in (bone(o) if callable(bone) else {bone: range(len(o.data.vertices))}).items(): o.vertex_groups.new(name=b).add(list(idx), 1, 'REPLACE')
    o.modifiers.new('Armature', 'ARMATURE').object = rig; o.parent = rig; parts.append(o)

rest = {b: np.array(arm.bones[b].matrix_local) for b in body.bones}
for p in rig.pose.bones: p.rotation_mode = 'QUATERNION'
last = {}
def key(f, spec):
    R, P, size = body.pose(**spec); now = {}
    for b, (par, h, t) in body.bones.items():
        M = np.eye(4); M[:3, :3] = R[b] @ rest[b][:3, :3]; M[:3, 3] = P[b]; now[b] = M
        L = np.linalg.inv(rest[b]) @ (rest[par] @ np.linalg.inv(now[par]) if par else np.eye(4)) @ M
        q = Matrix(L.tolist()); pb = rig.pose.bones[b]; quat = q.to_quaternion()
        if b in last and last[b].dot(quat) < 0: quat.negate()
        last[b] = quat; pb.rotation_quaternion = quat; pb.location = q.to_translation(); pb.scale = (size.get(b, 1),) * 3
        pb.keyframe_insert('rotation_quaternion', frame=f); pb.keyframe_insert('location', frame=f); pb.keyframe_insert('scale', frame=f)
line = timeline(moves)
if more:
    for f, spec in line: key(f, spec)
    S.frame_start, S.frame_end = 0, line[-1][0]

if more:
    S.render.engine = 'BLENDER_EEVEE'; S.eevee.use_gtao = True; S.eevee.gtao_distance = 40; S.eevee.taa_render_samples = 8; S.view_settings.view_transform = 'Standard'
    w = bpy.data.worlds.new('w'); S.world = w; w.use_nodes = True; w.node_tree.nodes['Background'].inputs[0].default_value = (.4, .5, .62, 1); w.node_tree.nodes['Background'].inputs[1].default_value = .8
    sun = bpy.data.objects.new('sun', bpy.data.lights.new('sun', 'SUN')); sun.data.energy = 3.5; sun.data.color = (1, .88, .7); sun.rotation_euler = (math.radians(48), 0, math.radians(35)); S.collection.objects.link(sun)
    q = bpy.data.meshes.new('g'); q.from_pydata([(-900, -900, 0), (900, -900, 0), (900, 900, 0), (-900, 900, 0)], [], [(0, 1, 2, 3)]); g = bpy.data.objects.new('g', q); S.collection.objects.link(g); gm = bpy.data.materials.new('g'); gm.use_nodes = True; gm.node_tree.nodes['Principled BSDF'].inputs['Base Color'].default_value = (.24, .2, .16, 1); g.data.materials.append(gm)
    cam = bpy.data.objects.new('c', bpy.data.cameras.new('c')); S.collection.objects.link(cam); S.camera = cam; cam.data.clip_start, cam.data.clip_end = 100, 9000; cam.data.angle = 2 * math.atan(max(X.max(0) - X.min(0)) * .68 / 1500)
    S.render.resolution_x = S.render.resolution_y = 380; tiles = [0, 24] + [50 + 3 * k for k in range(8)] + [f for f, _ in line if f >= 80 and f % 2 == 0]
    d = Vector((.35, -.78, .53)).normalized(); c = Vector((0, 0, X[:, 2].max() * .48)); cam.location = c + d * 1500; cam.rotation_euler = (-d).to_track_quat('-Z', 'Y').to_euler()
    for k, f in enumerate(tiles): S.frame_set(f); S.render.filepath = f'{out}/{name}-{k:02}.png'; bpy.ops.render.render(write_still=True)
else:
    S.unit_settings.scale_length = 0.01  # not before: the importer would make everything a hundred times as large
    bpy.ops.object.select_all(action='DESELECT'); [o.select_set(True) for o in [rig] + parts]
    bpy.ops.export_scene.fbx(filepath=f'{out}/{name}.fbx', use_selection=True, object_types={'ARMATURE', 'MESH'}, add_leaf_bones=False, bake_anim=False, mesh_smooth_type='FACE', use_tspace=False, apply_unit_scale=True, global_scale=1.0, axis_forward='-Z', axis_up='Y')
print('BITTI', name, sum(len(p.data.polygons) for p in parts))
