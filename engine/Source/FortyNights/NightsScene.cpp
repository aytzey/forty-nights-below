#include "NightsScene.h"
#include "Camera/CameraTypes.h"
#include "Components/DirectionalLightComponent.h"
#include "Components/ExponentialHeightFogComponent.h"
#include "Components/SkyLightComponent.h"
#include "Components/StaticMeshComponent.h"
#include "DynamicRHI.h"
#include "Engine/ObjectLibrary.h"
#include "HAL/IConsoleManager.h"
#include "Engine/SkeletalMesh.h"
#include "Engine/StaticMesh.h"
#include "Engine/TextureCube.h"
#include "Materials/MaterialInstanceDynamic.h"
#include "Misc/FileHelper.h"
#include "NightsStage.h"

const FTransform UNightsEye::Place(FRotator(-40.362, 0, 0), FVector(-1641.95, 0, 1225.5));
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
	// The hour of a land stands in the same file as its trees: "light <which> <red> <green> <blue> <how strong> <two more numbers>".
	TArray<FString> Lines;
	FFileHelper::LoadFileToStringArray(Lines, *(NightsAssets() / TEXT("stage/hollow.txt")));
	for (const FString& Line : Lines)
	{
		TArray<FString> W;
		if (Line.ParseIntoArrayWS(W) != 8 || W[0] != TEXT("light")) continue;
		float N[6];
		for (int32 I = 0; I < 6; I++) N[I] = FCString::Atof(*W[I + 2]);
		const FLinearColor Colour(N[0], N[1], N[2]);
		if (W[1] == TEXT("sun")) Sun->SetLightColor(Colour), Sun->SetIntensity(N[3]), Sun->SetRelativeRotation(FRotator(N[4], N[5], 0));
		if (W[1] == TEXT("sky")) Sky->SetLightColor(Colour), Sky->SetIntensity(N[3]);
		if (W[1] == TEXT("haze")) Air->SetFogInscatteringColor(Colour), Air->SetFogDensity(N[3]), Air->SetFogHeightFalloff(N[4]), Air->SetStartDistance(N[5]);
		if (W[1] == TEXT("glow")) Air->SetDirectionalInscatteringColor(Colour * N[3]), Air->SetDirectionalInscatteringExponent(N[4]), Air->SetDirectionalInscatteringStartDistance(N[5]);
	}
	for (const TCHAR* Name : { TEXT("board"), TEXT("land") })
	{
		UStaticMesh* Mesh = Cast<UStaticMesh>(Models.FindRef(Name));
		if (!Mesh) continue;
		UStaticMeshComponent* C = NewObject<UStaticMeshComponent>(this);
		C->SetStaticMesh(Mesh);
		C->SetCollisionEnabled(ECollisionEnabled::NoCollision);
		C->SetupAttachment(RootComponent);
		C->RegisterComponent();
		Ground.Add(C);
		Soil.Add(C->CreateDynamicMaterialInstance(0));
	}
	SetActorHiddenInGame(true);
	Lit = false;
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

void ANightsScene::Show(const NightsPage& Page)
{
	if (Lit != Page.Scene)
	{
		Lit = Page.Scene;
		SetActorHiddenInGame(!Lit);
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
	for (auto& S : Solids) S.Value.Seen = false;
	for (uint32 N = 0; N < Page.SolidCount; N++)
	{
		const NightsSolid& B = Page.Solids[N];
		const FName Model(UTF8_TO_TCHAR(B.Model));
		FNightsSolid& Who = Solids.FindOrAdd(B.Id);
		Who.Seen = true;
		if (Who.Model != Model)
		{
			if (Who.Mesh) Who.Mesh->DestroyComponent();
			Who = FNightsSolid();
			Who.Seen = true;
			Who.Model = Model;
			UObject* Mesh = Models.FindRef(Model);
			if (USkeletalMesh* Bones = Cast<USkeletalMesh>(Mesh))
			{
				UNightsBody* Body = NewObject<UNightsBody>(this);
				Body->Wear(Bones, B.Names);
				Who.Mesh = Body;
			}
			else if (UStaticMesh* Stone = Cast<UStaticMesh>(Mesh))
			{
				UStaticMeshComponent* C = NewObject<UStaticMeshComponent>(this);
				C->SetStaticMesh(Stone);
				Who.Mesh = C;
			}
			else
			{
				UE_LOG(LogTemp, Error, TEXT("Nights: no model %s"), *Model.ToString());
				continue;
			}
			Who.Mesh->SetCollisionEnabled(ECollisionEnabled::NoCollision);
			Who.Mesh->SetupAttachment(RootComponent);
			Who.Mesh->SetRelativeTransform(FTransform(FRotator(0, B.Yaw, 0), FVector(B.At[0], B.At[1], B.At[2]), FVector(B.Size)));
			Who.Mesh->RegisterComponent();
			// What never moves keeps the paint of its model, so that the renderer can draw many of them at once.
			if (B.Count) Dress(Who, false);
		}
		if (!Who.Mesh || !B.Count) continue;
		Who.Mesh->SetRelativeTransform(FTransform(FRotator(0, B.Yaw, 0), FVector(B.At[0], B.At[1], B.At[2]), FVector(B.Size)));
		if (const bool Clear = B.Tint[3] < 0.99f; Clear != Who.Clear) Dress(Who, Clear);
		for (UMaterialInstanceDynamic* M : Who.Coats)
		{
			M->SetVectorParameterValue("Tint", FLinearColor(B.Tint[0], B.Tint[1], B.Tint[2], B.Tint[3]));
			M->SetVectorParameterValue("Flash", FLinearColor(B.Flash[0], B.Flash[1], B.Flash[2], B.Flash[3]));
			M->SetVectorParameterValue("Glow", FLinearColor(B.Glow[0], B.Glow[1], B.Glow[2], B.Glow[3]));
		}
		if (UNightsBody* Body = Cast<UNightsBody>(Who.Mesh)) Body->Lie(Page.Bones + B.First);
	}
	for (auto It = Solids.CreateIterator(); It; ++It)
	{
		if (It.Value().Seen) continue;
		if (It.Value().Mesh) It.Value().Mesh->DestroyComponent();
		It.RemoveCurrent();
	}
	for (UMaterialInstanceDynamic* M : Soil) M->SetVectorParameterValue("Holes", FLinearColor(Page.Holes[0], Page.Holes[1], Page.Holes[2], Page.Holes[3]));
}
