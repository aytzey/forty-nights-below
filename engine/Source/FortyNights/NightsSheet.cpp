#include "NightsSheet.h"
#include "Materials/MaterialInterface.h"
#include "Materials/MaterialRelevance.h"
#include "Materials/MaterialRenderProxy.h"
#include "PrimitiveSceneProxy.h"
#include "SceneManagement.h"

class FNightsProxy final : public FPrimitiveSceneProxy
{
public:
	FNightsProxy(const UNightsSheet* Sheet) : FPrimitiveSceneProxy(Sheet), Relevance(Sheet->GetMaterialRelevance(GetScene().GetShaderPlatform()))
	{
		// Each piece has its own material, and which one changes every frame.
		bVerifyUsedMaterials = false;
	}
	virtual SIZE_T GetTypeHash() const override { static size_t Unique; return reinterpret_cast<size_t>(&Unique); }
	virtual uint32 GetMemoryFootprint() const override { return sizeof(*this) + GetAllocatedSize(); }
	virtual bool CanBeOccluded() const override { return false; }

	virtual FPrimitiveViewRelevance GetViewRelevance(const FSceneView* View) const override
	{
		FPrimitiveViewRelevance R;
		R.bDrawRelevance = IsShown(View);
		R.bDynamicRelevance = true;
		R.bRenderInMainPass = true;
		Relevance.SetPrimitiveViewRelevance(R);
		return R;
	}
	virtual void GetDynamicMeshElements(const TArray<const FSceneView*>& Views, const FSceneViewFamily& Family, uint32 VisibilityMap, FMeshElementCollector& Collector) const override
	{
		if (!Frame || Frame->Pieces.IsEmpty()) return;
		for (int32 V = 0; V < Views.Num(); V++)
		{
			if (!(VisibilityMap & (1 << V))) continue;
			// One buffer for all, and a mesh for every piece. The renderer keeps meshes of one primitive in the order they come.
			FDynamicMeshBuilder Mesh(Views[V]->GetFeatureLevel(), 4, 0, false);
			Mesh.AddVertices(Frame->Corners);
			Mesh.AddTriangles(Frame->Faces);
			FDynamicMeshBuilderSettings How;
			How.CastShadow = How.bReceivesDecals = How.bUseSelectionOutline = false;
			How.bDisableBackfaceCulling = true;
			for (const FNightsFrame::FPiece& P : Frame->Pieces)
			{
				const FDynamicMeshDrawOffset Part{ uint32(P.First), 0, uint32(Frame->Corners.Num() - 1), uint32(P.Count / 3) };
				Mesh.GetMesh(GetLocalToWorld(), P.Paint, SDPG_World, How, &Part, V, Collector);
			}
		}
	}
	TUniquePtr<FNightsFrame> Frame;
private:
	FMaterialRelevance Relevance;
};

UNightsSheet::UNightsSheet()
{
	SetCollisionEnabled(ECollisionEnabled::NoCollision);
	CastShadow = false;
	bUseAsOccluder = false;
	SetGenerateOverlapEvents(false);
}
FPrimitiveSceneProxy* UNightsSheet::CreateSceneProxy() { return new FNightsProxy(this); }
FBoxSphereBounds UNightsSheet::CalcBounds(const FTransform&) const { return FBoxSphereBounds(FVector::ZeroVector, FVector(20000), 40000); }

void UNightsSheet::Show(TUniquePtr<FNightsFrame> Frame)
{
	FNightsProxy* Proxy = static_cast<FNightsProxy*>(SceneProxy);
	if (!Proxy) return;
	ENQUEUE_RENDER_COMMAND(NightsFrame)([Proxy, Frame = MoveTemp(Frame)](FRHICommandListImmediate&) mutable { Proxy->Frame = MoveTemp(Frame); });
}
