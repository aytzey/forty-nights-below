#include "NightsStage.h"
#include "Components/AudioComponent.h"
#include "Engine/Engine.h"
#include "Engine/GameViewportClient.h"
#include "Engine/ObjectLibrary.h"
#include "Engine/Texture2DDynamic.h"
#include "Framework/Application/SlateApplication.h"
#include "GameFramework/GameUserSettings.h"
#include "GameFramework/PlayerController.h"
#include "HAL/FileManager.h"
#include "DynamicRHI.h"
#include "Kismet/GameplayStatics.h"
#include "Kismet/KismetSystemLibrary.h"
#include "Materials/MaterialInstanceDynamic.h"
#include "Misc/CommandLine.h"
#include "Misc/FileHelper.h"
#include "Misc/Parse.h"
#include "Misc/Paths.h"
#include "NightsScene.h"
#include "NightsSheet.h"
#include "Sound/SoundWave.h"
#include "TextureResource.h"
#include "UnrealClient.h"

namespace
{
	/** The game's page is 1600 x 900, wider or higher windows see more of it. */
	constexpr float Wide = 1600, High = 900;
	/** Units from the camera to the page. */
	constexpr float Far = 3000;
	/** Thirty paintings arrive at once when a valley opens. So many seconds of a frame are for them. */
	constexpr double Budget = 0.004;
	/** What goes to the graphics card in one frame. */
	constexpr int64 Slice = 6 << 20;
	void Send(UTexture2DDynamic* To, uint32 Mip, FUpdateTextureRegion2D At, const uint8* From)
	{
		TArray<uint8> Bytes(From, At.Width * At.Height * 4);
		ENQUEUE_RENDER_COMMAND(NightsSlice)([R = To->GetResource(), Mip, At, Bytes = MoveTemp(Bytes)](FRHICommandListImmediate& List)
		{
			List.UpdateTexture2D(R->TextureRHI->GetTexture2D(), Mip, At, At.Width * 4, Bytes.GetData());
		});
	}
	/** The bits of NightsInput::Hit, in the order of KeyCode in src/kit.rs. */
	const FKey Keys[] = { EKeys::One, EKeys::Two, EKeys::Three, EKeys::Four, EKeys::Five, EKeys::Six, EKeys::Seven, EKeys::Enter, EKeys::Invalid, EKeys::SpaceBar, EKeys::Escape,
		EKeys::B, EKeys::C, EKeys::E, EKeys::H, EKeys::X, EKeys::Z, EKeys::F11, EKeys::Tab };
	const FName SheetName("Sheet"), ReliefName("Relief"), CoatNames[] = { "Frame", "Flash", "Glow", "Warp", "Lamp", "Hue" };
	FLinearColor Four(const float* V) { return FLinearColor(V[0], V[1], V[2], V[3]); }
}

ANightsMode::ANightsMode() { DefaultPawnClass = nullptr; }
void ANightsMode::StartPlay()
{
	Super::StartPlay();
	GetWorld()->SpawnActor<ANightsStage>();
}

FString NightsAssets()
{
	// Beside the program when it is installed, in the source tree otherwise.
	const FString Art = FPaths::ConvertRelativePathToFull(FPaths::Combine(FPaths::ProjectDir(), TEXT("assets")));
	return IFileManager::Get().DirectoryExists(*Art) ? Art : FPaths::ConvertRelativePathToFull(FPaths::Combine(FPaths::ProjectDir(), TEXT("../assets")));
}
ANightsStage::ANightsStage()
{
	PrimaryActorTick.bCanEverTick = true;
	RootComponent = CreateDefaultSubobject<USceneComponent>("Root");
	Sheet = CreateDefaultSubobject<UNightsSheet>("Sheet");
	Sheet->SetupAttachment(RootComponent);
	Eye = CreateDefaultSubobject<UNightsEye>("Eye");
	Eye->SetupAttachment(RootComponent);
	Eye->SetRelativeLocation(FVector(-Far, 0, 0));
	Eye->bConstrainAspectRatio = false;
	// The paintings bring their own light and colour: the camera only adds the glow of what is brighter than white.
	FPostProcessSettings& P = Eye->PostProcessSettings;
	P.bOverride_AutoExposureMethod = P.bOverride_AutoExposureBias = P.bOverride_AutoExposureApplyPhysicalCameraExposure = true;
	P.AutoExposureMethod = AEM_Manual;
	P.AutoExposureBias = 0;
	P.AutoExposureApplyPhysicalCameraExposure = false;
	P.bOverride_ToneCurveAmount = P.bOverride_ExpandGamut = P.bOverride_BlueCorrection = true;
	P.ToneCurveAmount = P.ExpandGamut = P.BlueCorrection = 0;
	P.bOverride_BloomIntensity = P.bOverride_BloomThreshold = P.bOverride_VignetteIntensity = P.bOverride_MotionBlurAmount = true;
	P.BloomIntensity = 0.6f;
	P.BloomThreshold = 1;
	P.VignetteIntensity = P.MotionBlurAmount = 0;
}

void ANightsStage::BeginPlay()
{
	Super::BeginPlay();
	for (const TCHAR* Name : { TEXT("/Game/Paint/Picture"), TEXT("/Game/Paint/Figure"), TEXT("/Game/Paint/Shadow"), TEXT("/Game/Paint/Light"), TEXT("/Game/Paint/Water"), TEXT("/Game/Paint/Air"), TEXT("/Game/Paint/Deep"), TEXT("/Game/Paint/Cast") })
		Styles.Add(LoadObject<UMaterialInterface>(nullptr, Name));
	Kinds = Styles.Num();
	for (const TCHAR* Where : { TEXT("Over"), TEXT("Far") })
		for (int32 I = 0; I < Kinds; I++) Styles.Add(LoadObject<UMaterialInterface>(nullptr, *(Styles[I]->GetPathName().Replace(*Styles[I]->GetName(), *(Styles[I]->GetName() + Where)))));
	Racks.SetNum(Styles.Num());
	Scene = GetWorld()->SpawnActor<ANightsScene>();
	Grade = LoadObject<UMaterialInterface>(nullptr, TEXT("/Game/Solid/Grade"));
	Sheet->Paints = Styles;
	Sheet->MarkRenderStateDirty();
	UObjectLibrary* Library = UObjectLibrary::CreateLibrary(USoundWave::StaticClass(), false, false);
	Library->LoadAssetsFromPath(TEXT("/Game/Audio"));
	TArray<USoundWave*> All;
	Library->GetObjects(All);
	for (USoundWave* W : All)
	{
		// A piece that fades in begins at nothing, and has to play all the same.
		W->VirtualizationMode = EVirtualizationMode::PlayWhenSilent;
		Waves.Add(W->GetFName(), W);
	}
	const FString Art = NightsAssets();
	if (FParse::Value(FCommandLine::Get(), TEXT("NightsTape="), ReelFile)) GEngine->SetMaxFPS(0), FFileHelper::LoadFileToArray(Reel, *ReelFile);
	Game = nights_open(TCHAR_TO_UTF8(*Art));
	if (APlayerController* Who = GetWorld()->GetFirstPlayerController())
	{
		Who->SetViewTarget(this);
		Who->bShowMouseCursor = true;
		FInputModeGameAndUI Mode;
		Mode.SetHideCursorDuringCapture(false);
		Who->SetInputMode(Mode);
	}
}
void ANightsStage::EndPlay(const EEndPlayReason::Type Reason)
{
	if (Game) nights_close(Game);
	Game = nullptr;
	Super::EndPlay(Reason);
}

void ANightsStage::Tick(float Dt)
{
	Super::Tick(Dt);
	if (!Game) return;
	NightsInput In = Hands(Dt);
	Tape(In);
	const float Scale = FMath::Max(FMath::Min(In.Size[0] / Wide, In.Size[1] / High), 0.01f);
	NightsPage Page;
	nights_frame(Game, &In, &Page);
	Look(Page, In.Size[0] / Scale / 2, In.Size[1] / Scale / 2);
	Scene->Show(Page);
	Sound(Page);
	Pictures();
	Paint(Page);
	if (Page.Quit) UKismetSystemLibrary::QuitGame(this, nullptr, EQuitPreference::Quit, false);
	// The engine keeps a file of its own about the window. The game's save is the one that counts.
	UGameUserSettings* S = GEngine->GetGameUserSettings();
	const bool Full = Page.FullScreen;
	if (Full != (S->GetFullscreenMode() != EWindowMode::Windowed) && !GIsEditor && ReelFile.IsEmpty())
	{
		S->SetFullscreenMode(Full ? EWindowMode::WindowedFullscreen : EWindowMode::Windowed);
		if (Full) S->SetScreenResolution(S->GetDesktopResolution());
		else S->SetScreenResolution(FIntPoint(1440, 810));
		S->ApplyResolutionSettings(false);
	}
}

void ANightsStage::Look(const NightsPage& Page, float HalfWide, float HalfHigh)
{
	const double Lens = Page.Scene ? UNightsEye::Lens * Page.Zoom : Far;
	Eye->SetFieldOfView(FMath::RadiansToDegrees(2 * FMath::Atan(HalfWide / Lens)));
	Eye->Shift = Page.Scene ? FVector2D(Page.Off[0] / HalfWide, -Page.Off[1] / HalfHigh) : FVector2D::ZeroVector;
	Eye->SetRelativeTransform(Page.Scene ? UNightsEye::Place : FTransform(FVector(-Far, 0, 0)));
	Sheet->SetRelativeTransform(Page.Scene ? UNightsEye::Place : FTransform::Identity);
	FPostProcessSettings& P = Eye->PostProcessSettings;
	P.WeightedBlendables.Array.Reset();
	if (Page.Scene) P.AddBlendable(Grade, 1);
	P.bOverride_AmbientOcclusionIntensity = P.bOverride_AmbientOcclusionRadius = P.bOverride_AmbientOcclusionPower = P.bOverride_AmbientOcclusionStaticFraction = true;
	P.AmbientOcclusionIntensity = Page.Scene ? 0.85f : 0;
	P.AmbientOcclusionRadius = 70;
	P.AmbientOcclusionPower = 1.6f;
}

NightsInput ANightsStage::Hands(float Dt) const
{
	NightsInput In{};
	In.Dt = Dt;
	In.Mouse[0] = In.Mouse[1] = -9999;
	FVector2D Size(Wide, High);
	if (GEngine->GameViewport) GEngine->GameViewport->GetViewportSize(Size);
	In.Size[0] = FMath::Max(Size.X, 1.);
	In.Size[1] = FMath::Max(Size.Y, 1.);
	const APlayerController* Who = GetWorld()->GetFirstPlayerController();
	if (!Who) return In;
	Who->GetMousePosition(In.Mouse[0], In.Mouse[1]);
	for (int32 I = 0; I < UE_ARRAY_COUNT(Keys); I++)
		if (Keys[I].IsValid() && Who->WasInputKeyJustPressed(Keys[I])) In.Hit |= 1u << I;
	In.Look = Who->IsInputKeyDown(EKeys::LeftShift) || Who->IsInputKeyDown(EKeys::RightShift);
	In.Left = Who->IsInputKeyDown(EKeys::LeftMouseButton) || Who->IsInputKeyDown(EKeys::SpaceBar);
	In.LeftHit = Who->WasInputKeyJustPressed(EKeys::LeftMouseButton);
	In.RightHit = Who->WasInputKeyJustPressed(EKeys::RightMouseButton);
	In.Focused = FSlateApplication::Get().IsActive();
	return In;
}

void ANightsStage::Tape(NightsInput& In)
{
	if (Reel.IsEmpty()) return;
	const double Now = FPlatformTime::Seconds();
	if (Beat == Reel.Num() / int32(sizeof(NightsInput)))
	{
		FString Said;
		const auto Tell = [&Said](TArray<float>& T, const TCHAR* What)
		{
			if (T.IsEmpty()) return;
			T.Sort();
			Said += FString::Printf(TEXT("%s, %d frames, half under %.2f ms, 99 of 100 under %.2f ms, worst %.1f ms\n"), What, T.Num(), T[T.Num() / 2], T[T.Num() * 99 / 100], T.Last());
		};
		Tell(Took, TEXT("frame"));
		Tell(Drew, TEXT("graphics card"));
		Said += Late;
		FFileHelper::SaveStringToFile(Said, *(FPaths::GetPath(ReelFile) / TEXT("ue/times.txt")));
		Reel.Empty();
		UKismetSystemLibrary::QuitGame(this, nullptr, EQuitPreference::Quit, false);
		return;
	}
	In = reinterpret_cast<const NightsInput*>(Reel.GetData())[Beat];
	if (In.Dt >= 0)
	{
		if (Since > 0 && Now - Since > 0.02) Late += FString::Printf(TEXT("%d: %.0f ms, %.1f MB in, %d out\n"), Beat, (Now - Since) * 1000, Read / 1048576., Left);
		if (Since > 0) Took.Add((Now - Since) * 1000), Drew.Add(FPlatformTime::ToMilliseconds(RHIGetGPUFrameCycles()));
		Since = Now;
		Beat++;
		return;
	}
	// Hold still until everything is read, take the picture, and go on.
	if (Since >= 0) Since = -Now;
	if (Now + Since > 1.2) Since = 0, Beat++;
	else if (Now + Since > 0.9 && !FScreenshotRequest::IsScreenshotRequested()) FScreenshotRequest::RequestScreenshot(FPaths::GetPath(ReelFile) / FString::Printf(TEXT("ue/%u.png"), In.Hit), FParse::Param(FCommandLine::Get(), TEXT("NightsUI")), false);
	In.Dt = 0;
	In.Hit = 0;
}

void ANightsStage::Slices(int64& Room)
{
	if (!Coming) return;
	for (; Mip < Half.Copies && Room > 0;)
	{
		const uint32 W = Half.W >> Mip, H = Half.H >> Mip, Rows = FMath::Clamp<int64>(Room / (W * 4), 1, H - Row);
		Send(Coming, Mip, FUpdateTextureRegion2D(0, Row, 0, 0, W, Rows), Half.Bytes);
		const int64 Bytes = int64(W) * Rows * 4;
		Half.Bytes += Bytes;
		Read += Bytes;
		Room -= Bytes;
		if ((Row += Rows) == H) Mip++, Row = 0;
	}
	if (Mip < Half.Copies) return;
	FNightsImage& Image = Images.Add(Half.Id);
	Image.Texture = Coming;
	Coming = nullptr;
}

void ANightsStage::Pictures()
{
	NightsPicture P;
	Read = Left = 0;
	int64 Room = Slice;
	Slices(Room);
	for (const double Start = FPlatformTime::Seconds(); !Coming && Room > 0 && FPlatformTime::Seconds() - Start < Budget && nights_picture(Game, &P);)
	{
		if (P.What == ENightsPicture::Gone)
		{
			// The collector comes once a minute, and by then a quick player has seen gigabytes of figures.
			FNightsImage Image;
			if (Images.RemoveAndCopyValue(P.Id, Image)) Image.Texture->ReleaseResource();
			Left++;
			continue;
		}
		if (P.What == ENightsPicture::Patch)
		{
			const FNightsImage* Image = Images.Find(P.Id);
			if (!Image) continue;
			Send(Image->Texture, 0, FUpdateTextureRegion2D(P.X, P.Y, 0, 0, P.W, P.H), P.Bytes);
			continue;
		}
		// Made by hand, because the engine's own way copies a painting twice and sends it in one frame.
		Coming = NewObject<UTexture2DDynamic>(this);
		Coming->SizeX = P.W;
		Coming->SizeY = P.H;
		Coming->Format = PF_R8G8B8A8;
		Coming->NumMips = P.Copies;
		// A relief holds numbers and no colours.
		Coming->SRGB = FCStringAnsi::Strncmp(P.Name, "relief/", 7) != 0;
		Coming->Filter = TF_Trilinear;
		Coming->SamplerAddressMode = AM_Clamp;
		Coming->UpdateResource();
		Half = P;
		Mip = Row = 0;
		Slices(Room);
	}
	if (Left) GEngine->ForceGarbageCollection(false);
}

void ANightsStage::Paint(const NightsPage& Page)
{
	TUniquePtr<FNightsFrame> F = MakeUnique<FNightsFrame>();
	F->Corners.SetNumUninitialized(Page.CornerCount);
	for (uint32 I = 0; I < Page.CornerCount; I++)
	{
		const NightsCorner& C = Page.Corners[I];
		FDynamicMeshVertex& V = F->Corners[I];
		if (Page.Scene)
		{
			// Back along the ray of the eye, as far as it is, or at the lens if it only lies on the page.
			const double Deep = UNightsEye::Lens / (C.Far > 0 ? C.Far : 1), K = Deep / (UNightsEye::Lens * Page.Zoom);
			V.Position = FVector3f(Deep, (C.At[0] - Wide / 2 - Page.Off[0]) * K, (High / 2 - C.At[1] + Page.Off[1]) * K);
		}
		else V.Position = FVector3f(0, C.At[0] - Wide / 2, High / 2 - C.At[1]);
		V.SetTangents(FVector3f(0, 1, 0), FVector3f(0, 0, -1), FVector3f(-1, 0, 0));
		V.Color = FColor::White;
		V.TextureCoordinate[0] = FVector2f(C.Uv[0], C.Uv[1]);
		V.TextureCoordinate[1] = FVector2f(C.Col[0], C.Col[1]);
		V.TextureCoordinate[2] = FVector2f(C.Col[2], C.Col[3]);
		V.TextureCoordinate[3] = FVector2f(C.At[0], C.At[1]);
	}
	F->Faces = TArray<uint32>(Page.Faces, Page.FaceCount);
	F->Pieces.Reserve(Page.PieceCount);
	for (FNightsRack& Rack : Racks) Rack.Worn = 0;
	for (uint32 I = 0; I < Page.PieceCount; I++)
	{
		const NightsPiece& P = Page.Pieces[I];
		FNightsImage* Image = Images.Find(P.Image);
		// Still being read.
		const bool Cast = P.Kind == ENightsLayer::Cast;
		if (!(Image || Cast) || !P.Count) continue;
		const int32 Where = !Page.Scene ? 0 : Page.Corners[P.Corner].Far > 0 ? 2 : 1, Style = int32(P.Kind) + Where * Kinds;
		if (!Cast && !Image->Paint[Where])
		{
			Image->Paint[Where] = UMaterialInstanceDynamic::Create(Styles[Where * Kinds], this);
			Image->Paint[Where]->SetTextureParameterValue(SheetName, Image->Texture);
		}
		UMaterialInterface* Wears = Cast ? nullptr : Image->Paint[Where].Get();
		if (P.Kind == ENightsLayer::Water)
		{
			if (!Image->Wet)
			{
				Image->Wet = UMaterialInstanceDynamic::Create(Styles[int32(P.Kind)], this);
				Image->Wet->SetTextureParameterValue(SheetName, Image->Texture);
			}
			Wears = Image->Wet;
		}
		if (P.Kind != ENightsLayer::Picture && P.Kind != ENightsLayer::Water)
		{
			FNightsRack& Rack = Racks[Style];
			if (Rack.Worn == Rack.Coats.Num()) Rack.Coats.Add(UMaterialInstanceDynamic::Create(Styles[Style], this));
			UMaterialInstanceDynamic* Coat = Rack.Coats[Rack.Worn++];
			Coat->SetTextureParameterValue(SheetName, Cast ? static_cast<UTexture*>(Scene->Film) : Image->Texture);
			const float* Values[] = { P.Frame, P.Flash, P.Glow, P.Warp, P.Lamp, P.Hue };
			for (int32 K = 0; K < UE_ARRAY_COUNT(CoatNames); K++) Coat->SetVectorParameterValue(CoatNames[K], Four(Values[K]));
			// Without its relief, or before that is read, paint is flat.
			const FNightsImage* Relief = P.Relief ? Images.Find(P.Relief) : nullptr;
			if (Relief) Coat->SetTextureParameterValue(ReliefName, Relief->Texture);
			Coat->SetVectorParameterValue("Lamp", FLinearColor(P.Lamp[0], P.Lamp[1], P.Lamp[2], Relief ? 1 : 0));
			Wears = Coat;
		}
		F->Pieces.Add({ int32(P.First), int32(P.Count), Wears->GetRenderProxy() });
	}
	Sheet->Show(MoveTemp(F));
}

USoundWave* ANightsStage::Wave(const char* Name)
{
	const TObjectPtr<USoundWave>* W = Waves.Find(FName(UTF8_TO_TCHAR(Name)));
	return W ? W->Get() : nullptr;
}
void ANightsStage::Sound(const NightsPage& Page)
{
	TSet<uint32> Wanted;
	for (uint32 I = 0; I < Page.LoopCount; I++)
	{
		const NightsLoop& L = Page.Loops[I];
		Wanted.Add(L.Id);
		TObjectPtr<UAudioComponent>& Plays = Loops.FindOrAdd(L.Id);
		if (!Plays)
		{
			USoundWave* W = Wave(L.Name);
			if (!W) continue;
			W->bLooping = L.Round;
			Plays = UGameplayStatics::CreateSound2D(this, W, L.Volume, 1, 0, nullptr, false, false);
			if (!Plays) continue;
			Plays->OnAudioFinishedNative.AddUObject(this, &ANightsStage::Played);
			Plays->Play();
		}
		Plays->SetVolumeMultiplier(L.Volume);
		if (Plays->bIsPaused != L.Paused) Plays->SetPaused(L.Paused);
	}
	for (auto It = Loops.CreateIterator(); It; ++It)
	{
		if (Wanted.Contains(It.Key())) continue;
		if (UAudioComponent* Plays = It.Value())
		{
			Plays->OnAudioFinishedNative.RemoveAll(this);
			Plays->Stop();
			Plays->DestroyComponent();
		}
		It.RemoveCurrent();
	}
	for (uint32 I = 0; I < Page.CallCount; I++)
		if (USoundWave* W = Wave(Page.Calls[I].Name)) UGameplayStatics::PlaySound2D(this, W, Page.Calls[I].Volume, Page.Calls[I].Speed);
}
void ANightsStage::Played(UAudioComponent* Who)
{
	if (const uint32* Id = Loops.FindKey(Who); Id && Game) nights_played(Game, *Id);
}
