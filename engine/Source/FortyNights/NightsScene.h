#pragma once
#include "Camera/CameraComponent.h"
#include "Components/PoseableMeshComponent.h"
#include "GameFramework/Actor.h"
#include "Nights.h"
#include "NightsScene.generated.h"

class UDirectionalLightComponent;
class UExponentialHeightFogComponent;
class UMaterialInstanceDynamic;
class USkyLightComponent;
class UStaticMeshComponent;

/** The eye over the board. Its picture can be shifted without turning it, as the page's lens does. */
UCLASS()
class UNightsEye : public UCameraComponent
{
	GENERATED_BODY()
public:
	/** Page units per unit at distance one, when nothing is zoomed. With Place it sees the board where src/field.rs lays it. */
	static constexpr double Lens = 1569.9;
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
private:
	void Dress(FNightsSolid& Who, bool Clear);
	void Pace();
	/** How large the scene is drawn, in hundredths of the window, and which of these it is now. */
	static constexpr float Shares[] = { 58, 66, 75, 86, 100 };
	int32 Share = 2, Most = 4, Calm = 0;
	float Cost = 12;
	UPROPERTY() TObjectPtr<UDirectionalLightComponent> Sun;
	UPROPERTY() TObjectPtr<USkyLightComponent> Sky;
	UPROPERTY() TObjectPtr<UExponentialHeightFogComponent> Air;
	UPROPERTY() TArray<TObjectPtr<UStaticMeshComponent>> Ground;
	UPROPERTY() TArray<TObjectPtr<UMaterialInstanceDynamic>> Soil;
	UPROPERTY() TMap<uint32, FNightsSolid> Solids;
	UPROPERTY() TMap<FName, TObjectPtr<UObject>> Models;
	bool Lit = true;
};
