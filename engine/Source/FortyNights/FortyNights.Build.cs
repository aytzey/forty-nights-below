using System.IO;
using UnrealBuildTool;

public class FortyNights : ModuleRules
{
	public FortyNights(ReadOnlyTargetRules Target) : base(Target)
	{
		PCHUsage = PCHUsageMode.UseExplicitOrSharedPCHs;
		PrivateDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "InputCore", "RenderCore", "RHI", "Slate", "SlateCore" });
		// The game itself, built by `cargo build --release` two folders up.
		string Game = Path.GetFullPath(Path.Combine(ModuleDirectory, "../../../target/release/libnights.a"));
		PublicAdditionalLibraries.Add(Game);
		ExternalDependencies.Add(Game);
	}
}
