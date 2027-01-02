"""The same people for a small laptop: far fewer triangles and small pictures, from people.blend (made by people.py).
    python3 low.py          writes ../game/data/people_low.glb
    python3 low.py birds    the Skyborn, from birds.blend: ../game/data/birds_low.glb
    python3 low.py bears    the Frostkin, from bears.blend: ../game/data/bears_low.glb
    python3 low.py fish     the fish folk, from fish.blend: ../game/data/fish_low.glb"""
import bpy, os, sys
WHO = sys.argv[1] if len(sys.argv) > 1 else "people"
HERE = os.path.dirname(os.path.abspath(__file__))
bpy.ops.wm.open_mainfile(filepath=os.path.join(HERE, WHO + ".blend"))
if WHO == "bears":
    # (their heads are made over for this: `python3 bearfolk.py --chunky brownbear whitebear redbear blackbear`)
    heads = ("brownbear", "whitebear", "redbear", "blackbear")
    bones = next(o for o in bpy.data.objects if o.type == "ARMATURE")
    for h in heads: bpy.data.objects.remove(bpy.data.objects[h])
    with bpy.data.libraries.load(os.path.join(HERE, "bears_small.blend")) as (src, dst): dst.objects = [n for n in src.objects if n in heads]
    for o in dst.objects:
        bpy.context.collection.objects.link(o); o.parent = bones
        for m in o.modifiers:
            if m.type == "ARMATURE": m.object = bones
TRIS = {"coat": 7500, "head": 2600, "hair_long": 5600, "hair_tied": 4200, "legs": 2600, "hands": 1100, "shirt": 3000, "beard": 900, "tricorn": 900, "cap": 700, "bandana": 700, "sword": 500, "plume": 420, "epaulettes": 420,
        "reef": 3000, "shark": 3000, "angler": 3400, "octopus": 4200, "eel": 2800, "puffer": 3400, "webbed": 1500, "bare_legs": 2600, "eagle": 3600, "hawk": 3600, "owl": 3800, "falcon": 3600, "raven": 3600, "macaw": 3600, "hornowl": 3900, "scarf": 700, "goggles": 420, "quiver": 700, "spear": 300, "satchel": 700, "wings": 3000, "talons": 3000, "gloves": 1100, "crown": 500, "backfin": 260,
        "brownbear": 5200, "whitebear": 5200, "redbear": 5200, "blackbear": 5200, "braids": 900, "mane": 1600, "specs": 300, "paws": 1400, "bearfeet": 3000, "mantle": 1800, "apron": 900, "hammer": 360, "coil": 500, "lamp": 400}
SIZE = {"coat": 512, "shirt": 512, "head": 512, "legs": 512}


def unlined(o):
    """Takes away what nobody can see of a shirt (its lining, and the chest under it): thinned, they'd come through the cloth."""
    import bmesh, math
    from mathutils import Vector
    from mathutils.bvhtree import BVHTree
    b = bmesh.new(); b.from_mesh(o.data)
    tree = BVHTree.FromBMesh(b)
    # (evenly round a ball)
    ways = [Vector((math.cos(k * 2.39996) * math.sqrt(1 - z * z), math.sin(k * 2.39996) * math.sqrt(1 - z * z), z)) for k in range(96) for z in [1 - (k + 0.5) / 48]]
    gone = []
    for f in b.faces:
        # (the pieces' faces look inward: the game draws both sides of them)
        n = -f.normal
        c = f.calc_center_median() + n * 0.0006
        out = [w for w in ways if w.dot(n) > 0.15]
        seen = sum(tree.ray_cast(c, w)[0] is None for w in out) / max(1, len(out))
        skin = "skin" in o.data.materials[f.material_index].name
        if seen < (0.10 if skin else 0.22) or skin and (c.z < 1.33 or c.y < 0):
            gone.append(f)
    print("unlined:", len(gone), "of", len(b.faces))
    bmesh.ops.delete(b, geom=gone, context="FACES")
    b.to_mesh(o.data); b.free()


for o in [o for o in bpy.data.objects if o.type == "MESH"]:
    if o.name == "shirt":
        unlined(o)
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
bpy.ops.export_scene.gltf(filepath=os.path.join(HERE, f"../game/data/{WHO}_low.glb"), export_format="GLB", export_image_format="JPEG", export_image_quality=92, export_skins=True, export_animations=False, export_vertex_color="NONE", export_rest_position_armature=True)
