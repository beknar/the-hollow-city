"""
Blender MCP / CLI export helper for The Hollow City.

Enforces AGENTS.md standards:
- 1 Blender Unit = 1 Meter
- Applies Rotation & Scale transforms before export
- Triangulates meshes cleanly on glTF 2.0 (.glb) export
- Exports NLA animation tracks and Principled BSDF PBR materials
"""

import os
import sys
import bpy


def normalize_and_export_glb(output_path: str) -> None:
    bpy.ops.object.select_all(action="DESELECT")
    for obj in bpy.context.scene.objects:
        if obj.type in {"MESH", "ARMATURE"}:
            obj.select_set(True)
            bpy.context.view_layer.objects.active = obj

    bpy.ops.object.transform_apply(location=False, rotation=True, scale=True)

    os.makedirs(os.path.dirname(os.path.abspath(output_path)), exist_ok=True)
    bpy.ops.export_scene.gltf(
        filepath=output_path,
        export_format="GLB",
        use_selection=True,
        export_yup=True,
        export_apply=True,
        export_texcoords=True,
        export_normals=True,
        export_tangents=True,
        export_materials="EXPORT",
        export_animations=True,
        export_nla_strips=True,
    )
    print(f"[HollowCity] Exported GLB -> {output_path}")


if __name__ == "__main__":
    if "--" in sys.argv:
        args = sys.argv[sys.argv.index("--") + 1 :]
        if args:
            normalize_and_export_glb(args[0])
