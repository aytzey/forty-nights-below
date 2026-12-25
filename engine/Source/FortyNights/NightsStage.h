#pragma once
#include "GameFramework/Actor.h"
#include "GameFramework/GameModeBase.h"
#include "Nights.h"
#include "NightsStage.generated.h"

class UAudioComponent;
class UCameraComponent;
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
	UPROPERTY() TObjectPtr<UTexture2D> Texture;
	UPROPERTY() TObjectPtr<UMaterialInstanceDynamic> Paint;
	/** The same picture as water, for those that ever are. */
	UPROPERTY() TObjectPtr<UMaterialInstanceDynamic> Wet;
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
	void Pictures();
	void Paint(const NightsPage& Page);
	void Sound(const NightsPage& Page);
	USoundWave* Wave(const char* Name);
	UFUNCTION() void Played(UAudioComponent* Who);

	UPROPERTY() TObjectPtr<UCameraComponent> Eye;
	UPROPERTY() TObjectPtr<UNightsSheet> Sheet;
	UPROPERTY() TArray<TObjectPtr<UMaterialInterface>> Styles;
	UPROPERTY() TMap<uint32, FNightsImage> Images;
	/** Figures and shadows: every one in the page wears its own, by its place in the page. */
	UPROPERTY() TArray<TObjectPtr<UMaterialInstanceDynamic>> Coats;
	UPROPERTY() TArray<TObjectPtr<UMaterialInstanceDynamic>> Shades;
	UPROPERTY() TArray<TObjectPtr<UMaterialInstanceDynamic>> Lights;
	UPROPERTY() TMap<uint32, TObjectPtr<UAudioComponent>> Loops;
	UPROPERTY() TMap<FName, TObjectPtr<USoundWave>> Waves;
	Nights* Game = nullptr;
	/** -NightsTape=file: an evening recorded by examples/snap.rs plays instead of the player, takes its pictures, tells its times and quits. */
	void Tape(NightsInput& In);
	FString ReelFile;
	TArray<uint8> Reel;
	int32 Beat = 0;
	double Since = 0;
	TArray<float> Took, Drew;
};

UCLASS()
class ANightsMode : public AGameModeBase
{
	GENERATED_BODY()
public:
	ANightsMode();
	virtual void StartPlay() override;
};
