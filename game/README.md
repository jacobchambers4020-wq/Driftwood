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
| E, 1 to 4 | talk, search, gather, take the wheel; pick an answer |
| Tab | map (again: the whole sea) |
| C or Ctrl | in the water: dive, and down (Space: up; W: the way you're looking) |
| F | fish, anywhere dry with water in front of you (G: sell what you've caught, to somebody who buys) |
| J | quests: pick one for the compass to follow |
| R | back to the pier (at the wheel: the ship too) |
| Esc, F10 | pause, save and quit |

At the wheel: W and S set more sail or less, A and D steer, S with no sail backs her off, and E moors her when a pier's near or else
drops anchor.

Diving: you've breath for 50 seconds, shown by a bar; it comes back at the surface. Out of it, you wake ashore, or aboard if your ship's at
anchor by you. Five sunken temples lie out at sea, somewhere else in every new game: look for pale water and bubbles, anchor over them, jump in,
and bring up what's inside (E takes it, and climbs back aboard at the ship's side).

Fishing: F casts. Watch the float; when it goes under, F again strikes. Hold F to wind the fish in, and let go while it runs or the line
snaps. There are six kinds, different ones by each isle and out at sea, and once in a while an Old King. Somebody on every isle buys them
(Edda on Driftwood).

A controller works for everything except picking answers.

## What's in it

Eighteen isles of the East Sea, a ferry between them, people and six kinds of fish folk to talk to, and nine quests. A new captain is a shipwright, a
musician, a fighter, a marksman or a navigator (the only one who can read the map). A ship of your own:
Bess Oakum at Port Halcyon builds a sloop, a brig or a galleon, and you choose her paint, sails, emblem, flag, figurehead and name. A
shipwright can build her instead at the workbench by any pier, from timber, canvas and iron found about the isles. Then sail her
between the isles: there's wind, rough water far out, shallows that turn her aside, and a mooring at every pier. The game is saved by itself (`~/.local/share/driftwood/save.txt`).
South of the isles are the two sides of the Calm Belt, where no wind blows and most of the great beasts live, and the Wild Water between them,
where the weather turns in seconds. A chart table on the ship lets a navigator lay a course she holds by herself.
One isle, Old Shellback, is on a turtle's back and swims: it's never quite where you left it, and only a ship can find it.
Not yet: fighting, sound, going inside buildings.

## The world's size

The planet is Earth's size at 1 to 1 (`PLANET` in `src/land.rs`); a bigger world is a bigger number. So far that only sets how the sea
curves away. The one island is about 300 m across. The rest needs Hearth's world streaming (`hearth-game::world_grid`) and its floating origin.

## Files

- `src/land.rs` the island's shape and colours, `src/place.rs` what stands on it, `src/play.rs` the player and camera,
  `src/body.rs` people and how they move, `src/story.rs` quests, `src/hud.rs` what's on screen,
  `src/ship.rs` the captain's ship, `src/sail.rs` sailing her, `src/bench.rs` the workbenches,
  `src/more.rs` the four newest isles, `src/weather.rs` the waters and their weather, `src/beasts.rs` the great beasts,
  `src/fish.rs` shoals, sharks and fishing,
  `src/temples.rs` the sunken temples and how it is under water
- `data/talk.txt` everything people say, `data/people.glb` the people (made by `../blender/people.py`)

## Checking it

`cargo test --release` plays the game by itself with the real keys and physics: both quests from start to end, walking on the pier,
stopping at walls, jumping, swimming and being rescued. `DRIFTWOOD_SHOTS=folder SHOT_WIDTH=3840 cargo run --release` draws pictures.
