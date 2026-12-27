"""blender -b -P thing.py -- <name> <folder with ham/ hiza/> <out folder>: a thing that never bends: <name>.fbx and its paintings. What ground.py made lies in the out folder as <name>.obj, in the engine's axes, and has none of its own. <beast>-two: a second head, cut off the beast itself."""
import bpy, sys, json, os
import numpy as np
from mathutils import Matrix, Vector
name, src, out = sys.argv[sys.argv.index('--') + 1:]
bpy.ops.wm.read_factory_settings(use_empty=True); S = bpy.context.scene; os.makedirs(out, exist_ok=True)
own = os.path.exists(f'{out}/{name}.obj'); whose = name.removesuffix('-two')
# Where a neck begins, and what of the body belongs to the head.
HEAD = {'fox': ((62, 0, 102), lambda v: v.x > 64 and v.z > 50 and abs(v.y) < 40), 'shell': ((58, 0, 82), lambda v: v.x > 60 and v.z > 48), 'moth': ((84, 0, 98), lambda v: v.x > 82 and v.z > 68 or v.z > 128 and abs(v.y) < 32 and v.x > 40),
    'boar': ((92, 0, 116), lambda v: v.x > 94 and v.z > 45), 'toad': ((34, 0, 68), lambda v: v.x > 36 and v.z > 44), 'newt': ((50, 4, 46), lambda v: v.x > 54 and v.z > 16 and abs(v.y - 6) < 34)}
if own:
    bpy.ops.wm.obj_import(filepath=f'{out}/{name}.obj', forward_axis='Y', up_axis='Z'); o = bpy.context.selected_objects[0]; o.data.transform(Matrix.Diagonal((1, -1, 1, 1)) @ o.matrix_world); o.matrix_world = Matrix(); o.data.flip_normals()
    o.data.materials.clear(); o.data.materials.append(bpy.data.materials.new(name))
else:
    bpy.ops.import_scene.gltf(filepath=f'{src}/ham/{whose}.glb'); o = next(o for o in bpy.data.objects if o.type == 'MESH')
    M = Matrix(json.load(open(f'{src}/hiza/{whose}.json'))) @ o.matrix_world; o.parent = None; o.data.transform(M); o.matrix_world = Matrix()
# What stands round the board is never seen from near: a third of the corners is enough, its normals keep the rest.
if len(o.data.polygons) > 12000 and not own and name == whose:
    m = o.modifiers.new('less', 'DECIMATE'); m.ratio = 9000 / len(o.data.polygons); bpy.context.view_layer.objects.active = o; bpy.ops.object.modifier_apply(modifier='less')
bpy.ops.object.select_all(action='DESELECT'); o.select_set(True); bpy.context.view_layer.objects.active = o
bpy.ops.object.mode_set(mode='EDIT'); bpy.ops.mesh.select_all(action='SELECT'); bpy.ops.mesh.remove_doubles(threshold=0.01); bpy.ops.object.mode_set(mode='OBJECT')
if name != whose:
    import bmesh
    at, mine = HEAD[whose]; b = bmesh.new(); b.from_mesh(o.data); bmesh.ops.delete(b, geom=[v for v in b.verts if not mine(v.co)], context='VERTS')
    # What hangs loose after the cut goes.
    left, keep = set(b.verts), set()
    while left:
        part, todo = [], [left.pop()]
        while todo:
            v = todo.pop(); part.append(v)
            for e in v.link_edges:
                w = e.other_vert(v)
                if w in left: left.discard(w); todo.append(w)
        if len(part) > 60: keep.update(part)
    bmesh.ops.delete(b, geom=[v for v in b.verts if v not in keep], context='VERTS')
    for v in b.verts: v.co -= Vector(at)
    b.to_mesh(o.data); b.free()
if o.data.has_custom_normals: o.data.free_normals_split()
o.data.use_auto_smooth = False; o.data.polygons.foreach_set('use_smooth', [True] * len(o.data.polygons)); o.name = name
m = o.data.materials[0]; m.name = name; b = own or next(x for x in m.node_tree.nodes if x.type == 'BSDF_PRINCIPLED')
def img(sock):
    todo = [sock]
    while todo:
        for l in todo.pop().links:
            if l.from_node.type == 'TEX_IMAGE': return l.from_node.image
            todo += list(l.from_node.inputs)
def tame(i):
    """Moss that came out like a marker pen: its brightest greens and yellows get darker and a little greyer, the stone stays."""
    p = np.empty(len(i.pixels), np.float32); i.pixels.foreach_get(p); c = p.reshape(-1, 4)[:, :3]; g = c[:, 1]; low = c.min(1)
    w = np.where(g >= c.max(1) * .65, np.clip(((g - low) / np.maximum(g, 1e-3) - .4) / .3, 0, 1), 0)[:, None]
    n = c * (np.where(g > .36, .36 + (g - .36) * .3, g) / np.maximum(g, 1e-3))[:, None]; n = n * .82 + n.mean(1, keepdims=True) * .18
    c += (n - c) * w; i.pixels.foreach_set(p)
for sock, t in () if own or name != whose else (('Base Color', 'd'), ('Roughness', 'm'), ('Normal', 'n')):
    i = img(b.inputs[sock])
    if t == 'd' and name in ('g-rock', 'b-stone', 'b-rock'): tame(i)
    i.filepath_raw = f'{out}/{name}_{t}.png'; i.file_format = 'PNG'; i.save()
S.unit_settings.scale_length = 0.01
bpy.ops.export_scene.fbx(filepath=f'{out}/{name}.fbx', use_selection=True, object_types={'MESH'}, bake_anim=False, mesh_smooth_type='FACE', apply_unit_scale=True, global_scale=1.0, axis_forward='-Z', axis_up='Y')
up = sum(p.normal.z * p.area for p in o.data.polygons) / sum(p.area for p in o.data.polygons); assert not own or name == 'shaft' or (up > .1 if name != 'far' else o.data.polygons[0].normal.x < -.9), 'inside out'
print('BITTI', name, len(o.data.polygons), round(up, 2))
