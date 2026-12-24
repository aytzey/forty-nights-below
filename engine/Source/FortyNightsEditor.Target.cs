using UnrealBuildTool;

public class FortyNightsEditorTarget : TargetRules
{
	public FortyNightsEditorTarget(TargetInfo Target) : base(Target)
	{
		Type = TargetType.Editor;
		DefaultBuildSettings = BuildSettingsVersion.Latest;
		IncludeOrderVersion = EngineIncludeOrderVersion.Latest;
		ExtraModuleNames.Add("FortyNights");
	}
}
