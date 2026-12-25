"""Makes everything in Content from its sources: the seven materials and the sounds. Run by build.sh in the editor without a window.
Content is never edited by hand: change the shader or the sound file and run this again."""
import glob, os, unreal

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
mel, tools, lib = unreal.MaterialEditingLibrary, unreal.AssetToolsHelpers.get_asset_tools(), unreal.EditorAssetLibrary
Out = unreal.CustomMaterialOutputType


def material(name, blend, code, coat=(), sheet=("Sheet",)):
    path = f"/Game/Paint/{name}"
    m = unreal.load_asset(path) if lib.does_asset_exist(path) else tools.create_asset(name, "/Game/Paint", unreal.Material, unreal.MaterialFactoryNew())
    mel.delete_all_material_expressions(m)
    for k, v in dict(blend_mode=blend, shading_model=unreal.MaterialShadingModel.MSM_UNLIT, two_sided=True, disable_depth_test=True, use_translucency_vertex_fog=False,
                     translucency_pass=unreal.MaterialTranslucencyPass.MTP_BEFORE_DOF).items():
        m.set_editor_property(k, v)
    add = lambda cls, y: mel.create_material_expression(m, cls, -900, y)
    c = mel.create_material_expression(m, unreal.MaterialExpressionCustom, -400, 0)
    pins = [("Uv", 0), ("ColA", 1), ("ColB", 2), ("At", 3)]
    names = [p[0] for p in pins] + list(sheet) + list(coat)
    inputs = [unreal.CustomInput() for _ in names]
    for i, n in zip(inputs, names):
        i.set_editor_property("input_name", n)
    c.set_editor_property("inputs", inputs)
    c.set_editor_property("output_type", Out.CMOT_FLOAT4)
    c.set_editor_property("include_file_paths", ["/Nights/Figure.ush"])
    c.set_editor_property("code", "const float4 Tint = float4(ColA, ColB);\n" + code)
    for i, (n, at) in enumerate(pins):
        t = add(unreal.MaterialExpressionTextureCoordinate, i * 100)
        t.set_editor_property("coordinate_index", at)
        assert mel.connect_material_expressions(t, "", c, n), n
    for i, n in enumerate(sheet):
        t = add(unreal.MaterialExpressionTextureObjectParameter, 300 + i * 50)
        t.set_editor_property("parameter_name", n)
        t.set_editor_property("texture", unreal.load_asset("/Engine/EngineResources/WhiteSquareTexture" if n == "Sheet" else "/Engine/EngineMaterials/WeightMapPlaceholderTexture"))
        if n == "Relief":
            t.set_editor_property("sampler_type", unreal.MaterialSamplerType.SAMPLERTYPE_LINEAR_COLOR)
        assert mel.connect_material_expressions(t, "", c, n), n
    for i, n in enumerate(coat):
        t = add(unreal.MaterialExpressionVectorParameter, 400 + i * 100)
        t.set_editor_property("parameter_name", n)
        assert mel.connect_material_expressions(t, "RGBA", c, n), n
    alpha = mel.create_material_expression(m, unreal.MaterialExpressionComponentMask, -150, 150)
    for k in "rgba":
        alpha.set_editor_property(k, k == "a")
    rgb = mel.create_material_expression(m, unreal.MaterialExpressionComponentMask, -150, 0)
    for k in "rgba":
        rgb.set_editor_property(k, k != "a")
    assert mel.connect_material_expressions(c, "", alpha, "") and mel.connect_material_expressions(c, "", rgb, "")
    assert mel.connect_material_property(rgb, "", unreal.MaterialProperty.MP_EMISSIVE_COLOR)
    assert mel.connect_material_property(alpha, "", unreal.MaterialProperty.MP_OPACITY)
    mel.recompile_material(m)
    lib.save_asset(path)


soft, both, coat = unreal.BlendMode.BLEND_TRANSLUCENT, ("Sheet", "Relief"), ("Frame", "Flash", "Glow", "Warp", "Lamp", "Hue")
material("Picture", soft, "return Sheet.Sample(SheetSampler, Uv) * Tint;")
material("Figure", soft, "return NightsFigure(Sheet, SheetSampler, Uv, Tint, Frame, Flash, Glow, Warp, Lamp, Hue, Relief, At, View.GameTime);", coat, both)
material("Shadow", soft, "return NightsShadow(Sheet, SheetSampler, Uv, Tint, Frame, Warp);", ("Frame", "Warp"))
material("Light", unreal.BlendMode.BLEND_MODULATE, "return NightsLamps(Sheet, Relief, SheetSampler, Uv, Tint.rgb, Frame, Lamp, At, View.GameTime);", ("Frame", "Lamp"), both)

material("Water", soft, "return NightsWater(Sheet, SheetSampler, Uv, Tint, At, View.GameTime);")
material("Air", soft, "return NightsAir(Tint, At, View.GameTime, Lamp.z, Hue.rgb);", ("Lamp", "Hue"), ())
material("Deep", soft, "return NightsDeep(Sheet, Relief, SheetSampler, Uv, Tint, Lamp, Warp.xy, At, View.GameTime);", ("Lamp", "Warp"), both)

files = [f for f in sorted(glob.glob(f"{ROOT}/assets/audio/*")) if f.endswith((".ogg", ".wav"))]
old = [f for f in files if not lib.does_asset_exist(f"/Game/Audio/{os.path.basename(f).rsplit('.', 1)[0]}")]
jobs = []
for f in old:
    t = unreal.AssetImportTask()
    for k, v in dict(filename=f, destination_path="/Game/Audio", automated=True, replace_existing=True, save=True).items():
        t.set_editor_property(k, v)
    jobs.append(t)
tools.import_asset_tasks(jobs)
missing = [f for f in files if not lib.does_asset_exist(f"/Game/Audio/{os.path.basename(f).rsplit('.', 1)[0]}")]
assert not missing, missing
unreal.log(f"Nights: 7 materials, {len(old)} of {len(files)} sounds are new")
