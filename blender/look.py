"""Pictures of the people from people.blend: python3 look.py folder piece,piece,... [view,view]"""
import bpy, sys, math, os
WHO = os.environ.get("WHO", "people")
from mathutils import Vector
out, show = sys.argv[1], sys.argv[2].split(",")
views = sys.argv[3].split(",") if len(sys.argv) > 3 else ["front", "side", "back", "face"]
bpy.ops.wm.open_mainfile(filepath=os.path.join(os.path.dirname(os.path.abspath(__file__)), WHO + ".blend"))
sc = bpy.context.scene
for o in bpy.data.objects:
    if o.type == "MESH":
        o.hide_render = o.name not in show
# arms down, as they stand in the game
b = bpy.data.objects["bones"]
bpy.context.view_layer.objects.active = b
for a, s in (("L", 1), ("R", -1)):
    p = b.pose.bones["arm." + a]
    p.matrix = __import__("mathutils").Matrix.Translation(p.head) @ __import__("mathutils").Matrix.Rotation(-s * 0.56, 4, "Y") @ __import__("mathutils").Matrix.Translation(-p.head) @ p.matrix
    bpy.context.view_layer.update()
w = bpy.data.worlds.new("sky"); sc.world = w; w.use_nodes = True
w.node_tree.nodes["Background"].inputs[0].default_value = (0.55, 0.66, 0.80, 1)
w.node_tree.nodes["Background"].inputs[1].default_value = 0.7
l = bpy.data.objects.new("sun", bpy.data.lights.new("sun", "SUN")); l.data.energy = 3.6; l.data.angle = 0.03
l.rotation_euler = (math.radians(-48), math.radians(12), math.radians(-28)); bpy.context.collection.objects.link(l)
c = bpy.data.objects.new("cam", bpy.data.cameras.new("cam")); bpy.context.collection.objects.link(c); sc.camera = c
sc.render.engine = "CYCLES"; sc.cycles.samples = 24; sc.cycles.use_denoising = False
sc.view_settings.view_transform = "AgX"
V = {"front": ((0.7, 4.2, 1.35), (0, 0, 0.93), 50, 700, 1000), "side": ((-4.0, 1.4, 1.35), (0, 0, 0.93), 50, 700, 1000), "back": ((1.2, -4.2, 1.6), (0, 0, 0.93), 50, 700, 1000), "face": ((0.32, 0.95, 1.74), (0, 0.01, 1.70), 65, 900, 900), "head": ((0.62, 1.45, 1.80), (0, 0.0, 1.68), 65, 900, 900), "profile": ((-1.5, 0.35, 1.78), (0, 0.0, 1.66), 65, 900, 900), "chest": ((0.3, 1.5, 1.45), (0, 0, 1.28), 55, 900, 900), "hand": ((0.75, 0.75, 0.95), (0.25, 0.03, 0.90), 60, 800, 800)}
for v in views:
    at, to, lens, x, y = V[v]
    c.location = at; c.data.lens = lens
    c.rotation_euler = (Vector(to) - Vector(at)).to_track_quat("-Z", "Y").to_euler()
    sc.render.resolution_x, sc.render.resolution_y = x, y
    sc.render.filepath = os.path.join(out, v + ".png")
    bpy.ops.render.render(write_still=True)
