# Driftwood Isle: the third-person game

A third-person open-world pirate RPG on Hearth Engine, in Rust. This folder holds only Driftwood's own code and models.

**Hearth Engine is private.** None of its code goes in this repo, which is public. The game is built against a separate copy of it.

## Build and play (Linux)

Put the two folders side by side:

    somewhere/hearth-engine-rust      (git clone, with access)
    somewhere/Driftwood

Then:

    sudo apt install libasound2-dev libudev-dev pkg-config
    cd Driftwood/game
    cargo run --release

On a weak graphics card: `DRIFTWOOD_LOW=1 cargo run --release`.

| Key | Does |
|---|---|
| W A S D, mouse | move, look (wheel: closer or further) |
| Shift, Alt | sprint, stroll |
| Space | jump |
| E, 1 to 4 | talk or search, pick an answer |
| Tab | map (again: the whole sea) |
| J | quests: pick one for the compass to follow |
| R | back to the pier |
| Esc, F10 | pause, save and quit |

A controller works for everything except picking answers.

## What's in it

Fourteen isles of the East Sea, a ferry between them, people and six kinds of fish folk to talk to, and eight quests. A ship of your own:
Bess Oakum at Port Halcyon builds a sloop, a brig or a galleon, and you choose her paint, sails, emblem, flag, figurehead and name. She
lies at the pier of whichever isle you're on, and you can walk aboard. The game is saved by itself (`~/.local/share/driftwood/save.txt`).
Not yet: sailing her, fighting, sound, going inside buildings.

## The world's size

The planet is Earth's size at 1 to 1 (`PLANET` in `src/land.rs`); a bigger world is a bigger number. So far that only sets how the sea
curves away. The one island is about 300 m across. The rest needs Hearth's world streaming (`hearth-game::world_grid`) and its floating origin.

## Files

- `src/land.rs` the island's shape and colours, `src/place.rs` what stands on it, `src/play.rs` the player and camera,
  `src/body.rs` people and how they move, `src/story.rs` quests, `src/hud.rs` what's on screen
- `data/talk.txt` everything people say, `data/people.glb` the people (made by `../blender/people.py`)

## Checking it

`cargo test --release` plays the game by itself with the real keys and physics: both quests from start to end, walking on the pier,
stopping at walls, jumping, swimming and being rescued. `DRIFTWOOD_SHOTS=folder SHOT_WIDTH=3840 cargo run --release` draws pictures.
