"""Pictures of a temple, out of the water: python3 look_temple.py nave out.png"""
import bpy, sys, math, os
from mathutils import Vector
from PIL import Image
name, out = sys.argv[1:3]
bpy.ops.wm.open_mainfile(filepath=os.path.join(os.path.dirname(os.path.abspath(__file__)), f"temple_{name}.blend"))
sc = bpy.context.scene
w = bpy.data.worlds.new("sky"); sc.world = w; w.use_nodes = True
w.node_tree.nodes["Background"].inputs[0].default_value = (0.55, 0.66, 0.80, 1)
l = bpy.data.objects.new("sun", bpy.data.lights.new("sun", "SUN")); l.data.energy = 3.4
l.rotation_euler = (math.radians(48), math.radians(28), math.radians(150)); bpy.context.collection.objects.link(l)
c = bpy.data.objects.new("cam", bpy.data.cameras.new("cam")); bpy.context.collection.objects.link(c); sc.camera = c
sc.render.engine = "CYCLES"; sc.cycles.samples = 16; sc.cycles.use_denoising = False
sc.view_settings.view_transform = "AgX"
pic = Image.new("RGB", (1600, 600))
for i, (at, to, lens) in enumerate((((1.7, 2.9, 1.3), (0, 0, .25), 38), ((.1, 1.9, .28), (0, -.2, .25), 26))):
    c.location = at; c.data.lens = lens
    c.rotation_euler = (Vector(to) - Vector(at)).to_track_quat("-Z", "Y").to_euler()
    sc.render.resolution_x, sc.render.resolution_y = 800, 600
    sc.render.filepath = f"/tmp/temples/t{i}.png"
    bpy.ops.render.render(write_still=True)
    pic.paste(Image.open(f"/tmp/temples/t{i}.png").convert("RGB"), (i * 800, 0))
pic.save(out)
