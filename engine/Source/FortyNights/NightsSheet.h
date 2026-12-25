#pragma once
#include "Components/MeshComponent.h"
#include "DynamicMeshBuilder.h"
#include "NightsSheet.generated.h"

/** One frame of the game, on its way to the render thread. */
struct FNightsFrame
{
	struct FPiece
	{
		int32 First, Count;
		FMaterialRenderProxy* Paint;
	};
	TArray<FDynamicMeshVertex> Corners;
	TArray<uint32> Faces;
	TArray<FPiece> Pieces;
};

/** Everything the game paints, in the order it paints it. It stands upright in front of the camera, a unit is a unit of the page. */
UCLASS()
class UNightsSheet : public UMeshComponent
{
	GENERATED_BODY()
public:
	UNightsSheet();
	void Show(TUniquePtr<FNightsFrame> Frame);

	virtual FPrimitiveSceneProxy* CreateSceneProxy() override;
	virtual FBoxSphereBounds CalcBounds(const FTransform& LocalToWorld) const override;
	virtual int32 GetNumMaterials() const override { return Paints.Num(); }
	virtual UMaterialInterface* GetMaterial(int32 I) const override { return Paints.IsValidIndex(I) ? Paints[I].Get() : nullptr; }

	/** Every material a piece may wear, so that the renderer knows them before they are used. */
	UPROPERTY() TArray<TObjectPtr<UMaterialInterface>> Paints;
};
