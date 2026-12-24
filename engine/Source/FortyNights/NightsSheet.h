#pragma once
#include "Components/PrimitiveComponent.h"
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
class UNightsSheet : public UPrimitiveComponent
{
	GENERATED_BODY()
public:
	UNightsSheet();
	void Show(TUniquePtr<FNightsFrame> Frame);

	virtual FPrimitiveSceneProxy* CreateSceneProxy() override;
	virtual FBoxSphereBounds CalcBounds(const FTransform& LocalToWorld) const override;
	virtual void GetUsedMaterials(TArray<UMaterialInterface*>& Out, bool bGetDebugMaterials) const override;

	/** Every material a piece may wear, so that the renderer knows them before they are used. */
	UPROPERTY() TArray<TObjectPtr<UMaterialInterface>> Paints;
};
