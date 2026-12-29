"""Pictures of a ship: python3 look_ship.py ship_brig folder [view,view]"""
import bpy, sys, math, os
from mathutils import Vector
name, out = sys.argv[1], sys.argv[2]
views = sys.argv[3].split(",") if len(sys.argv) > 3 else ["side", "bow", "stern", "deck"]
bpy.ops.wm.open_mainfile(filepath=os.path.join(os.path.dirname(os.path.abspath(__file__)), name + ".blend"))
sc = bpy.context.scene
w = bpy.data.worlds.new("sky"); sc.world = w; w.use_nodes = True
w.node_tree.nodes["Background"].inputs[0].default_value = (0.55, 0.66, 0.80, 1)
l = bpy.data.objects.new("sun", bpy.data.lights.new("sun", "SUN")); l.data.energy = 3.4; l.data.angle = 0.03
l.rotation_euler = (math.radians(48), math.radians(28), math.radians(20)); bpy.context.collection.objects.link(l)
L = max(o.dimensions.y for o in bpy.data.objects if o.type == "MESH") if name != "figures" else 3
c = bpy.data.objects.new("cam", bpy.data.cameras.new("cam")); bpy.context.collection.objects.link(c); sc.camera = c
sc.render.engine = "CYCLES"; sc.cycles.samples = 20; sc.cycles.use_denoising = False
sc.view_settings.view_transform = "AgX"
if name == "figures":
    for i, o in enumerate(o for o in bpy.data.objects if o.type == "MESH"):
        o.location.x = (i - 2) * 2.3; o.rotation_euler.z = -0.7
    V = {"all": ((1.0, 13.5, 2.0), (0, 0, 0.2), 45)}
else:
    V = {"small": ((1.35, 1.0, 0.85), (0.24, 0.0, 0.22), 35), "in": ((0.30, -0.62, 0.62), (0.05, 0.0, 0.05), 35), "side": ((1.15, 0.2, 0.35), (0, 0.02, 0.24), 35), "bow": ((0.62, 0.95, 0.24), (0, 0.10, 0.20), 35), "stern": ((0.34, -0.85, 0.22), (0, 0, 0.18), 35), "deck": ((0.02, -0.36, 0.30), (0, 0.10, 0.09), 24), "gun": ((0.33, 0.06, 0.13), (0, 0.0, 0.07), 35), "sternclose": ((0.10, -0.80, 0.12), (0, -0.45, 0.11), 45), "bowclose": ((0.26, 0.86, 0.14), (0, 0.52, 0.08), 45), "midclose": ((0.42, 0.12, 0.11), (0.06, 0.04, 0.07), 40), "quarter": ((-0.03, 0.02, 0.19), (0.01, -0.30, 0.13), 26)}
    V = {k: (Vector(a) * L, Vector(b) * L, f) for k, (a, b, f) in V.items()}
for v in views:
    at, to, lens = V[v]
    c.location = at; c.data.lens = lens; c.data.clip_end = 500
    c.rotation_euler = (Vector(to) - Vector(at)).to_track_quat("-Z", "Y").to_euler()
    sc.render.resolution_x, sc.render.resolution_y = 960, 720
    sc.render.filepath = os.path.join(out, v + ".png")
    bpy.ops.render.render(write_still=True)
