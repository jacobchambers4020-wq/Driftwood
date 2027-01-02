# Driftwood Isle: read this first

**Direction (the owner, Dec 26, 2026).** Driftwood is a third-person open-world pirate RPG in the manner of Skyrim and Fallout, on Hearth
Engine, in Rust. It is not a browser game any more: `browser/`, `ship/` and `hearth/` are history. **Work in `game/`** (see `game/README.md`).

- **The world is Earth-sized at 1 to 1, maybe bigger.** Built up piece by piece; the first piece is Driftwood Isle.
- **High-end models, made in Blender** by scripts in `blender/`, all our own designs.
- **Show the owner high-resolution (4K) screenshots** of what changed.
- **Hearth Engine is private and this repo is public.** Never copy engine code here. The game builds against a copy of
  `Hearth-Organization/hearth-engine-rust` next to this folder.
- **Anything added to or fixed in the engine goes to its owner, Dragongamer9**, as a pull request from a `jacob/<short-name>` branch, one
  thing each. Never push to its `main`, and never merge or close the pull request. Follow that repo's own `CLAUDE.md`.
- Known engine wish: `sky()` in `shader.wgsl` goes from horizon to ground light within about 15 degrees, which draws hard lines across
  faces in shade. The game gets round it with `Environment::gi`.

The rest of this page is GPT's older handoff. Its world and story notes still hold; its build notes are about the old versions.

---

# Claude handoff — Driftwood Isle

## Owner and goal
The project owner is developing an original open-world pirate RPG, Driftwood Isle, inspired by the adventure genre. Use original names, characters, art, and assets; do not copy copyrighted franchises. The owner prefers to see screenshots and video directly, wants mobile-friendly browser play with iPhone touch controls, and also targets lower-powered Linux hardware. He prefers iterative, playable updates, not just concept descriptions.

## Repository map and starting points
- `browser/index.html`: latest saved browser build, 0.24, with shared image assets in `assets/browser/`. Treat it as the browser baseline. Historical numbered HTML snapshots belong in `archives/browser/`.
- `hearth/lite/`: editable Rust example and lower-resource scene configuration, extracted from the latest Lite package. `hearth/standard/` is the standard Hearth 08 version. The original complete ZIPs (including Linux binary) and model binaries are staged in the remaining-project transfer bundle; they are not yet on remote main.
- `ship/index.html`: latest saved Tide-Pearl ship experiment. Earlier versions are historical snapshots.
- `art/`: saved concept art and actual game screenshots; distinguish concept images from implemented gameplay.
- `media/`: gameplay previews are in the remaining-project transfer bundle; `docs/`: inventory of the import.
- Do not rewrite or discard the historical files. Use separate commits and preserve assets. No engine or third-party dependency source is bundled unless explicitly present in an archive.

## Desktop status and launch problem
Hearth 08 is a first-person quest prototype on the East Sea starting island. The existing Rust example is `examples/driftwood.rs` inside each Hearth source folder. It uses Hearth's update schedule, input, level importer, camera, and UI. Lite reduces the ocean grid, terrain and texture resolution while retaining the original height map and quest logic; its executable is unchanged from 08. Prior notes describe headless screenshots as tested, but interactive desktop operation on target hardware is not confirmed.

The latest desktop launch is unverified; diagnose any startup failure using the launcher log and GPU/driver capabilities. Vulkan enumeration alone does not prove the app can open a window. Do not assume a cause or install packages blindly.

First troubleshooting sequence:
1. Extract the entire `Driftwood-Lite.zip` on the target Linux machine; in a desktop terminal cd into the extracted directory and run `sh play.sh`. Ask for `launch.log` (the launcher logs startup, Vulkan summary, backtrace, and exit status).
2. Check display session, architecture, executable permissions, dynamic library dependencies (`ldd ./driftwood`), supported Vulkan features/driver, and any exact error in the log. Determine if it fails before window creation or hangs during loading. Do not claim it works without a real interactive test.
3. If necessary rebuild against the compatible Hearth revision. The upstream engine is `Hearth-Organization/hearth-engine`, branch `hearth/main`; an owner-maintained fork may also be available. Follow engine README and inspect its current state rather than assuming the latest revision matches the snapshot. From a **fresh** `hearth-rust` checkout, copy the selected `examples/driftwood.rs` to `hearth-game/examples/driftwood.rs` (avoid overwriting other work), set `DRIFTWOOD_SCENE` to the absolute `scene` path and run `cargo test -p hearth-game --example driftwood` then `cargo run -p hearth-game --example driftwood -- "$DRIFTWOOD_SCENE"`. See the original package READMEs.
4. Flag any **new Rust code** to the project owner and especially any requested upstream engine change for collaborator review. This import is existing Rust, not new engine development. Do not push changes to the upstream engine or a fork without explicit permission.

Desktop implementation per package README: WASD, mouse look, Shift sprint, E interact, R return to shore; two quest stages (dockmaster manifest to Lt. Vale, then broken cart investigation and seal return), coins, swimming stamina/recovery. Static ships, people and some scenery; building and pier collisions incomplete; sailing, combat, saves, other islands and mobile controls not yet implemented in this desktop build. The browser prototype may implement different systems; inspect its code and test instead of assuming parity.

## Agreed world and creative direction (design goals, not claims of completed implementation)
- Earth-like globe with North, East, South, West Seas; massive world-dividing mountain wall and a calm belt that prevents ordinary sailing. Four giant waterfall crossings. East Sea is the initial starting region. A player starts with no boat.
- Driftwood Isle (East): starter settlement, mountains and bandits, tall Marine base, merchant ship, 3–4 fishing boats, grotto with small Fishman town, half-submerged temple.
- Doom Island (West): desert kingdom, oppressive king, castle near human village, half-giant village on other side, smaller Marine outpost, desert raiders/criminals.
- Frostbite Island (North; earlier artifacts may say Frostfang): snowy wasteland, three villages each with docks; mountain werebear village descends to its dock; iron-bottom ice-breaking boats.
- Sky Peak Island (South): mountain peaks rising from ocean, bridges between high peaks, capital castle on tallest middle peak ruled by avian people, docks with up/down conveyors, trading village Marine outpost, lower caves, secret underwater dungeon beneath capital, volcano that launches to a floating island with avian monk temple. Some latest art shows eight peaks/docks; use current designs as reference, confirm final layout with the owner.
- Role options: craftsman, musician, fighter, marksman/archer. Recruit crew to cover weaknesses; randomized recruitment can yield no recruits on an island. Reputation and player name matter.
- Boats can be earned, purchased or stolen; stow away or join a crew then leave; consequences may include being thrown overboard. Swimming/survival and island save-point respawns; giant sea creatures in dangerous ocean zones. Weapons can grow powerful through mastery. Temples have puzzles and hidden doors, including some opened by musicians. Soul drinks grant powers but remove swimming ability; scrolls reveal drink information. Marines joinable; bases/outposts.
- Visual style: less blocky, more realistic, but feasible on hardware. Preserve original art identity. Use mobile touch controls on browser; optimize scene assets for laptop.

## Prioritized next work
1. Fix/reproduce the Hearth Lite launch failure using actual log evidence; verify stock 08 and Lite separately.
2. Test browser 0.24 on desktop and iPhone Safari (movement, UI, touch and all four starter islands). Inventory what is truly implemented rather than promising features.
3. Establish single editable browser source and small tested incremental commits. Maintain version history. Avoid sending giant duplicated builds unnecessarily.
4. Improve collision, NPC interaction, boat acquisition and sailing, crew, survival/save points. Build out remaining island content only with explicit design approval.
5. Record test results, screenshots, version and known limitations in a changelog. Keep the game original and do not conflate render concepts with live gameplay.

## Import caveat
The archived source packages and art (some still pending GitHub upload) are prior saved artifacts, not a newly tested build. `docs/IMPORT-INVENTORY.md` identifies which saved files were copied and any retrieval failures. Do not assume every target system or feature works. The repository is public: avoid committing credentials, personal logs, unrelated projects, or private user information.

## The world so far (December 28, 2026)
- `game/src/isles.rs`: where each isle is, its shape, building plots, roads and pier. The first ten: Driftwood, Gullrest, Cinder Isle, Lantern Ring,
  Greenmantle, High Concord (the World Government's citadel on the Great Wall), Port Halcyon, Millers' Down, Sawtooth, Tanglefoot.
- `settle.rs`: what's built on each. `place.rs`: Driftwood's own, and drawing them all (the near isle in full, the rest as their skyline).
- `sea.rs`: the strong card's ocean (shore maps, breakers, boats that ride the waves). The laptop's sea is flat.
- The ferry (a bell at every pier) and the Climb (the railway up the Wall) are ways to get about besides sailing.
- After changing an isle's ground or buildings, paint its laptop ground again: `BAKE_ISLE=n DRIFTWOOD_BAKE=x.png DRIFTWOOD_LOW=1 driftwood`,
  saved as `game/data/ground_low_n.jpg`.
- Names and designs are Driftwood's own. The sea is the East Sea.
- **Who lives where** (the owner, Dec 28, 2026: a mix of humans and different kinds of fish folk; some isles all one, some all the other,
  some both). `folk()` in `story.rs` says which, and a test holds the townspeople to it. Humans: Gullrest, Cinder Isle, High Concord,
  Millers' Down, Bellspire. Fish folk: Lantern Ring, Sawtooth, Tanglefoot, Pearl Hollow. Both: Driftwood, Greenmantle, Port Halcyon,
  Brinefield, Ribhaven. People and the bird folk: Sky Peak Island.
- Six kinds of fish folk so far (reef, shark, angler, octopus, eel, puffer), made by `blender/fishfolk.py` (then `low.py fish`).
- Fish folk stand taller and are built heavier than people (the owner, Dec 28, 2026): `stature()` in `play.rs`. Sharks are the biggest.
- **Two pictures, picked by the graphics card** (`low()` in `main.rs`): built-in graphics get the laptop's, a card of its own gets the
  average PC's (the owner, Dec 28, 2026: "just make it for a average decent computer"). `DRIFTWOOD_LOW=1` or `=0` overrides it. Both keep
  only the isle you're on in full and lower their own sharpness to hold 60 frames a second. Never yet timed on a real separate card.
- **The outer isles** (`far.rs`; Dec 28, 2026): Pearl Hollow (fish folk, shell-roofed houses in a cove, after `art/Echo Grotto Fishman Village.png`),
  Bellspire (humans, a bell-founders' town on three pillars of rock with bridges between), Brinefield (both, salt pans) and Ribhaven
  (both, a street under a giant skeleton). Isles with colours of their own have them in `place.rs`'s `tinted`. The ferry lists nine at a
  time; 0 turns the page. New isles go at the end of `ISLES`: their numbers are used all over.
- **Your own ship** (the owner, Dec 28, 2026: "designing your own pirate ship"): `ship.rs` (designs, berths, drawing), the models and
  what's solid aboard from `blender/ship.py` (`--solid` for only the last). Each pier's west side is kept clear for her. A test walks every
  hull at every isle from the pier to the wheel. She stays where she's left (`Ship.lies`); the ferry's list has [Q] to send for her.
- **Sailing** (the owner, Dec 28, 2026: "do sailing"): `sail.rs`. At the wheel nothing of her is solid and the captain's carried; let go and
  she's at anchor with solid decks. `touches` feels for anything under her from the ground, the Wall and what's solid; she turns from it by
  herself and is eased off if she touches. The sails that are lowered are the model's parts called `sail` and `sail_main`: keep those names.
  Under sail the next isle is made on another thread and put on the card a few milliseconds at a time (`place.rs`: `arrive`, `more`).
- **Trades** (`Class` in `story.rs`; the shipwright is the craftsman of the role list): picked once, when a game begins. Shipwright: the
  workbenches. Fighter: twice the sprinting and swimming. Marksman: glints on things to find from 60 m, not 26. Musician (Jacob, Dec 29, 2026:
  "calms the sea ... or calms the creatures that try to attack you", and "doesn't make the ship go fast"): at sea the waves lie down
  (`sea.rs`: `settle`) and the beasts swim along. Navigator (same day: "the one to make the ship go the fastest and the smoothest", "the
  only one who can use the map"): 22% faster, less thrown about, less slowed in the Calm Belt, and nobody else can open the map (the ferry's
  list shows them no chart). There's no fighting yet, so nothing says there is.
- **Smaller ships are faster** (Jacob, Dec 29, 2026): `TOP` in `sail.rs`.
- **The chart table** (same day: "a navigation workbench where you can put on your ship"): [T] while she's on the slip, 40 coins at Bess
  Oakum's or timber, canvas and iron at a bench. It stands aft of the wheel (`ship.rs`: `table_at`); a navigator lays a course at it, and at
  the wheel, hands off, she holds it (`sail.rs`: `holds`).
- **The waters** (`weather.rs`; Jacob, Dec 29, 2026: "make two sides of it, the top and the bottom of it, the calm belt, and the middle of it
  just a crazy sea ... weather can go sideways in an instant"): south of the isles a windless strip, then the Wild Water, whose weather turns
  every 24 seconds within 3 (squall, storm with lightning, fog, lull, fair), then another windless strip. In the East Sea it's rough
  only out between the isles. The world map in `world/` still shows a plain belt.
- **Isles 14 to 17** (Jacob, Dec 29, 2026: "start putting more islands"): `more.rs`. Cutlass Cay (pirates, hull-roofed houses, a fort under a stone
  skull), Old Shellback (fish folk on a turtle's shell: `dome`, `scute`), Petalmere (terraces, pagoda; its trees are the ordinary ones drawn
  pink in `place.rs`) and Capstead (mushroom houses; a stair, `stair`, up Old Cap to a gallery). A new isle needs a line in `ISLES`, its
  `inland` and `height`, colours in `land.rs`, `place.rs` (`tint`) and the chart (`hud.rs`), a bench and piles, `WATERS` and a buyer,
  `folk`, three people with talk, a bottle (and `BOTTLES`), and its painted laptop ground.
- **The South Sea and Sky Peak Island** (Jacob, Dec 30, 2026: "work on the South Sea"; "It was the starter island"; "There should be 4 starter
  islands"): isle 18, south of the second windless strip. `sky.rs` is its shape, conveyors, bridges, castle, docks, falls and caves; `towns.rs`
  the detail of its towns and castle ("I want just as much detail as in Driftwood"). The layout is his own: `art/Sky Peak royal archipelago.png`, and
  the names, people and the order of the bridges from `browser/index.html`. `PEAKS` is in the browser version's order. Not built yet from his
  plan: the drowned vault under Crown Peak (dawn, wind, crown), the volcano that launches to a floating island, and its monks' temple.
- **The four starter islands** (`STARTS` in `play.rs`): after a trade is picked, a new game asks which sea to begin in. All four
  can be picked. No ferry goes from one sea to another; a ship can. Each sea
  has its own chart (`isles.rs`: `SEAS`, `sea_of`).
- **The bird folk, the Skyborn** (`blender/birdfolk.py`, then `low.py birds`): eagle, hawk, owl, falcon, raven, macaw and horned owl, each townsperson
  with their own kind, colours and gear (`skyborn` in `play.rs`). A little smaller than people, "not overly small" (Jacob, Dec 30, 2026): `stature`.
- **Weight**: `DRIFTWOOD_WEIGH=1` prints how many triangles each part of Sky Peak has. It's about 540 thousand on a laptop, 1.1 million otherwise.
  Small round things go through `sky.rs`'s own `lump`, `lathe` and `tube`, which give them only the sides they need.
- **The isles round Sky Peak** (`south.rs`; Jacob, Dec 30, 2026: "start making the rest of the islands in the South Sea", "similar to the
  island, but also make different types"): Kitewind (19) and Thunderhead (24) have peaks, a conveyor (`sky::LIFTS`, after the first eight) and
  a bridge like Sky Peak's; Nestfall (20) is a town up in giant trees (`stair`, `CANOPY`); Copperstep (21) a stepped quarry round a lake;
  Drumreef (22) cays and boardwalks round a stage of giant drums; Thistledown (23) giant dandelion clocks. `country` puts the farms, racks,
  boats and camps between; `Airs` moves the kites, seeds and lightning. The quest "The Kite That Reaches" goes round four of them.
- **The Sky Temple** (`drift.rs`; "make the Sky Temple move around the South Sea", "big pockets of water shooting up to get up to the
  island", "you'd have to find it", "and time it") isn't in `ISLES`: it drifts round `WAY`, 190 m up, holds still while you're within
  `SHY`, and is solid only then. Its waterspout comes up through the well in its middle every `PERIOD` seconds: it boils for `BOIL`, then takes
  whoever's in it (swimming, aboard or at the wheel) during the first `CATCH` seconds of the blow. `FALSE` are five others that toss you
  back in the sea. The abbess gives the sky feather: hold jump to glide. Its monks are `LOCALS` with a height over 150 (`aloft`). Anything new
  out in the South Sea keeps clear of `WAY` and `FALSE` (there's a test).
- **One picture on the card for each surface** (`Kit::sheets`), shared by every isle's colours: that saved 1.7 GB in the full version. Don't
  give an isle pictures of its own; tint them.
- **Nine more isles in the South Sea** (`outer.rs`; Jacob, Dec 30, 2026: "the same amount of islands that there is in the East Blue", "big",
  "spread out"): Larkspire, Glasshaven, Steamstair, Canebrake, Stillwing, Waxwell, Loftmoor, Rustholt, Magpie Cross (25 to 33), with Flotsam
  (34) and the Sky Temple as many as the East has. Two quests: `feast` and `eye`.
- **Villages aren't all laid out alike** ("don't make all the islands set up the same"; `south.rs`: `Plan`): round a green (three ways), along
  the waterfront, strung along the road, or round a big hall. Houses off the green have their ground levelled for them (`pads`).
- **Bases, camps and pirates** (`camps.rs`; "put bigger military bases on some ... even the ones back in the East Sea", "bandit camps ... just
  on some", "two or three of the islands ... just pirate islands"): `spots.rs` lists where each is, how big, which way its gate looks and where
  its track leaves the road; the ground, the clearing and the worn earth follow from it. Bases: Port Halcyon, Millers' Down, Brinefield;
  Kitewind, Thunderhead, Steamstair, Glasshaven. Bandits: Driftwood, Greenmantle, Ribhaven, Capstead; Larkspire, Canebrake, Stillwing, Waxwell,
  Rustholt. Pirate isles: Cutlass Cay, Sawtooth, Tanglefoot; Loftmoor, Magpie Cross, Flotsam. Nobody fights yet: they only talk.
- **Flotsam** (`camps.rs`: `flotsam`; "just out of floating ships ... broken down ships ... in a island shape, and it stays still"): 18 hulks
  round and on a raft of old decks, no land at all. `RAFT`, `HOLES`, `HULKS`; its ground (`raft_height`) lies hidden just under the boards.
- **Pirates' shops** ("a few more shops on the pirate village"): `STANDS` and `shop` (eight trades). They talk; there's no buying there yet.
- **Trees and bones** ("add all the detail to the bones and trees"): trees are from Blender now (below). Crowns that are built go through
  `Place::turned` (turned leaves) or `Place::crown`. Bones outside Ribhaven and Cutlass Cay are built in `Surface::Snow` through `camps::bony`,
  which hands them to `Place::bones` with the old-bone picture (needs `p.bony = true` first).
- An isle whose ground, buildings or trees change needs its laptop ground baked again (`BAKE_ISLE`).
- **The West Sea and Doom Island** (Jacob, Dec 31, 2026: "start working on the West Blue"): isle 35, the West Sea's starter island, west of the
  Wild Water, which has a stretch running north to south too (`weather.rs`'s `west`, `belt`, `wild`; `sail.rs`'s `EDGE` is two boxes).
  `doom.rs` is its shape, colours, castle, quarry village, oasis, market, raiders' camp, arch and aqueducts, laid out as in Jacob's own
  drawing and browser version (check changes to the layout with him). Its people are his (`play.rs`'s `desert` has their clothes);
  the half-giants are `Kin::HalfGiant`. The aqueducts are dry until the story's `channels`. Anything laid over the land with `max` must be
  above 0.01 there, or the seabed comes up to sea level.
- **The isles round Doom Island** (`west.rs`; Jacob, Dec 31, 2026: "islands around it. Make them similar but not the exact same ... spread out"):
  Camelback (36, caravan town, two great dunes), High Mesa (37, people and half-giants, a town cut in a cliff, another on top), Old Paw (39, a stone beast being dug out, robbers), Dategrove (40, palms and water channels), Bluedome
  (41, people and fish folk, domes, a Marine keep), Potsherd (42, half-giants who live in pots) and Kingsrow (43, statues and a stepped tomb).
  `west::ours` says which: it picks their colours (`grounds`, `colour`, `tinted`), their country's hills (`relief`), hamlets and ruins. Two
  quests: `seals` and `pinch`. Shots: `sea`, `town`, `mid`, `yard` and `over` with the isle's number.
- **The Roar** (44, `arena.rs`; Jacob, Dec 31, 2026: "Make one of the islands a giant stadium where they have like battles ... just make the whole
  island just a big old stadium"): fifty rows round a floor of sand, open to the south. Three pairs fight all day (`now` says where each is and
  what they're about at any moment; `body.rs`'s `Fight` is how that's posed; `play.rs`'s `fighter` is how they look). The crowd are props (`crowd0` to 2).
  They're to be watched: nobody can hurt the captain yet, nor the captain them. Quest `band`.
- **Half-giants** (Jacob, Jan 1, 2027: "three islands fully giant islands ... maybe four of them, a mix between them. Plus the beginner island"): all
  half-giants on High Mesa, Potsherd and Kingsrow; people and half-giants on Doom Island, Camelback, Old Paw, Dategrove and the Roar. People
  and fish folk at Bluedome. Houses are built to their size (`west.rs`: `roomy`, `grown`).
- **The second eight** (`sands.rs`, isles 45-51, and 38; Jacob, Jan 1, 2027: "make the same amount of islands that you have in the other two": 18 in each
  sea now): Halfburied (a city up to its roofs in sand), Whitepan (salt, ships on wheels, a pirates' den), Gildvein (gold mine, stockade),
  Spikebloom (cactus houses), Nightsand (black sand, a glass mirror, bandits), Echo Gap (houses hung in a gorge; people and Skyborn), Noonstone
  (a sundial you can climb, star fort), Manyhue (38: dye vats; people and fish folk). `west.rs` hands over to `sands.rs` for all of them
  (`sands::mine`). Their own models are in `blender/sands.py`, built and joined by `desert.py`. Quests: `sun`, `cup`, `echo`. Shots: `look38`, `look45`-`look51`.
- **Old Boro** (`colossus.rs`, `blender/elephant.py`; Jacob, Jan 1, 2027: "take away one of the islands and make a island that is a giant elephant
  with like people and houses on it", "That moves around, obviously"): an elephant 230 m high with the town of Howdah on his back. He took the
  place of the Needles, an isle of rock pillars. He isn't in `ISLES`: he walks round `WAY` in the West Sea at 8 m/s, never stopping unless the
  bell on his head's rung. Heave to (or swim) within `SEES` of him for a few seconds and he comes over, and his trunk lifts you to the look-out on his
  head; asked there, he puts you down by your ship, or at the nearest pier. Since only still things can be solid, what's solid of him stands at
  `STAGE`, 3 km up, and the captain's taken there while the engine walks them (`come_in`, `system`, which has to stay the last thing each
  frame). So while somebody's on him their `Transform` between frames is at the stage: ask `colossus::captain`. His people are `Local`s of isle 35
  with a height (`rides`). Anything new out in the West Sea has to keep 300 m clear of his `WAY`. Quest: `walks`; he has a seal for `seals`.
  Shots: `boro_sea`, `boro_trunk`, `boro_square` and so on. What he wears (rug, brow cloth and jewel, chains, vines: parts `finery`, `hoop`) is
  laid off his own skin in `elephant.py`, and takes ten minutes to make; the temple, gates, stream and gilt beasts are `grand` ("I want more design in
  the elephant and the tech ship").
- **The North Sea** (Jacob, Jan 1, 2027: "work on the next sea", "Make the same amount of islands as the rest of them, too"): Frostbite (`frost.rs`, isle
  52, his own drawing in `art/`) and sixteen isles round it (`north.rs`, 53 to 68; furnished through `west.rs` like the West Sea's). They're all to
  look like one sea, each its own way ("around the same kind of design but different besides the tech ship"): snow, timber, steep roofs, lamplight.
  Ten have nothing of the Meridian's on them; six have a thing or two (`gear`: "a little bit tech on some of the islands, but don't overdo them").
  Ice there is `Surface::Plaster`. Models: `blender/frost.py`, built by `desert.py`. The Frostkin (werebears): `blender/bearfolk.py`, then `low.py
  bears`; a laptop's have solid-furred heads (`bearfolk.py --chunky`). The iron-bowed ferries between Frostbite's docks are `icebreaker.glb`.
  Quests: `lights`, `calf`, `wick`, `rune`. Shots: `fr_dock`... , `look53`-`look68`, `bears1`. Keep isles within 32,768 m of the world's middle: past
  that a walker sticks on joints (three were moved for it).
- **The ice out on the North Sea** (`ice.rs`, `blender/bergs.py`; Jacob, Jan 2, 2027: "Go ahead and add more ice in that ocean"): pack in fields with
  leads through it, and bergs, worked out from the place alone (`bergs`, `floes`). Bergs are solid and a ship steers round them (`under`, `holds` in
  `sail.rs`); a hull shoulders small ice aside. Kept clear of isles, piers and the Meridian (`open`). The floes close in about each isle are
  `north::floes`. Shots: `ice0`-`ice3`.
- **Temples in every sea** (`temples.rs`, `blender/temples.py`; "I want to add temples in the under the water in all the seas", "Make them all a little
  different. Kind of compared to the islands around it"): 17 now: the East's five, and four in each other sea, each lying off the isle it's after
  (`BESIDE`), somewhere else each game. A new one needs a way in from +y that's straight and clear at 1.4 m up. Shots by design name (`lion`, `forge`).
- **The Meridian** (`meridian.rs`, `blender/meridian.py`; "Make one of the islands like a super tech island, and it's the only way you can get. Into the
  middle of the calm belt", "make the tech island a movable ship, but like so big it's basically an island"): a ship 520 m long with a town on her.
  An ordinary ship's thrown back from the Wild Water (`barred`); heave to there and the Meridian backs up to you, and you sail in through her
  stern. Her captain takes you to any of `STOPS`, one of them the Wild Water's middle. She isn't in `ISLES`; like Old Boro's, what's solid of her
  stands at a `STAGE`, and her `system` comes last. `pieces` is where every model of her goes; `about` moves the trams, flyers and drones. Quest:
  `crossing`. Shots: `mer_air`, `mer_up`, `mer_deck`, `mer_bay` and so on.
- **Never take away or reorder a `Kind`** (`isles.rs`): its number seeds the land's shape. `Kind::Gone` is where the Needles was.
- **Models that stand about, from Blender** (`blender/desert.py` -> `desert.glb`, `desert_low.glb`; `props.rs`): statues, columns, a carved door,
  a dome, rock, camels, cactus, market goods. `Place::prop(name, foot, turn, size, colour)` puts one anywhere, on any isle: stone takes the
  colour given, the rest keeps its own. One again: `python3 blender/desert.py lion --join`. They go on the card only when an isle that has
  some is come to.
- `Who::Local` is a `u16`: there are more than 256 townspeople.
- `blender/low.py` takes away a shirt's hidden lining before thinning it (`unlined`), or it comes through the cloth. The people's models
  face inward: the game draws both sides.
- **The sea is flat** (`place.rs`: `round: 0.0`): the engine bends it from the middle of the map, which laid it 7 m too low in the South Sea.
- **Old Shellback swims** (Jacob, Dec 29, 2026: "make that move around so you can find it in different spots"): `roam.rs`. It goes to and fro along
  `WAY` at 9 m/s, everything on it with it, and lies still while it's the isle you're nearest, or you or your ship are within 900 m. An isle's
  middle is `Isle::at()`, never `home`: don't keep a copy of one. The ferry and the chart table can't take you there, and the chart shows only
  where it was last seen. A new isle, or anything else out at sea, has to keep clear of `WAY` (there's a test).
- **How the sea's laid out** (Jacob, Dec 30, 2026: "spread out the islands ... around the whole east blue. They don't have to be clumped up
  together"): the isles are about 3 to 4 km apart since they grew (below). If one moves, look again at the turtle's `WAY` (`roam.rs`), the temples' `WHERE`, `EDGE`
  (`sail.rs`) and `CHART` (`hud.rs`). `sea 2` in a kept game means it's from since then; a ship left at sea before it goes to a pier.
- **Bones** (`bones.rs`; same day: "a little more detail for any island with bones on it"): Ribhaven's skeleton and the skull on Cutlass Cay. Bone
  is `Surface::Snow` on those two isles, with a picture of its own.
- **The beasts** (`beasts.rs`, `blender/beasts.py`; same day): megalodon, kraken, sea snake, giant crab, most of them in the Calm Belt, a few in
  the Wild Water, seldom elsewhere. They go only for a ship under sail. No two alike: colours, size, and what grows on them come from `look`
  (the parts whose materials are called `some_...` are had or not). Joints are moved in code from `data/beasts.txt`; a beast's name for a
  joint is what ties the two together. At no hull left (`Ship.hurt`) you wash up at the nearest pier with her mended. There's no way
  to fight back yet.
- **Fish, sharks and fishing** (Jacob, Dec 29, 2026: "regular sharks and the smaller fish and stuff like that", "go fishing too"): `fish.rs`;
  models from `blender/fish.py` (`catch.glb`; `fish.glb` is the fish folk's). For every trade, from a pier, a shore or a deck at anchor.
  `KINDS` are the fish, `WATERS` how common each is by each isle (a new isle needs a line there and somebody in `BUYERS`), `Line` is how a
  cast is going, `Story.creel` what's been caught (saved as `creel`). Shoals keep to the pier's shallows, or round the ship out at sea.
  Sharks are only animals: they stay where it's over 4.5 m deep, swim alongside ships, and have a go at a swimmer a long way out (it costs
  strength, no more), never by a pier or a beach; a musician they leave alone. The monsters are somewhere else.
- **The sunken temples** (Jacob, Dec 29, 2026: "Go ahead and make a few temples that are under the water", "In random spots."): `temples.rs`;
  models, what's solid of them and `data/temples.txt` from `blender/temples.py` (`--quick` for looking; `look_temple.py` makes a picture). Five,
  in `DESIGNS`: the Drowned Choir, the Stepped House, the Angler's Mouth, the Long Nave, Four Hands. `sites` puts three in the East Sea, one in
  the Calm Belt and one in the Wild Water from a number that's new for every new game and kept in the save (`temples`); an old save gets one.
  `room` keeps them clear of isles, piers, the Wall and all of Old Shellback's way (`roam::WAY`, never where he is just now: that would move
  them). A new isle must be well clear of the temples too, and as each place is tried in turn, adding one can move temples in games already
  begun. `OVER` is the water over their tops,
  more than any hull draws. What's found is a flag (`temple_...`), once each.
- **Diving** (same work): C or Ctrl down, Space up, W the way you look; every trade; 50 seconds of breath (`play.rs`: `BREATH`). Out of breath
  you wake ashore, or aboard if your ship's at anchor by you. `murk` and `clear` are how it looks from under, set after `weather.rs` each frame,
  so there's nothing to put back. `clear` is called on the way out of `sea::water`, never from `seen`, which `sunk` itself needs.
- **The workbench** (the owner, Dec 28, 2026: only the shipwright can work on them): `bench.rs` has where each isle's stands, what lies about
  to be gathered and what each hull takes; models from `blender/bench.py`. Bess Oakum's yard is still every trade's way to a ship. A new isle
  needs a bench and piles there.
- **Quests** are in `story.rs`, what's said in `data/talk.txt`, things to find in `THINGS`. A new isle needs a letter from Captain Marrow
  (`BOTTLES`). `save.rs` keeps the game; a change to flags or quest names must still read old saves.
- **Ships and boats are all from Blender** (the owner, Dec 29, 2026): `blender/ship.py` (the captain's hulls, also used for traders and the
  Government's fleet), `blender/boats.py` (smacks and dories). `craft.rs` paints the ones that aren't the captain's. The galleon bakes for
  about ten minutes; `--quick` is for looking. The wrecks are still the engine's.
- **Bigger isles** (Jacob, Dec 30, 2026: "make the Islands bigger, because the world is lifesize and on par with the size of earth"): 28 isles
  keep their first part (town, pier, forts: same places, `size` and `points` are still only that) and have open country north of it, 1 to
  1.7 km in all. `Isle::wild()` says how big, `behind`, `lakes` and `relief` shape it, `span`, `mid`, `south` and `within` are the whole isle's.
  Not grown: Lantern Ring, High Concord, Bellspire, Old Shellback, Sky Peak, Drumreef, Flotsam. Everything out at sea is twice as far apart
  as before (`SEAS`, `EDGE`, `WAY`, `WHERE`, the belts in `weather.rs`): the made part of the world is about 23 by 43 km.
- **What's in the country** (`wilds.rs`): roads, hamlets, a watchtower and a ruin on each. `wilds_sites.rs` is made, not written by hand: if an
  isle's shape changes, run `DRIFTWOOD_LOW=1 cargo test --release wild_sites -- --ignored --nocapture`, then bake its ground again.
- **Far from the middle of the map numbers get coarse** (32-bit): the laptop's sea is a 34 km sheet that goes along with the captain
  (`sea.rs`), stairs have a step assist (`play.rs`: `held`), and pictures from high up need a camera whose `near` is large, or the depth's
  too coarse and the sea seems metres off (`DRIFTWOOD_FAR=1` sets it, and draws trees far away; shots `air0` to `air34`, `airtemple`).
- **Memory**: isles far off are only a skyline, without small triangles (`place.rs`: `coarse`). The laptop version takes 2 to 2.8 GB.
- **Everything's look is from Blender** (Jacob, Dec 30, 2026: "put everything in the blender and make it look better"):
  - `blender/surfaces.py` models what walls, roofs, doors, rock, straw and leaves are made of, piece by piece, and keeps it as pictures in
    `game/data/surfaces/`: `<Surface>.jpg` and `_n.jpg` (bumps) for a strong card, `_low.jpg` (light painted in) for a laptop. They average to
    the colours in `MEAN`, which every isle's own colours (`tinted`) are reckoned from: keep those. Gold, glass, flowers, banners and awnings
    are still the engine's. One surface again: `python3 blender/surfaces.py Stone`.
  - `blender/trees.py` makes `trees.glb` and the sprays and bark it's drawn with (`--shapes` for only the shapes): three broad trees, a pine,
    three palms, a bush, each for close by on a strong card (`near`), close by on a laptop (`low`) and far off (`far`). `place.rs`: `trees`.
  - Underfoot on a laptop, `surfaces/Close.jpg` (grass, earth, rock) lies over the painted ground. That needs the engine's branch
    `jacob/close-ground` (pull request 3, on top of 2): without it the game builds, but the ground is soft close up.
