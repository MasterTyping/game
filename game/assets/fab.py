"""받은 FBX와 텍스처를 게임이 읽는 GLB 하나로 묶는다.

blender --background --factory-startup --python game/assets/fab.py -- 결과.glb FBX폴더 텍스처폴더 모형=텍스처 ...

모형 하나가 메시 하나가 된다. 텍스처는 1024 크기로 맞춘다.
"""

import sys
from pathlib import Path

import bpy

SIZE = 1024

out, meshes, textures, *pairs = sys.argv[sys.argv.index("--") + 1:]
bpy.ops.wm.read_factory_settings(use_empty=True)
materials = {}


def find(folder, name):
    found = sorted(Path(folder).rglob(name))
    if not found:
        sys.exit(f"{folder}에 {name}이 없습니다")
    return str(found[0])


def material(texture):
    if texture not in materials:
        image = bpy.data.images.load(find(textures, texture))
        image.scale(SIZE, SIZE)
        m = materials[texture] = bpy.data.materials.new(texture)
        m.use_nodes = True
        nodes = m.node_tree.nodes
        shader = next(n for n in nodes if n.type == "BSDF_PRINCIPLED")
        picture = nodes.new("ShaderNodeTexImage")
        picture.image = image
        m.node_tree.links.new(picture.outputs["Color"], shader.inputs["Base Color"])
    return materials[texture]


for pair in pairs:
    name, texture = pair.split("=")
    before = set(bpy.data.objects)
    bpy.ops.import_scene.fbx(filepath=find(meshes, name + ".fbx"))
    new = [o for o in bpy.data.objects if o not in before]
    parts = [o for o in new if o.type == "MESH"]
    bpy.ops.object.select_all(action="DESELECT")
    for o in parts:
        # 게임은 노드 변환을 읽지 않으므로 정점에 적용한다.
        o.data = o.data.copy()
        o.data.transform(o.matrix_world)
        o.parent = None
        o.matrix_world.identity()
        o.select_set(True)
    bpy.context.view_layer.objects.active = parts[0]
    if len(parts) > 1:
        bpy.ops.object.join()
    o = bpy.context.object
    o.name = o.data.name = name
    o.data.materials.clear()
    o.data.materials.append(material(texture))
    for other in new:
        if other not in parts:
            bpy.data.objects.remove(other)
    print("PART", name, len(o.data.polygons), [round(v, 2) for v in o.dimensions])

bpy.ops.export_scene.gltf(filepath=out, export_format="GLB", export_yup=True,
                          export_image_format="JPEG", export_image_quality=88)
