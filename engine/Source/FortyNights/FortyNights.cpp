#include "HAL/FileManager.h"
#include "Misc/Paths.h"
#include "Modules/ModuleManager.h"
#include "ShaderCore.h"

class FFortyNights : public FDefaultGameModuleImpl
{
	virtual void StartupModule() override
	{
		// A packaged game has its shaders already.
		const FString Shaders = FPaths::Combine(FPaths::ProjectDir(), TEXT("Shaders"));
		if (IFileManager::Get().DirectoryExists(*Shaders)) AddShaderSourceDirectoryMapping(TEXT("/Nights"), Shaders);
	}
};
IMPLEMENT_PRIMARY_GAME_MODULE(FFortyNights, FortyNights, "FortyNights");
