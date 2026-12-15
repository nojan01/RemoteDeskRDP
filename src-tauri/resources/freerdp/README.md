# FreeRDP release resource

RemoteDeskRDP bundles patched FreeRDP 3.34.2 here as `MacFreeRDP.app`.
The preferred client is `Contents/MacOS/sdl-freerdp` (SDL3); the Cocoa client
`Contents/MacOS/MacFreeRDP` remains available as a fallback. Both clients and
all bundled libraries are universal (`arm64` and `x86_64`), use relative install
names and are signed before the parent application is notarized.

Build with `npm run build:rdp-backend`. The source repository keeps the patches,
licenses and build scripts; the generated binary bundle is not committed.
The release needs no Homebrew or XQuartz runtime. Development can select a
backend explicitly with `REMOTEDESK_RDP_EXECUTABLE`.

See `docs/FREERDP_PATCHES.md` for the maintained macOS and SDL adaptations.
