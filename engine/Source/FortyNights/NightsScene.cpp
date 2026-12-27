#include "NightsScene.h"
#include "Camera/CameraTypes.h"
#include "Components/DirectionalLightComponent.h"
#include "Components/ExponentialHeightFogComponent.h"
#include "Components/SceneCaptureComponent2D.h"
#include "Components/SkyLightComponent.h"
#include "Components/StaticMeshComponent.h"
#include "DynamicRHI.h"
#include "Engine/ObjectLibrary.h"
#include "HAL/IConsoleManager.h"
#include "Engine/SkeletalMesh.h"
#include "Engine/StaticMesh.h"
#include "Engine/TextureCube.h"
#include "Engine/TextureRenderTarget2D.h"
#include "Materials/MaterialInstanceDynamic.h"
#include "Misc/FileHelper.h"
#include "NightsStage.h"

const FTransform UNightsEye::Place(FRotator(-40.362, 0, 0), FVector(-1641.95, 0, 1225.5));
const FVector ANightsScene::Studio(0, 0, -60000);
void UNightsEye::GetCameraView(float Dt, FMinimalViewInfo& View)
{
	Super::GetCameraView(Dt, View);
	View.OffCenterProjectionOffset = -Shift;
}

void UNightsBody::Wear(USkeletalMesh* Mesh, const char* Names)
{
	SetSkinnedAssetAndUpdate(Mesh);
	TArray<FString> Known;
	FString(UTF8_TO_TCHAR(Names)).ParseIntoArray(Known, TEXT(" "));
	const FReferenceSkeleton& Bones = Mesh->GetRefSkeleton();
	const int32 N = Bones.GetNum();
	Which.SetNum(N);
	Rest.SetNum(N);
	Own.SetNum(N);
	int32 Found = 0;
	for (int32 I = 0; I < N; I++)
	{
		const int32 Up = Bones.GetParentIndex(I);
		Rest[I] = Up < 0 ? Bones.GetRefBonePose()[I] : Bones.GetRefBonePose()[I] * Rest[Up];
		Which[I] = Known.IndexOfByKey(Bones.GetBoneName(I).ToString());
		Found += Which[I] >= 0;
	}
	if (Found != Known.Num()) UE_LOG(LogTemp, Error, TEXT("Nights: %s has %d of %d bones"), *Mesh->GetName(), Found, Known.Num());
}
void UNightsBody::Lie(const NightsBone* Bones)
{
	const FReferenceSkeleton& Known = GetSkinnedAsset()->GetRefSkeleton();
	if (BoneSpaceTransforms.Num() != Which.Num()) return;
	for (int32 I = 0; I < Which.Num(); I++)
	{
		const int32 Up = Known.GetParentIndex(I);
		if (Which[I] < 0) Own[I] = Up < 0 ? Rest[I] : Known.GetRefBonePose()[I] * Own[Up];
		else
		{
			const NightsBone& B = Bones[Which[I]];
			Own[I] = FTransform(FQuat(B.Turn[0], B.Turn[1], B.Turn[2], B.Turn[3]) * Rest[I].GetRotation(), FVector(B.At[0], B.At[1], B.At[2]), Rest[I].GetScale3D() * B.Size);
		}
		BoneSpaceTransforms[I] = Up < 0 ? Own[I] : Own[I].GetRelativeTransform(Own[Up]);
	}
	MarkRefreshTransformDirty();
}

ANightsScene::ANightsScene()
{
	RootComponent = CreateDefaultSubobject<USceneComponent>("Root");
	// The sun stands low on the left behind the board, so that everybody has a bright edge and a long shadow towards the eye.
	Sun = CreateDefaultSubobject<UDirectionalLightComponent>("Sun");
	Sun->SetupAttachment(RootComponent);
	Sun->SetMobility(EComponentMobility::Movable);
	Sun->DynamicShadowDistanceMovableLight = 3400;
	Sun->DynamicShadowCascades = 1;
	Sun->CascadeDistributionExponent = 1;
	Sun->ShadowBias = 0.4f;
	Sun->ShadowSlopeBias = 0.4f;
	Sky = CreateDefaultSubobject<USkyLightComponent>("Sky");
	Sky->SetupAttachment(RootComponent);
	Sky->SetMobility(EComponentMobility::Movable);
	Sky->SourceType = SLS_SpecifiedCubemap;
	Air = CreateDefaultSubobject<UExponentialHeightFogComponent>("Air");
	Air->SetupAttachment(RootComponent);
	Air->SetRelativeLocation(FVector(0, 0, 60));
	// It looks down as TILT in src/solid.rs says.
	const FRotator Down(FMath::RadiansToDegrees(-0.2), 0, 0);
	Lens = CreateDefaultSubobject<USceneCaptureComponent2D>("Lens");
	Lens->SetupAttachment(RootComponent);
	Lens->SetRelativeLocationAndRotation(Studio - Down.Vector() * 3000, Down);
	Lens->ProjectionType = ECameraProjectionMode::Orthographic;
	Lens->OrthoWidth = FilmSize;
	Lens->CaptureSource = SCS_SceneColorHDR;
	Lens->bCaptureEveryFrame = Lens->bCaptureOnMovement = false;
	Lens->ShowFlags.SetFog(false);
	Lens->ShowFlags.SetDynamicShadows(false);
	Lens->ShowFlags.SetAmbientOcclusion(false);
	Lens->ShowFlags.SetAntiAliasing(false);
}
void ANightsScene::BeginPlay()
{
	Super::BeginPlay();
	UObjectLibrary* Library = UObjectLibrary::CreateLibrary(UObject::StaticClass(), false, false);
	Library->LoadAssetsFromPath(TEXT("/Game/Solid"));
	TArray<UObject*> All;
	Library->GetObjects(All);
	for (UObject* O : All)
		if (O->IsA<USkeletalMesh>() || O->IsA<UStaticMesh>()) Models.Add(O->GetFName(), O);
	Sky->SetCubemap(LoadObject<UTextureCube>(nullptr, TEXT("/Engine/MapTemplates/Sky/DaylightAmbientCubemap")));
	for (const TCHAR* Name : { TEXT("board"), TEXT("land"), TEXT("yard"), TEXT("far"), TEXT("shaft") })
	{
		UStaticMesh* Mesh = Cast<UStaticMesh>(Models.FindRef(Name));
		if (!Mesh) continue;
		UStaticMeshComponent* C = NewObject<UStaticMeshComponent>(this);
		C->SetStaticMesh(Mesh);
		C->SetCollisionEnabled(ECollisionEnabled::NoCollision);
		C->SetupAttachment(RootComponent);
		C->RegisterComponent();
		Ground.Add(Name, C);
		Soil.Add(Name, C->CreateDynamicMaterialInstance(0));
	}
	// Water and ice lie on many hexes and share one paint, so that a place can colour them.
	for (const TCHAR* Name : { TEXT("water"), TEXT("ice") })
		if (UStaticMesh* Mesh = Cast<UStaticMesh>(Models.FindRef(Name))) Soil.Add(Name, UMaterialInstanceDynamic::Create(Mesh->GetMaterial(0), this));
	Film = NewObject<UTextureRenderTarget2D>(this);
	Film->ClearColor = FLinearColor(0, 0, 0, 1);
	Film->InitCustomFormat(FilmSize, FilmSize, PF_FloatRGBA, true);
	Lens->TextureTarget = Film;
}

// A place has a file of its own, assets/stage/<place>.txt: its hour, the skins of its ground, and what stands there (that is for the game).
void ANightsScene::Settle(const FString& Place)
{
	Here = Place;
	TArray<FString> Lines;
	FFileHelper::LoadFileToStringArray(Lines, *(NightsAssets() / TEXT("stage") / Place + TEXT(".txt")));
	for (auto& G : Ground) G.Value->SetVisibility(Lit && (G.Key == TEXT("board") || G.Key == TEXT("land")));
	for (const FString& Line : Lines)
	{
		TArray<FString> W;
		Line.ParseIntoArrayWS(W);
		auto N = [&W](int32 I) { return FCString::Atof(*W[I]); };
		if (W.Num() == 3 && W[0] == TEXT("skin"))
		{
			// skin <what> <paintings>
			for (const TCHAR* Kind : { TEXT("D"), TEXT("M"), TEXT("N") })
				if (UTexture* T = LoadObject<UTexture>(nullptr, *FString::Printf(TEXT("/Game/Solid/%s_%s"), *W[2], *FString(Kind).ToLower()), nullptr, LOAD_NoWarn | LOAD_Quiet))
					if (auto* M = Soil.Find(*W[1])) (*M)->SetTextureParameterValue(Kind, T);
		}
		else if (W.Num() == 7 && W[0] == TEXT("tone"))
		{
			// tone <what> <parameter> <red> <green> <blue> <one more>
			if (auto* M = Soil.Find(*W[1])) (*M)->SetVectorParameterValue(*W[2], FLinearColor(N(3), N(4), N(5), N(6)));
		}
		else if (W.Num() == 8 && W[0] == TEXT("light"))
		{
			// light <which> <red> <green> <blue> <how strong> <two more numbers>
			const FLinearColor Colour(N(2), N(3), N(4));
			if (W[1] == TEXT("sun")) Sun->SetLightColor(Colour), Sun->SetIntensity(N(5)), Sun->SetRelativeRotation(FRotator(N(6), N(7), 0));
			if (W[1] == TEXT("sky")) Sky->SetLightColor(Colour), Sky->SetIntensity(N(5));
			if (W[1] == TEXT("haze")) Air->SetFogInscatteringColor(Colour), Air->SetFogDensity(N(5)), Air->SetFogHeightFalloff(N(6)), Air->SetStartDistance(N(7));
			if (W[1] == TEXT("glow")) Air->SetDirectionalInscatteringColor(Colour * N(5)), Air->SetDirectionalInscatteringExponent(N(6)), Air->SetDirectionalInscatteringStartDistance(N(7));
		}
		else if (W.Num() == 6)
			if (auto* C = Ground.Find(*W[0]))
			{
				(*C)->SetRelativeTransform(FTransform(FRotator(0, N(4), 0), FVector(N(1), N(2), N(3)), FVector(N(5))));
				(*C)->SetVisibility(true);
			}
	}
}

void ANightsScene::Dress(FNightsSolid& Who, bool Clear)
{
	Who.Clear = Clear;
	Who.Coats.Reset();
	UMaterialInterface* Thin = Clear ? LoadObject<UMaterialInterface>(nullptr, TEXT("/Game/Solid/SolidThin")) : nullptr;
	for (int32 I = 0; I < Who.Mesh->GetNumMaterials(); I++)
	{
		// The model's own paint, or the same one with holes in it for whoever is just going.
		UMaterialInterface* Own = nullptr;
		if (const UStaticMeshComponent* S = Cast<UStaticMeshComponent>(Who.Mesh)) Own = S->GetStaticMesh()->GetMaterial(I);
		else Own = Cast<UPoseableMeshComponent>(Who.Mesh)->GetSkinnedAsset()->GetMaterials()[I].MaterialInterface;
		UMaterialInstanceDynamic* M = UMaterialInstanceDynamic::Create(Thin ? Thin : Own, this);
		if (Thin) M->K2_CopyMaterialInstanceParameters(Own, true);
		Who.Mesh->SetMaterial(I, M);
		Who.Coats.Add(M);
	}
}

// Sixty pictures a second on whatever computer this is: the scene gives up size when the graphics card is late, and takes it back when there is time.
void ANightsScene::Pace()
{
	Cost = FMath::Lerp(Cost, float(FPlatformTime::ToMilliseconds(RHIGetGPUFrameCycles())), 0.06f);
	if (!Lit || ++Calm < 45) return;
	const int32 Was = Share;
	if (Cost > 14.6f && Share > 0) Most = --Share;
	else if (Share < Most && Cost * FMath::Square(Shares[Share + 1] / Shares[Share]) < 13) Share++;
	if (Share == Was) return;
	Calm = 0;
	IConsoleManager::Get().FindConsoleVariable(TEXT("r.ScreenPercentage"))->Set(Shares[Share], ECVF_SetByCode);
}

// Somebody or something: the game says where, in which pose and in which light, and what it hangs on is only there while it is told of.
void ANightsScene::Stand(const NightsSolid& B, const NightsBone* Bones, const FVector& From)
{
	const FName Model(UTF8_TO_TCHAR(B.Model));
	FNightsSolid& Who = Solids.FindOrAdd(B.Id);
	Who.Seen = true;
	FTransform Where(FRotator(0, B.Yaw, 0), From + FVector(B.At[0], B.At[1], B.At[2]), FVector(B.Size));
	// A single bone is where something hangs on a body. A size below nothing mirrors it.
	if (B.Count == 1)
	{
		const NightsBone& H = Bones[B.First];
		Where = FTransform(FQuat(H.Turn[0], H.Turn[1], H.Turn[2], H.Turn[3]), FVector(H.At[0], H.At[1], H.At[2]), FVector(H.Size)) * Where;
	}
	if (Who.Model != Model)
	{
		if (Who.Mesh) Who.Mesh->DestroyComponent();
		Who = FNightsSolid();
		Who.Seen = true;
		Who.Model = Model;
		UObject* Mesh = Models.FindRef(Model);
		if (USkeletalMesh* Skin = Cast<USkeletalMesh>(Mesh))
		{
			UNightsBody* Body = NewObject<UNightsBody>(this);
			Body->Wear(Skin, B.Names);
			Who.Mesh = Body;
		}
		else if (UStaticMesh* Stone = Cast<UStaticMesh>(Mesh))
		{
			UStaticMeshComponent* C = NewObject<UStaticMeshComponent>(this);
			C->SetStaticMesh(Stone);
			if (auto* Shared = Soil.Find(Model)) C->SetMaterial(0, *Shared);
			Who.Mesh = C;
		}
		else
		{
			UE_LOG(LogTemp, Error, TEXT("Nights: no model %s"), *Model.ToString());
			return;
		}
		Who.Mesh->SetCollisionEnabled(ECollisionEnabled::NoCollision);
		Who.Mesh->SetupAttachment(RootComponent);
		Who.Mesh->SetRelativeTransform(Where);
		// The engine measures how much of a painting it needs from the eye over the board, which is far from the studio.
		Who.Mesh->bForceMipStreaming = !From.IsZero();
		Who.Mesh->RegisterComponent();
		// What never moves keeps the paint of its model, so that the renderer can draw many of them at once.
		if (B.Count) Dress(Who, false);
	}
	if (!Who.Mesh || !B.Count) return;
	Who.Mesh->SetRelativeTransform(Where);
	if (const bool Clear = B.Tint[3] < 0.99f; Clear != Who.Clear) Dress(Who, Clear);
	for (UMaterialInstanceDynamic* M : Who.Coats)
	{
		M->SetVectorParameterValue("Tint", FLinearColor(B.Tint[0], B.Tint[1], B.Tint[2], B.Tint[3]));
		M->SetVectorParameterValue("Flash", FLinearColor(B.Flash[0], B.Flash[1], B.Flash[2], B.Flash[3]));
		M->SetVectorParameterValue("Glow", FLinearColor(B.Glow[0], B.Glow[1], B.Glow[2], B.Glow[3]));
		M->SetVectorParameterValue("Coat", FLinearColor(B.Coat[0], B.Coat[1], B.Coat[2], B.Coat[3]));
	}
	if (UNightsBody* Body = Cast<UNightsBody>(Who.Mesh)) Body->Lie(Bones + B.First);
}

void ANightsScene::Show(const NightsPage& Page)
{
	if (Lit != Page.Scene)
	{
		Lit = Page.Scene;
		Air->SetVisibility(Lit);
		Sun->SetCastShadows(Lit);
		// The scene is drawn at a part of the size and put together over several frames; what is written over it comes later, at full size.
		// A page of paintings alone has no edges to smooth.
		IConsoleManager& Console = IConsoleManager::Get();
		Console.FindConsoleVariable(TEXT("r.AntiAliasingMethod"))->Set(Lit ? AAM_TemporalAA : AAM_None, ECVF_SetByCode);
		Console.FindConsoleVariable(TEXT("r.ScreenPercentage"))->Set(Lit ? Shares[Share] : 100.f, ECVF_SetByCode);
		Most = UE_ARRAY_COUNT(Shares) - 1;
		Calm = -60;
		Cost = 12;
	}
	Pace();
	// On a page alone the light is that of the studio.
	const FString Place = Lit ? FString(UTF8_TO_TCHAR(Page.Land)) : FString(TEXT("studio"));
	if (Here != Place) Settle(Place);
	for (auto& S : Solids) S.Value.Seen = false;
	for (uint32 N = 0; N < Page.SolidCount; N++) Stand(Page.Solids[N], Page.Bones, FVector::ZeroVector);
	for (uint32 N = 0; N < Page.CastCount; N++) Stand(Page.Casts[N], Page.Bones, Studio);
	for (auto It = Solids.CreateIterator(); It; ++It)
	{
		if (It.Value().Seen) continue;
		if (It.Value().Mesh) It.Value().Mesh->DestroyComponent();
		It.RemoveCurrent();
	}
	const double Now = FPlatformTime::Seconds();
	if (Page.Expose) Fresh = Now + 3;
	if (Page.Expose || (Now > Again && Now < Fresh)) Again = Now + 0.5, Lens->CaptureSceneDeferred();
	for (auto& M : Soil) M.Value->SetVectorParameterValue("Holes", FLinearColor(Page.Holes[0], Page.Holes[1], Page.Holes[2], Page.Holes[3]));
}
