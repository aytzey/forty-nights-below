#pragma once
#include "GameFramework/Actor.h"
#include "GameFramework/GameModeBase.h"
#include "Nights.h"
#include "NightsStage.generated.h"

/** The game's own folder of paintings and texts. */
FString NightsAssets();

class UAudioComponent;
class ANightsScene;
class UNightsEye;
class UMaterialInstanceDynamic;
class UMaterialInterface;
class UNightsSheet;
class USoundWave;
class UTexture2D;

/** The paintings that belong to one image of the game: the texture, and the plain material that shows it. */
USTRUCT()
struct FNightsImage
{
	GENERATED_BODY()
	UPROPERTY() TObjectPtr<UTexture2DDynamic> Texture;
	/** By place: alone, over a scene, in a scene. */
	UPROPERTY() TObjectPtr<UMaterialInstanceDynamic> Paint[3];
	/** The same picture as water, for those that ever are. */
	UPROPERTY() TObjectPtr<UMaterialInstanceDynamic> Wet;
};

USTRUCT()
struct FNightsRack
{
	GENERATED_BODY()
	UPROPERTY() TArray<TObjectPtr<UMaterialInstanceDynamic>> Coats;
	/** Worn in this page. */
	int32 Worn = 0;
};

/** Holds the game, hands it what the player does, and shows and sounds what it answers. */
UCLASS()
class ANightsStage : public AActor
{
	GENERATED_BODY()
public:
	ANightsStage();
	virtual void BeginPlay() override;
	virtual void EndPlay(const EEndPlayReason::Type Reason) override;
	virtual void Tick(float Dt) override;
private:
	NightsInput Hands(float Dt) const;
	void Look(const NightsPage& Page, float HalfWide, float HalfHigh);
	void Pictures();
	void Slices(int64& Room);
	void Paint(const NightsPage& Page);
	void Sound(const NightsPage& Page);
	USoundWave* Wave(const char* Name);
	UFUNCTION() void Played(UAudioComponent* Who);

	UPROPERTY() TObjectPtr<UNightsEye> Eye;
	UPROPERTY() TObjectPtr<ANightsScene> Scene;
	UPROPERTY() TObjectPtr<UMaterialInterface> Grade;
	UPROPERTY() TObjectPtr<UNightsSheet> Sheet;
	/** For a page alone, then the same for what lies over a scene, then for what lies in it. */
	UPROPERTY() TArray<TObjectPtr<UMaterialInterface>> Styles;
	UPROPERTY() TMap<uint32, FNightsImage> Images;
	/** By kind. Whatever has a coat wears its own, by its place in the page. */
	UPROPERTY() TArray<FNightsRack> Racks;
	UPROPERTY() TMap<uint32, TObjectPtr<UAudioComponent>> Loops;
	UPROPERTY() TMap<FName, TObjectPtr<USoundWave>> Waves;
	Nights* Game = nullptr;
	/** How many styles there are for each of the three places. */
	int32 Kinds = 0;
	/** -NightsTape=file: an evening recorded by examples/snap.rs plays instead of the player, takes its pictures, tells its times and quits. */
	void Tape(NightsInput& In);
	FString ReelFile;
	TArray<uint8> Reel;
	int32 Beat = 0;
	double Since = 0;
	TArray<float> Took, Drew;
	/** Slow frames of a tape: which one, how long, and what was read or thrown away in it. */
	FString Late;
	int64 Read = 0;
	int32 Left = 0;
	/** The painting that is on its way to the graphics card, slice by slice, and how far it has come. */
	UPROPERTY() TObjectPtr<UTexture2DDynamic> Coming;
	NightsPicture Half{};
	uint32 Mip = 0, Row = 0;
};

UCLASS()
class ANightsMode : public AGameModeBase
{
	GENERATED_BODY()
public:
	ANightsMode();
	virtual void StartPlay() override;
};
