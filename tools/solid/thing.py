"""blender -b -P thing.py -- <name> <folder with ham/ hiza/> <out folder>: a thing that never bends: <name>.fbx and its paintings. What ground.py made lies in the out folder as <name>.obj, in the engine's axes, and has none of its own."""
import bpy, sys, json, os
from mathutils import Matrix
name, src, out = sys.argv[sys.argv.index('--') + 1:]
bpy.ops.wm.read_factory_settings(use_empty=True); S = bpy.context.scene; os.makedirs(out, exist_ok=True)
own = os.path.exists(f'{out}/{name}.obj')
if own:
    bpy.ops.wm.obj_import(filepath=f'{out}/{name}.obj', forward_axis='Y', up_axis='Z'); o = bpy.context.selected_objects[0]; o.data.transform(Matrix.Diagonal((1, -1, 1, 1)) @ o.matrix_world); o.matrix_world = Matrix(); o.data.flip_normals()
    o.data.materials.clear(); o.data.materials.append(bpy.data.materials.new(name))
else:
    bpy.ops.import_scene.gltf(filepath=f'{src}/ham/{name}.glb'); o = next(o for o in bpy.data.objects if o.type == 'MESH')
    M = Matrix(json.load(open(f'{src}/hiza/{name}.json'))) @ o.matrix_world; o.parent = None; o.data.transform(M); o.matrix_world = Matrix()
# What stands round the board is never seen from near: a third of the corners is enough, its normals keep the rest.
if len(o.data.polygons) > 12000 and not own:
    m = o.modifiers.new('less', 'DECIMATE'); m.ratio = 9000 / len(o.data.polygons); bpy.context.view_layer.objects.active = o; bpy.ops.object.modifier_apply(modifier='less')
bpy.ops.object.select_all(action='DESELECT'); o.select_set(True); bpy.context.view_layer.objects.active = o
bpy.ops.object.mode_set(mode='EDIT'); bpy.ops.mesh.select_all(action='SELECT'); bpy.ops.mesh.remove_doubles(threshold=0.01); bpy.ops.object.mode_set(mode='OBJECT')
if o.data.has_custom_normals: o.data.free_normals_split()
o.data.use_auto_smooth = False; o.data.polygons.foreach_set('use_smooth', [True] * len(o.data.polygons)); o.name = name
m = o.data.materials[0]; m.name = name; b = own or next(x for x in m.node_tree.nodes if x.type == 'BSDF_PRINCIPLED')
def img(sock):
    todo = [sock]
    while todo:
        for l in todo.pop().links:
            if l.from_node.type == 'TEX_IMAGE': return l.from_node.image
            todo += list(l.from_node.inputs)
for sock, t in () if own else (('Base Color', 'd'), ('Roughness', 'm'), ('Normal', 'n')):
    i = img(b.inputs[sock]); i.filepath_raw = f'{out}/{name}_{t}.png'; i.file_format = 'PNG'; i.save()
S.unit_settings.scale_length = 0.01
bpy.ops.export_scene.fbx(filepath=f'{out}/{name}.fbx', use_selection=True, object_types={'MESH'}, bake_anim=False, mesh_smooth_type='FACE', apply_unit_scale=True, global_scale=1.0, axis_forward='-Z', axis_up='Y')
up = sum(p.normal.z * p.area for p in o.data.polygons) / sum(p.area for p in o.data.polygons); assert not own or name == 'shaft' or (up > .1 if name != 'far' else o.data.polygons[0].normal.x < -.9), 'inside out'
print('BITTI', name, len(o.data.polygons), round(up, 2))
