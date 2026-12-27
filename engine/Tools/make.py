"""Makes everything in Content from its sources: the materials, the models of assets/solid and the sounds. Run by build.sh in the editor without a window.
Content is never edited by hand: change the shader or the sound file and run this again."""
import glob, os, unreal

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
mel, tools, lib = unreal.MaterialEditingLibrary, unreal.AssetToolsHelpers.get_asset_tools(), unreal.EditorAssetLibrary
Out = unreal.CustomMaterialOutputType


Pass = unreal.MaterialTranslucencyPass
def node(m, code, pins, kind=Out.CMOT_FLOAT3):
    """A few lines of Solid.ush with everything that goes into them: a node, or a node and its output."""
    c = mel.create_material_expression(m, unreal.MaterialExpressionCustom, -400, 0)
    inputs = [unreal.CustomInput() for _ in pins]
    for i, n in zip(inputs, pins): i.set_editor_property("input_name", n)
    for k, v in dict(inputs=inputs, output_type=kind, include_file_paths=["/Nights/Figure.ush", "/Nights/Solid.ush"], code=code).items(): c.set_editor_property(k, v)
    for n, e in pins.items():
        e, pin = e if isinstance(e, tuple) else (e, "")
        assert mel.connect_material_expressions(e, pin, c, n), n
    return c


def material(name, blend, code, coat=(), sheet=("Sheet",), where="", go=Pass.MTP_BEFORE_DOF):
    """where: Over lies over a scene and is as sharp as the window, Far hangs in it and is hidden by what stands before it."""
    if not where and blend != unreal.BlendMode.BLEND_MODULATE:
        material(name, blend, code, coat, sheet, "Over", Pass.MTP_AFTER_MOTION_BLUR)
        material(name, blend, code, coat, sheet, "Far", Pass.MTP_AFTER_DOF)
    elif not where:
        for w in ("Over", "Far"): material(name, blend, code, coat, sheet, w)
    name += where
    path = f"/Game/Paint/{name}"
    m = unreal.load_asset(path) if lib.does_asset_exist(path) else tools.create_asset(name, "/Game/Paint", unreal.Material, unreal.MaterialFactoryNew())
    mel.delete_all_material_expressions(m)
    for k, v in dict(blend_mode=blend, shading_model=unreal.MaterialShadingModel.MSM_UNLIT, two_sided=True, disable_depth_test=True, use_translucency_vertex_fog=False,
                     translucency_pass=go).items():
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
    c.set_editor_property("include_file_paths", ["/Nights/Figure.ush", "/Nights/Solid.ush"])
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
    if where == "Far":
        # Lines on the ground hug its stones, and bodies cover them.
        near = node(m, "return NightsNear(Scene, Own, 9) * A;", dict(Scene=add(unreal.MaterialExpressionSceneDepth, 900), Own=add(unreal.MaterialExpressionPixelDepth, 1000), A=alpha), Out.CMOT_FLOAT1)
        alpha = near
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
material("Cast", soft, "return NightsCast(Sheet, SheetSampler, Uv, Tint, Flash, Warp);", ("Flash", "Warp"))

# ---- the scene: its paintings, its materials, then every model
# A model is <name>.fbx with <name>_d, _m and _n.png beside it. What has not changed since it was read stays.
MODELS = os.environ.get("NIGHTS_MODELS", os.path.expanduser("~/ucboyut/oyun"))
def fresh(f, asset): return not lib.does_asset_exist(asset) or lib.get_metadata_tag(unreal.load_asset(asset), "Nights") != str(int(os.path.getmtime(f)))
def bring(f, options=None):
    t = unreal.AssetImportTask()
    for k, v in dict(filename=f, destination_path="/Game/Solid", automated=True, replace_existing=True, save=True, options=options).items():
        if v is not None: t.set_editor_property(k, v)
    tools.import_asset_tasks([t])
def stamp(f, asset):
    a = unreal.load_asset(asset); assert a, asset; lib.set_metadata_tag(a, "Nights", str(int(os.path.getmtime(f)))); lib.save_asset(asset); return a
new = 0
for f in sorted(glob.glob(f"{MODELS}/*_[dmn].png")):
    n = os.path.basename(f)[:-4]; asset = f"/Game/Solid/{n}"
    if not fresh(f, asset): continue
    bring(f); t = unreal.load_asset(asset); own = "slab" in n or "soil" in n
    t.set_editor_property("srgb", n.endswith("_d")); t.set_editor_property("compression_settings", unreal.TextureCompressionSettings.TC_NORMALMAP if n.endswith("_n") else unreal.TextureCompressionSettings.TC_DEFAULT)
    t.set_editor_property("flip_green_channel", n.endswith("_n") and not own); stamp(f, asset); new += 1

Prop, Sampler = unreal.MaterialProperty, unreal.MaterialSamplerType
def solid(name, build, **how):
    path = f"/Game/Solid/{name}"
    m = unreal.load_asset(path) if lib.does_asset_exist(path) else tools.create_asset(name, "/Game/Solid", unreal.Material, unreal.MaterialFactoryNew())
    mel.delete_all_material_expressions(m)
    for k, v in how.items(): m.set_editor_property(k, v)
    def add(cls, **has):
        e = mel.create_material_expression(m, getattr(unreal, "MaterialExpression" + cls), -900, 0)
        for k, v in has.items(): e.set_editor_property(k, v)
        return e
    for prop, e in build(m, add).items():
        e, pin = e if isinstance(e, tuple) else (e, "")
        assert mel.connect_material_property(e, pin, getattr(Prop, "MP_" + prop)), prop
    mel.recompile_material(m)
    lib.save_asset(path)
    return m
def sheets(add, uv=None):
    out = []
    for n, kind, blank in (("D", Sampler.SAMPLERTYPE_COLOR, "WhiteSquareTexture"), ("M", Sampler.SAMPLERTYPE_LINEAR_COLOR, "slab_m"), ("N", Sampler.SAMPLERTYPE_NORMAL, "DefaultNormal")):
        t = add("TextureSampleParameter2D", parameter_name=n)
        t.set_editor_property("texture", unreal.load_asset({"slab_m": "/Game/Solid/", "DefaultNormal": "/Engine/EngineMaterials/"}.get(blank, "/Engine/EngineResources/") + blank))
        t.set_editor_property("sampler_type", kind)
        if uv: assert mel.connect_material_expressions(uv, "", t, "Coordinates") or mel.connect_material_expressions(uv, "", t, "UVs")
        out.append(t)
    return out
vec = lambda add, n, *v: add("VectorParameter", parameter_name=n, default_value=unreal.LinearColor(*v))
def body(thin):
    def build(m, add):
        d, o, n = sheets(add); tint, flash, glow = vec(add, "Tint", 1, 1, 1, 1), vec(add, "Flash", 0, 0, 0, 0), vec(add, "Glow", 0, 0, 0, 0); coat = (vec(add, "Coat", 0, 0, 0, 0), "RGBA")
        base = node(m, "const float3 C = NightsVivid(NightsMoss(NightsDress(D, Coat.a), Calm), 0.15 - 0.15 * Calm); return saturate(lerp(C, dot(C, float3(0.3, 0.59, 0.11)), Coat.r) * Tint.rgb);", dict(D=(d, "RGB"), Coat=coat, Tint=(tint, "RGBA"), Calm=add("ScalarParameter", parameter_name="Calm")))
        out = dict(BASE_COLOR=base, NORMAL=(n, "RGB"), ROUGHNESS=node(m, "return lerp(clamp(M.g, 0.32, 1), 0.2, Coat.b);", dict(M=(o, "RGB"), Coat=coat), Out.CMOT_FLOAT1), METALLIC=node(m, "return max(saturate(M.b) * 0.85, Coat.g);", dict(M=(o, "RGB"), Coat=coat), Out.CMOT_FLOAT1),
            AMBIENT_OCCLUSION=(o, "R"), EMISSIVE_COLOR=node(m, "return NightsEdge(N, Eye, Glow, Flash, Base) + Base * Hot * saturate((max(Base.r, max(Base.g, Base.b)) - min(Base.r, min(Base.g, Base.b))) * 2.2 - 0.6);", dict(Hot=add("ScalarParameter", parameter_name="Hot"),N=add("PixelNormalWS"), Eye=add("CameraVectorWS"), Glow=(glow, "RGBA"), Flash=(flash, "RGBA"), Base=base)))
        if thin: out["OPACITY_MASK"] = node(m, "return NightsThin(At.xy, Tint.a);", dict(At=add("PixelPosition") if hasattr(unreal, "MaterialExpressionPixelPosition") else add("ScreenPosition"), Tint=(tint, "RGBA")), Out.CMOT_FLOAT1)
        return out
    return build
used = dict(used_with_skeletal_mesh=True, two_sided=False)
Solid = solid("Solid", body(False), **used)
solid("SolidThin", body(True), blend_mode=unreal.BlendMode.BLEND_MASKED, opacity_mask_clip_value=0.0, **used)
def soil(slab):
    def build(m, add):
        at = add("WorldPosition"); cell = add("TextureCoordinate"); uv = node(m, f"return float2(P.y, -P.x) / 430 + {slab} * frac(NightsOwn(Cell) * float2(1, 7.3));", dict(P=at, Cell=cell), Out.CMOT_FLOAT2); d, o, n = sheets(add, uv)
        wide = add("TextureSample", texture=unreal.load_asset("/Game/Solid/cloud_m"), sampler_type=Sampler.SAMPLERTYPE_LINEAR_COLOR); assert mel.connect_material_expressions(node(m, "return P.xy / 1360;", dict(P=at), Out.CMOT_FLOAT2), "", wide, "Coordinates") or mel.connect_material_expressions(node(m, "return P.xy / 1360;", dict(P=at), Out.CMOT_FLOAT2), "", wide, "UVs")
        base = node(m, f"return {'NightsStone' if slab else 'NightsFloor'}(D, M, P, Cell, Wide, {'Low.rgb, High.rgb, Tone.rgb' if slab else 'Floor, Lift.rgb'});", dict(D=(d, "RGB"), M=(o, "RGB"), P=at, Cell=cell, Wide=(wide, "RGB"),
            **(dict(Low=(vec(add, "MossLow", .035, .03, .008, 1), "RGBA"), High=(vec(add, "MossHigh", .12, .1, .018, 1), "RGBA"), Tone=(vec(add, "Stone", 1, 1, 1, 1), "RGBA")) if slab else dict(Floor=(vec(add, "Floor", 1.1, .9, .55, .6), "RGBA"), Lift=(vec(add, "Lift", 1, 0, 0, 0), "RGBA")))), Out.CMOT_FLOAT4); rgb = add("ComponentMask", r=True, g=True, b=True, a=False); assert mel.connect_material_expressions(base, "", rgb, "")
        out = dict(BASE_COLOR=rgb, ROUGHNESS=(o, "G"), AMBIENT_OCCLUSION=(o, "R"), NORMAL=node(m, f"return NightsBump(V, N, {0.5 if slab else 1.1});", dict(V=add("VertexNormalWS"), N=(n, "RGB"))))
        if slab: out["WORLD_POSITION_OFFSET"] = node(m, "return float3(0, 0, -95 * NightsHole(Cell, Holes));", dict(Cell=cell, Holes=(vec(add, "Holes", 0, 0, 0, 0), "RGBA")))
        return out
    return build
Board, Land = solid("BoardSkin", soil(1), tangent_space_normal=False), solid("LandSkin", soil(0), tangent_space_normal=False)
def pool(wet):
    def build(m, add):
        at, cell = add("WorldPosition"), add("TextureCoordinate"); n = node(m, f"return NightsWaves(P.xy, View.GameTime * {wet});", dict(P=at))
        d = sheets(add, node(m, f"return 0.5 + (Cell - 0.5) * 0.9 + N.xy * {0.05 if wet else 0};", dict(Cell=cell, N=n), Out.CMOT_FLOAT2))[0]; c = node(m, "return D * Tint * NightsBank(Cell);", dict(D=(d, "RGB"), Cell=cell, Tint=vec(add, "Tint", *((.42, .34, .46) if wet else (.55, .55, .55)), 1)))
        return dict(BASE_COLOR=c, ROUGHNESS=add("Constant", r=0.9), NORMAL=n if wet else node(m, "return float3(0, 0, 1);", {}), SPECULAR=add("Constant", r=0.0), EMISSIVE_COLOR=node(m, f"return C * {0.3 if wet else 0.15} + NightsGlint(N, Eye) * {wet};", dict(C=c, N=n, Eye=add("CameraVectorWS"))))
    return build
Own = dict(water=solid("WaterSkin", pool(1), tangent_space_normal=False), ice=solid("IceSkin", pool(0), tangent_space_normal=False),
    pit=solid("PitSkin", lambda m, add: dict(EMISSIVE_COLOR=node(m, "return NightsPit(Cell, P.xy);", dict(Cell=add("TextureCoordinate"), P=add("WorldPosition")))), shading_model=unreal.MaterialShadingModel.MSM_UNLIT), board=Board, yard=Board, land=Land,
    shaft=solid("ShaftSkin", lambda m, add: dict(EMISSIVE_COLOR=node(m, "return NightsShaft(Uv, P, View.GameTime, Beam.rgb) * NightsNear(Scene, Own, 60);", dict(Beam=(vec(add, "Beam", 1, .7, .36, 1), "RGBA"), Uv=add("TextureCoordinate"), P=add("WorldPosition"), Scene=add("SceneDepth"), Own=add("PixelDepth")))),
        shading_model=unreal.MaterialShadingModel.MSM_UNLIT, blend_mode=unreal.BlendMode.BLEND_ADDITIVE, two_sided=True))
Far = solid("FarSkin", lambda m, add: dict(EMISSIVE_COLOR=node(m, "return D * 1.1;", dict(D=(sheets(add)[0], "RGB")))), shading_model=unreal.MaterialShadingModel.MSM_UNLIT)
def grade(m, add):
    return dict(EMISSIVE_COLOR=node(m, "return NightsGrade(C.rgb, At, 0.0);", dict(C=add("SceneTexture", scene_texture_id=unreal.SceneTextureId.PPI_POST_PROCESS_INPUT0), At=add("ScreenPosition"))))
solid("Grade", grade, material_domain=unreal.MaterialDomain.MD_POST_PROCESS, blendable_location=unreal.BlendableLocation.BL_SCENE_COLOR_BEFORE_DOF)

HOT = {**{f"newt-{p}": 1.2 for p in ("head", "eyes", "back", "arm", "leg", "tail")}, "newt": 0.7, "newt-two": 0.7, "toad-back": 0.6, "wild-hearts": 0.25, "moth-eyes": 0.8, "g-shroom": 1.6, "g-crystal": 1.6, "f-ice": 0.5, "b-stone": 1.6}
def paint(n):
    """The instance of a material that shows the paintings of a model."""
    path = f"/Game/Solid/{n}_paint"; i = unreal.load_asset(path) if lib.does_asset_exist(path) else tools.create_asset(f"{n}_paint", "/Game/Solid", unreal.MaterialInstanceConstant, unreal.MaterialInstanceConstantFactoryNew())
    first = dict(board="slab", yard="slab", land="soil").get(n, n.removesuffix("-two")); mel.set_material_instance_parent(i, Own.get(n) or (Far if n == "far" else Solid))
    for k in "dmn":
        if lib.does_asset_exist(f"/Game/Solid/{first}_{k}"): mel.set_material_instance_texture_parameter_value(i, k.upper(), unreal.load_asset(f"/Game/Solid/{first}_{k}"))
    # Moss as bright as the models have it shouts louder than whoever fights in front of it.
    if n.startswith("p-"): mel.set_material_instance_scalar_parameter_value(i, "Calm", 1)
    # What burns or shines in the picture shines by itself.
    if n in HOT: mel.set_material_instance_scalar_parameter_value(i, "Hot", HOT[n])
    lib.save_asset(path); return i
for f in sorted(glob.glob(f"{MODELS}/*.fbx")):
    n = os.path.basename(f)[:-4]; asset = f"/Game/Solid/{n}"
    if not fresh(f, asset): continue
    o = unreal.FbxImportUI(); bones = os.path.exists(f"{ROOT}/assets/solid/{n}.moves")
    for k, v in dict(automated_import_should_detect_type=False, import_as_skeletal=bones, import_mesh=True, import_materials=False, import_textures=False, import_animations=False, create_physics_asset=False,
                     mesh_type_to_import=unreal.FBXImportType.FBXIT_SKELETAL_MESH if bones else unreal.FBXImportType.FBXIT_STATIC_MESH).items(): o.set_editor_property(k, v)
    data = o.skeletal_mesh_import_data if bones else o.static_mesh_import_data
    data.set_editor_property("normal_import_method", unreal.FBXNormalImportMethod.FBXNIM_IMPORT_NORMALS)
    if not bones:
        data.set_editor_property("combine_meshes", True); data.set_editor_property("auto_generate_collision", False); data.set_editor_property("generate_lightmap_u_vs", False)
    bring(f, o); a = unreal.load_asset(asset); assert a, f"{n} was not read"
    if bones:
        slots = a.get_editor_property("materials"); names = [str(s.get_editor_property("material_slot_name")) for s in slots]
        for i, k in enumerate(names):
            s = slots[i]; s.set_editor_property("material_interface", paint(k)); slots[i] = s  # what a list gives here is a copy
        a.set_editor_property("materials", slots)
    else:
        for i in range(len(a.get_editor_property("static_materials"))): a.set_material(i, paint(n))
    stamp(f, asset); new += 1
    b = a.get_bounds(); unreal.log(f"Nights: {n} {b.box_extent.x * 2:.0f} x {b.box_extent.y * 2:.0f} x {b.box_extent.z * 2:.0f}, {names if bones else ''}")
unreal.log(f"Nights: {new} models and paintings are new")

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
