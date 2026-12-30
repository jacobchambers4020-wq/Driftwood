# Four starter islands — canonical design handoff

This is the **design specification**, not proof that every island is playable. Claude should use this alongside `CLAUDE.md` and inspect `browser/index.html` to distinguish implemented mechanics from planned content. Preserve existing code and art.

## World and starting choices
An Earth-like globe contains East, West, North and South Seas. A gigantic mountain barrier separates major regions; four exceptional waterfall passages cross it. A dangerous calm belt prevents normal sailing. Each sea has one distinct starter island. Players choose a starter region and one of four roles: craftsman, musician, fighter or marksman/archer. A player may begin without a boat. Crew availability is randomized and can be zero.

## 1. Driftwood Isle — East Sea
- Larger mountainous island, settlement, mountain bandits and tall Marine base.
- Busy harbor with a merchant ship and three to four smaller fishing boats.
- Hidden cave behind the mountains opens into a tiny Fishman town.
- Ancient temple is partly submerged underwater; add puzzles, secrets and musician-accessible doors.
- Starting boat may be bought, earned, stolen or avoided by stowing away; consequences should matter.

## 2. Doom Island — West Sea
- Large desert island ruled by an oppressive king from a castle near the human village.
- Separate half-giant village on the opposite side; half-giants suffer under royal rule.
- Desert raiders and criminals in the wilderness.
- Smaller Marine base: Marines serve as local peacekeepers.
- Build meaningful village, castle, desert and faction interactions rather than a purely decorative scene.

## 3. Frostbite Island — North Sea
- Snow-covered, ice-choked island with three inhabited villages, **each with its own dock**.
- Mountain village belongs to werebears; its houses step down the mountain toward the dock.
- Two other villages need fully designed homes and settlements.
- Heavy sea ice surrounds the island; iron-bottom boats can break through ice.
- Include icy travel hazards and distinct werebear NPCs.

## 4. Sky Peak Island — South Sea
- Cluster of giant mountain peaks rising directly out of the ocean, with bridges connecting major high peaks.
- Tallest central mountain holds the capital castle; avian/bird-people rule the mountain islands, with humans also present.
- Each village has dock access and conveyor transport up and down the mountains.
- Trading village includes a Marine outpost. Lower mountain caves are separate from the high bridges.
- Underwater secret dungeon lies beneath the capital building.
- Nearby small volcano provides a route to a floating island with an avian monk temple.
- Earlier design iterations requested three additional similarly tall bridged peaks and two shorter peaks; final peak count/layout should be checked against approved concept art rather than assumed.

## Shared gameplay systems
- Roles complement one another; recruit crewmates to fill skill gaps, with some islands having none.
- Player name and reputation affect the world. Marines are a joinable faction.
- Buy, earn or steal boats; stow away aboard another vessel, possibly get thrown overboard.
- Swimming, survival, death and respawn at island save points.
- Giant sea creatures and dangerous ocean zones; weapon mastery turns initially weak weapons into strong ones.
- Soul drinks grant powers but remove the ability to swim; information scrolls explain drinks.
- Hidden temples and puzzles, including doors requiring a musician.
- Visual direction: detailed and less blocky while remaining performant on low-end Linux and iPhone browsers.

## Implementation checklist for Claude
1. Inspect current `browser/index.html` and existing assets to identify what is already playable on each island. Do not overwrite working systems.
2. Implement a starter-island selection flow and four distinct explorable scenes or world areas, with appropriate spawn points.
3. Populate each with its specific geography, villages, docks, factions and landmarks. Prefer small playable increments over placeholder claims.
4. Wire travel, boats, crew, NPCs, save points and role-specific interactions incrementally.
5. Test all four island entries and travel routes on desktop and iPhone touch controls; report what works and what is still missing.
6. Keep concept art separate from gameplay screenshots. Flag any newly written Rust for owner/collaborator review.

**Status:** This file transfers the requested island designs to GitHub. It does **not** mean all three additional islands have been implemented or play-tested.
