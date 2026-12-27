#pragma once
#include "Camera/CameraComponent.h"
#include "Components/PoseableMeshComponent.h"
#include "GameFramework/Actor.h"
#include "Nights.h"
#include "NightsScene.generated.h"

class UDirectionalLightComponent;
class UExponentialHeightFogComponent;
class UMaterialInstanceDynamic;
class USceneCaptureComponent2D;
class USkyLightComponent;
class UStaticMeshComponent;
class UTextureRenderTarget2D;

/** The eye over the board. Its picture can be shifted without turning it, as the page's lens does. */
UCLASS()
class UNightsEye : public UCameraComponent
{
	GENERATED_BODY()
public:
	/** Page units per unit at distance one, when nothing is zoomed. With Place it sees the board where src/field.rs lays it. */
	static constexpr double Lens = 1799.4;
	static const FTransform Place;
	/** To the right and up, in half pictures. */
	FVector2D Shift = FVector2D::ZeroVector;
	virtual void GetCameraView(float Dt, FMinimalViewInfo& View) override;
};

/** A body whose bones the game lays. */
UCLASS()
class UNightsBody : public UPoseableMeshComponent
{
	GENERATED_BODY()
public:
	void Wear(class USkeletalMesh* Mesh, const char* Names);
	void Lie(const NightsBone* Bones);
private:
	/** For every bone of the model which of the game's it is, and how it is turned when nobody moves it. */
	TArray<int32> Which;
	TArray<FTransform> Rest, Own;
};

USTRUCT()
struct FNightsSolid
{
	GENERATED_BODY()
	UPROPERTY() TObjectPtr<UMeshComponent> Mesh;
	UPROPERTY() TArray<TObjectPtr<UMaterialInstanceDynamic>> Coats;
	FName Model;
	bool Clear = false, Seen = false;
};

/** The valley behind the page: ground, light, air and everybody in it. */
UCLASS()
class ANightsScene : public AActor
{
	GENERATED_BODY()
public:
	ANightsScene();
	virtual void BeginPlay() override;
	void Show(const NightsPage& Page);
	/** What the studio sees. It is as wide as FILM in src/solid.rs, and so many centimetres are on it. */
	UPROPERTY() TObjectPtr<UTextureRenderTarget2D> Film;
private:
	void Settle(const FString& Place);
	void Stand(const NightsSolid& B, const NightsBone* Bones, const FVector& From);
	void Dress(FNightsSolid& Who, bool Clear);
	void Pace();
	/** How large the scene is drawn, in hundredths of the window, and which of these it is now. */
	static constexpr float Shares[] = { 58, 66, 75, 86, 100 };
	int32 Share = 2, Most = 4, Calm = 0;
	float Cost = 12;
	UPROPERTY() TObjectPtr<UDirectionalLightComponent> Sun;
	UPROPERTY() TObjectPtr<USkyLightComponent> Sky;
	UPROPERTY() TObjectPtr<UExponentialHeightFogComponent> Air;
	/** What every place has: board, land, yard, far, shaft, and the paint of each. */
	UPROPERTY() TMap<FName, TObjectPtr<UStaticMeshComponent>> Ground;
	UPROPERTY() TMap<FName, TObjectPtr<UMaterialInstanceDynamic>> Soil;
	FString Here;
	/** Whoever is on a page without a board stands far below it, before an eye of their own. */
	static constexpr int32 FilmSize = 2048;
	static const FVector Studio;
	UPROPERTY() TObjectPtr<USceneCaptureComponent2D> Lens;
	/** Paint that is still being read when the picture is taken comes a moment later: the picture is taken again until then. */
	double Again = 0, Fresh = 0;
	UPROPERTY() TMap<uint32, FNightsSolid> Solids;
	UPROPERTY() TMap<FName, TObjectPtr<UObject>> Models;
	bool Lit = true;
};
