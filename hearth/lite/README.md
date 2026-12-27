# Laptop edition · Hearth 08

Extract the full folder to your home directory. Open a terminal inside Driftwood-Lite and run `sh play.sh`. The latest startup output goes into launch.log in this folder. If the game opens, try a smaller window around 960 × 540.

The ocean grid and terrain are lighter. The two surface textures now use 512 and 1024 pixels per side. The original movement height map, quest logic and executable are unchanged. Small differences between visible and walkable ground are possible. This build still requires compatible graphics hardware and drivers.

# Driftwood Isle • The missing cart

This first-person test covers the East Sea starting island. You arrive without a boat. Walk toward the dockmaster, press E within three metres, then take his manifest west to Lt. Vale. Follow the distance and turn hints back to port for 25 coins. Follow the new marker to Red Pass, inspect the broken cart with E, then return the seal to the dockmaster for 40 more coins.

Move with WASD, look with the mouse, sprint with left Shift and speak with E. R returns you to shore. The game also reads Hearth's default twin-stick bindings. Swimming drains stamina. At zero, a fishing crew returns you to port. The current quest and coins last until exit.

## Run on Linux x86-64

Extract the whole folder. Launch the driftwood executable directly or from this directory run `sh play.sh` on a desktop with a compatible graphics driver, ALSA and libudev. This is a local development build. It needs a display and does not run in Safari.

## Build from source

Use the hearth-rust directory of https://github.com/Hearth-Organization/hearth-engine on branch hearth/main. Install the dependencies in the engine README. In a fresh checkout, from hearth-rust, set PACK to this extracted directory and run

```sh
export PACK=/absolute/path/to/Driftwood-Lite
cp -n "$PACK/examples/driftwood.rs" hearth-game/examples/driftwood.rs
export DRIFTWOOD_SCENE="$PACK/scene"
cargo test -p hearth-game --example driftwood
cargo run -p hearth-game --example driftwood -- "$DRIFTWOOD_SCENE"
```

Use a fresh checkout so an older example with the same name is not reused. The game uses Hearth's existing update schedule, input, level importer, camera and UI. No engine changes are needed.

## Scope

Ground height follows the island mesh. The player can pass through buildings, vegetation and boats. Piers and stairs do not yet provide walkable surfaces. The two quest characters block movement. The remaining people and ships are static. Sailing, combat, saving, other islands and mobile controls are still ahead. This scene replaces the earlier stationary player model with a first-person viewpoint. The original model is included for later use.

## Capture the island without a window

From this folder run `DRIFTWOOD_SHOTS="$PWD/views.txt" ./driftwood`. Use an empty output directory if you want to keep earlier captures. The game writes named PNG images into the working directory. Each row lists a view name, the camera XYZ and the look-at XYZ. Arrival uses the live player camera and HUD. The others are fixed viewpoints in the same Hearth scene.

If the game closes immediately, run `sh play.sh` in a desktop terminal and check the error. The first load can take a minute or more. Headless rendering was tested separately from interactive desktop launch.
