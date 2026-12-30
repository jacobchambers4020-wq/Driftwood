"""Pictures of a beast: python3 look_beast.py megalodon out.png"""
import bpy, sys, math, os
from mathutils import Vector
name, out = sys.argv[1:3]
bpy.ops.wm.open_mainfile(filepath=os.path.join(os.path.dirname(os.path.abspath(__file__)), f"beast_{name}.blend"))
sc = bpy.context.scene
w = bpy.data.worlds.new("sky"); sc.world = w; w.use_nodes = True
w.node_tree.nodes["Background"].inputs[0].default_value = (0.55, 0.66, 0.80, 1)
l = bpy.data.objects.new("sun", bpy.data.lights.new("sun", "SUN")); l.data.energy = 3.4
l.rotation_euler = (math.radians(48), math.radians(28), math.radians(150)); bpy.context.collection.objects.link(l)
c = bpy.data.objects.new("cam", bpy.data.cameras.new("cam")); bpy.context.collection.objects.link(c); sc.camera = c
sc.render.engine = "CYCLES"; sc.cycles.samples = 16; sc.cycles.use_denoising = False
sc.view_settings.view_transform = "AgX"
V = {"megalodon": [((1.9, 1.7, .25), (0, .05, 0), 38), ((.55, 1.75, -.16), (0, .55, -.02), 45)], "kraken": [((3.2, 5.2, 1.6), (0, 0, .3), 32), ((.6, 2.4, .7), (0, 0, .5), 40)],
     "serpent": [((3.4, .8, 1.2), (0, -2.2, 0), 26), ((.85, 1.05, .15), (0, .02, 0), 42)], "crab": [((1.9, 3.4, 1.9), (0, .1, 0), 36), ((-3.0, 2.0, .5), (0, .1, 0), 36)]}[name]
from PIL import Image
pic = Image.new("RGB", (1600, 600))
for i, (at, to, lens) in enumerate(V):
    c.location = at; c.data.lens = lens
    c.rotation_euler = (Vector(to) - Vector(at)).to_track_quat("-Z", "Y").to_euler()
    sc.render.resolution_x, sc.render.resolution_y = 800, 600
    sc.render.filepath = f"/tmp/beast{i}.png"
    bpy.ops.render.render(write_still=True)
    pic.paste(Image.open(f"/tmp/beast{i}.png").convert("RGB"), (i * 800, 0))
pic.save(out)
