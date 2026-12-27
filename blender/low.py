"""The same people for a small laptop: far fewer triangles and small pictures, from people.blend (made by people.py).
    python3 low.py      writes ../game/data/people_low.glb"""
import bpy, os
HERE = os.path.dirname(os.path.abspath(__file__))
bpy.ops.wm.open_mainfile(filepath=os.path.join(HERE, "people.blend"))
TRIS = {"coat": 7500, "head": 2600, "hair_long": 5600, "hair_tied": 4200, "legs": 2600, "hands": 1100, "shirt": 2000, "beard": 900, "tricorn": 900, "cap": 700, "bandana": 700, "sword": 500, "plume": 420, "epaulettes": 420}
SIZE = {"coat": 512, "head": 512, "legs": 512}
for o in [o for o in bpy.data.objects if o.type == "MESH"]:
    bpy.context.view_layer.objects.active = o
    n = sum(len(p.vertices) - 2 for p in o.data.polygons)
    # (joins the split corners first, or thinning tears the cloth open along them)
    w = o.modifiers.new("weld", "WELD"); w.merge_threshold = 0.0004
    while o.modifiers[0].name != "weld":
        bpy.ops.object.modifier_move_up(modifier="weld")
    bpy.ops.object.modifier_apply(modifier="weld")
    m = o.modifiers.new("thin", "DECIMATE")
    m.ratio = min(1, TRIS.get(o.name, 800) / n)
    while o.modifiers[0].name != "thin":
        bpy.ops.object.modifier_move_up(modifier="thin")
    bpy.ops.object.modifier_apply(modifier="thin")
    print(o.name, n, "->", len(o.data.polygons))
for i in bpy.data.images:
    if i.size[0] > 1:
        s = SIZE.get(i.name.rsplit("_", 1)[0], 256)
        i.scale(s, s)
        i.pack()
# no grain pictures: they cost a lot and can't be seen on a small screen
for m in bpy.data.materials:
    if m.use_nodes:
        for n in [n for n in m.node_tree.nodes if n.type == "NORMAL_MAP"]:
            m.node_tree.nodes.remove(n)
bpy.ops.export_scene.gltf(filepath=os.path.join(HERE, "../game/data/people_low.glb"), export_format="GLB", export_image_format="JPEG", export_image_quality=92, export_skins=True, export_animations=False, export_vertex_color="NONE", export_rest_position_armature=True)
