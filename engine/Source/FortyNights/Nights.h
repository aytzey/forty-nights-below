// The door to the game. src/bridge.rs is its other side: whoever moves a field here moves it there too.
#pragma once
#include <cstdint>

extern "C"
{
struct Nights;

struct NightsInput
{
	float Dt;
	float Size[2];
	float Mouse[2];
	uint32_t Hit;
	bool Look, Left, LeftHit, RightHit, Focused;
};

enum class ENightsLayer : uint32_t { Picture, Figure, Shadow, Light, Water, Air, Deep, Cast };

struct NightsCorner
{
	float At[2];
	float Uv[2];
	float Col[4];
	float Far;
};

struct NightsPiece
{
	ENightsLayer Kind;
	uint32_t Image;
	uint32_t First, Count;
	uint32_t Corner;
	uint32_t Relief;
	float Frame[4], Flash[4], Glow[4], Warp[4], Lamp[4], Hue[4];
};

struct NightsLoop
{
	uint32_t Id;
	const char* Name;
	float Volume;
	bool Paused, Round;
};

struct NightsCall
{
	const char* Name;
	float Volume, Speed;
};

struct NightsBone
{
	float Turn[4];
	float At[3];
	float Size;
};

struct NightsSolid
{
	uint32_t Id, First, Count;
	float Yaw;
	const char* Model;
	const char* Names;
	float At[3];
	float Size;
	float Tint[4], Flash[4], Glow[4], Coat[4];
};

struct NightsPage
{
	const NightsCorner* Corners;
	uint32_t CornerCount;
	const uint32_t* Faces;
	uint32_t FaceCount;
	const NightsPiece* Pieces;
	uint32_t PieceCount;
	const NightsLoop* Loops;
	uint32_t LoopCount;
	const NightsCall* Calls;
	uint32_t CallCount;
	const NightsSolid* Solids;
	uint32_t SolidCount;
	/** Those in the studio, whose picture the page shows. */
	uint32_t CastCount;
	const NightsSolid* Casts;
	const NightsBone* Bones;
	const char* Land;
	float Zoom;
	float Off[2];
	float Dark;
	float Holes[4];
	bool Scene, Expose, FullScreen, Quit;
};

enum class ENightsPicture : uint32_t { New, Patch, Gone };

struct NightsPicture
{
	ENightsPicture What;
	uint32_t Id;
	const char* Name;
	uint32_t X, Y, W, H;
	uint32_t Copies;
	const uint8_t* Bytes;
};

Nights* nights_open(const char* Assets);
void nights_close(Nights*);
void nights_frame(Nights*, const NightsInput*, NightsPage*);
bool nights_picture(Nights*, NightsPicture*);
void nights_played(Nights*, uint32_t Loop);
}

static_assert(sizeof(NightsInput) == 32 && offsetof(NightsInput, Hit) == 20 && offsetof(NightsInput, Focused) == 28);
static_assert(sizeof(NightsCorner) == 36 && sizeof(NightsPiece) == 120 && offsetof(NightsPiece, Frame) == 24);
static_assert(sizeof(NightsPage) == 160 && offsetof(NightsPage, Loops) == 48 && offsetof(NightsPage, Bones) == 104 && offsetof(NightsPage, Quit) == 155);
static_assert(sizeof(NightsSolid) == 112 && offsetof(NightsSolid, At) == 32 && offsetof(NightsSolid, Glow) == 80 && sizeof(NightsBone) == 32);
static_assert(sizeof(NightsLoop) == 24 && sizeof(NightsCall) == 16 && sizeof(NightsPicture) == 48 && offsetof(NightsPicture, Bytes) == 40);
