//! The islands of this part of the East Sea, and the Great Wall that divides the world: where each one is, its shape, its
//! level building plots and its roads. Everything in an `Isle` is measured from its own middle (metres; +x east, +y north).

use crate::land::{fbm, noise, smooth};
use glam::{Vec2, Vec3};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Driftwood,
    /// Low dunes and one knoll with a lighthouse.
    Gullrest,
    /// A live volcano, black sand.
    Cinder,
    /// A ring of sand round a lagoon.
    Lantern,
    /// Steep green hills under trees, an old temple.
    Greenmantle,
    /// The Great Wall, with the World Government's citadel on it and its harbour at the foot.
    Concord,
    /// The biggest port in the East Sea: a town on a harbour, a hill over it.
    Halcyon,
    /// Rolling farmland: windmills, fields, hedges.
    Downs,
    /// Black teeth of rock where ships end up, and the people who live in them.
    Sawtooth,
    /// A mangrove swamp: mud, creeks, a village on legs.
    Tangle,
    /// A bowl of cliffs round a turquoise cove, and the fish folk's houses in it.
    Hollow,
    /// Three pillars of rock with bridges between their tops.
    Bells,
    /// Flat, pale and cut into salt pans.
    Brine,
    /// Dunes, and the bones of something enormous.
    Ribs,
    /// Red cliffs, an old fort and a great stone skull: pirates.
    Cutlass,
    /// A turtle's shell as big as a hill.
    Shellback,
    /// Garden terraces in blossom.
    Petal,
    /// Giant mushrooms.
    Caps,
    /// Eight mountains straight up out of the sea, and the bird folk's castle on the highest.
    Peaks,
    /// Two high rocks with a bridge between, and kites over them.
    Kites,
    /// Trees with a town up in them.
    Nests,
    /// A quarry cut down in steps to a lake.
    Copper,
    /// Three cays about a lagoon.
    Drums,
    /// Soft hills, and dandelion clocks as big as houses.
    Thistle,
    /// Black columns and lightning rods.
    Thunder,
    /// Three peaks and an organ.
    Spires,
    /// Dunes, and glass blown out of them.
    Glass,
    /// White terraces of hot pools.
    Steam,
    /// Giant cane round a pond.
    Cane,
    /// A fallen stone bird.
    Statue,
    /// Honeycomb.
    Honey,
    /// One wide rock, and balloons.
    Loft,
    /// Always autumn.
    Autumn,
    /// A market in a broken bowl of rock.
    Magpie,
    /// No land at all: broken ships, lashed together.
    Wrecks,
    /// The desert kingdom: a castle on a ridge, a quarry, an oasis, red canyons.
    Doom,
    /// Two great dunes and a caravan town (the rest of these are round Doom Island, in `west.rs`).
    Humps,
    /// A table of red rock with a town cut in it.
    Mesa,
    /// (an isle there isn't any more: every kind's number shapes its land, so its place is kept; the Meridian's colours go by it)
    Gone,
    /// A stone beast half out of the sand.
    Paw,
    /// Date palms and water channels.
    Grove,
    /// Blue domes over a white port.
    Azure,
    /// Half-giants in their own pots.
    Pots,
    /// A road of kings to a stepped tomb.
    Kings,
    /// A stadium as big as an isle (`arena.rs`).
    Arena,
    /// A city up to its roofs in sand (the rest of these are in `sands.rs`).
    Sunk,
    /// A salt flat, and ships on wheels.
    Salt,
    /// A gold mine.
    Gild,
    /// A wood of cactus with people in it.
    Spikes,
    /// Black sand round a mirror of black glass.
    Night,
    /// A gorge with houses hung on its walls.
    Split,
    /// A sundial as big as a square.
    Noon,
    /// Where cloth is dyed.
    Dyes,
    // ---- The North Sea's (`frost.rs`, `north.rs`) ----
    /// Three werebear villages in the floes.
    Frost,
    /// A long hall and its fire.
    Hearth,
    /// Spires of blue ice.
    Glimmer,
    /// Mammoths.
    Tusk,
    /// Hot pools and a geyser.
    Kettle,
    /// Ships caught in the ice.
    Wake,
    /// Houses up in three great firs, and lanterns.
    Lamps,
    /// An observatory.
    Aurora,
    /// A forge under a smoking mountain.
    Anvil,
    /// A frozen lake.
    Skate,
    /// Snow-houses.
    Rime,
    /// A frozen waterfall.
    Falls,
    /// Candles as tall as towers.
    Tallow,
    /// A garden under glass.
    Globe,
    /// A gorge with a fort in it.
    Fjord,
    /// A toboggan run.
    Sledge,
    /// Standing stones.
    Stones,
}

pub struct Isle {
    pub name: &'static str,
    pub kind: Kind,
    /// Its middle in the world (see `at`: one of them swims).
    pub home: Vec2,
    /// How far across its square of ground is, and how many points it has each way.
    pub size: f32,
    pub points: usize,
    /// Level ground to build on: middle, radius, height.
    pub plots: &'static [(Vec2, f32, f32)],
    /// Lines of points (x, y, height).
    pub roads: &'static [&'static [Vec3]],
    /// Where its pier begins (somewhere inland of it), which way it runs, and how long it is.
    pub pier: (Vec2, Vec2, f32),
    /// Names on its map.
    pub places: &'static [(&'static str, Vec2)],
}

const fn v2(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}
const fn v3(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// How high the Great Wall's top is where the citadel stands, and how far from its middle its edge is there.
pub const TOP: f32 = 620.0;
pub const LIP: f32 = 420.0;
/// How far out from its edge its foot is.
pub const FOOT: f32 = 140.0;
/// How high the terrace under the citadel is, and where its stair comes down to the square (from its middle, x).
pub const TERRACE: f32 = 40.0;
pub const STAIR: (f32, f32) = (-98.0, -178.0);
/// The height of the quay at its foot.
pub const QUAY: f32 = 3.2;

/// Where the citadel's middle is in the world.
pub const CONCORD: Vec2 = v2(10400.0, 200.0);

const SOUTH: Vec2 = v2(0.0, -1.0);

pub static ISLES: [Isle; 69] = [
    Isle {
        name: "Driftwood Isle", kind: Kind::Driftwood, home: v2(0.0, 0.0), size: 440.0, points: 294,
        plots: &[(v2(0.0, -92.0), 33.0, 2.8), (v2(-84.0, -8.0), 38.0, 8.0), (v2(0.0, 62.0), 8.0, 17.0)],
        roads: &[
            &[v3(0.0, -140.0, 1.7), v3(0.0, -122.0, 2.6), v3(0.0, -92.0, 2.8), v3(3.0, -58.0, 3.2)],
            &[v3(3.0, -58.0, 3.2), v3(-30.0, -54.0, 5.0), v3(-62.0, -50.0, 7.4), v3(-84.0, -44.0, 8.0)],
            &[v3(3.0, -58.0, 3.2), v3(14.0, -24.0, 6.0), v3(4.0, 10.0, 9.5), v3(-6.0, 38.0, 14.0), v3(0.0, 62.0, 17.0), v3(4.0, 92.0, 12.0)],
        ],
        pier: (v2(0.0, -110.0), SOUTH, 62.0),
        places: &[("Harbour", v2(0.0, -150.0)), ("Village", v2(0.0, -92.0)), ("Marine Fort", v2(-84.0, -8.0)), ("Red Pass", v2(0.0, 62.0)), ("The Wreck", v2(128.0, -46.0))],
    },
    Isle {
        name: "Gullrest", kind: Kind::Gullrest, home: v2(2160.0, -2880.0), size: 320.0, points: 161,
        plots: &[(v2(0.0, -48.0), 27.0, 2.8), (v2(10.0, 54.0), 11.0, 17.0)],
        roads: &[&[v3(0.0, -96.0, 1.7), v3(0.0, -78.0, 2.5), v3(0.0, -48.0, 2.8), v3(-6.0, -8.0, 4.6), v3(14.0, 22.0, 10.0), v3(10.0, 46.0, 17.0)]],
        pier: (v2(0.0, -70.0), SOUTH, 40.0),
        places: &[("Gullrest", v2(0.0, -48.0)), ("The Old Light", v2(10.0, 54.0))],
    },
    Isle {
        name: "Cinder Isle", kind: Kind::Cinder, home: v2(2140.0, 3140.0), size: 760.0, points: 254,
        plots: &[(v2(0.0, -238.0), 25.0, 3.4)],
        // (once round the mountain and a little more, to the kettle's rim)
        roads: &[&[v3(0.0, -300.0, 1.7), v3(0.0, -272.0, 2.6), v3(0.0, -238.0, 3.4), v3(44.3, -200.7, 13.0), v3(98.8, -187.0, 19.1), v3(142.7, -136.7, 25.1), v3(171.7, -81.1, 31.1), v3(183.7, -23.3, 37.2), v3(178.4, 31.9, 43.2), v3(157.6, 79.7, 49.3), v3(124.6, 116.0, 55.3), v3(84.0, 138.0, 61.4), v3(41.1, 144.5, 67.5), v3(1.2, 136.2, 73.5), v3(-31.1, 115.8, 79.6), v3(-52.5, 87.2, 85.6), v3(-61.5, 55.1, 91.7), v3(-58.2, 24.2, 97.7), v3(-44.7, -1.3, 103.8), v3(-24.2, -18.4, 109.8), v3(-0.9, -25.6, 115.8), v3(21.4, -23.5, 121.9), v3(38.4, -12.0, 127.9), v3(49.9, 1.2, 134.0)]],
        pier: (v2(0.0, -268.0), SOUTH, 44.0),
        places: &[("Ashmouth", v2(0.0, -238.0)), ("The Kettle", v2(20.0, 30.0)), ("Glass Mine", v2(-74.0, -214.0))],
    },
    Isle {
        name: "Lantern Ring", kind: Kind::Lantern, home: v2(-2720.0, -1500.0), size: 480.0, points: 161,
        plots: &[(v2(0.0, -150.0), 16.0, 2.5)],
        roads: &[&[v3(0.0, -182.0, 1.7), v3(0.0, -150.0, 2.5), v3(0.0, -128.0, 1.9)]],
        pier: (v2(0.0, -160.0), SOUTH, 40.0),
        places: &[("Lantern Walk", v2(0.0, -40.0)), ("The Lagoon", v2(40.0, 60.0)), ("Tide Gate", v2(118.0, -118.0))],
    },
    Isle {
        name: "Greenmantle", kind: Kind::Greenmantle, home: v2(4860.0, 440.0), size: 700.0, points: 234,
        plots: &[(v2(0.0, -205.0), 31.0, 3.0), (v2(-30.0, 104.0), 36.0, 54.0), (v2(124.0, 22.0), 9.0, 74.0)],
        roads: &[
            &[v3(0.0, -268.0, 1.7), v3(0.0, -240.0, 2.6), v3(0.0, -205.0, 3.0), v3(22.0, -152.0, 9.0), v3(62.0, -92.0, 24.0), v3(26.0, -22.0, 38.0), v3(-30.0, 40.0, 50.0), v3(-30.0, 104.0, 54.0)],
            &[v3(26.0, -22.0, 38.0), v3(76.0, -14.0, 54.0), v3(124.0, 22.0, 74.0)],
        ],
        pier: (v2(0.0, -236.0), SOUTH, 42.0),
        places: &[("Mossport", v2(0.0, -205.0)), ("The Drowned King's Temple", v2(-30.0, 104.0)), ("Sailor's Lookout", v2(124.0, 22.0))],
    },
    Isle {
        name: "High Concord", kind: Kind::Concord, home: CONCORD, size: 1400.0, points: 281,
        plots: &[],
        roads: &[&[v3(-650.0, 0.0, 1.9), v3(-590.0, 0.0, QUAY), v3(-566.0, 0.0, QUAY)], &[v3(-412.0, 0.0, TOP), v3(-60.0, 0.0, TOP)]],
        pier: (v2(-600.0, 0.0), v2(-1.0, 0.0), 78.0),
        places: &[("Concord Quay", v2(-610.0, 40.0)), ("The Climb", v2(-490.0, -40.0)), ("The Great Square", v2(-255.0, 0.0)), ("High Concord", v2(130.0, 0.0))],
    },
    Isle {
        name: "Port Halcyon", kind: Kind::Halcyon, home: v2(-2580.0, 3060.0), size: 680.0, points: 227,
        plots: &[(v2(0.0, -150.0), 80.0, 3.6), (v2(0.0, 62.0), 50.0, 25.0), (v2(128.0, -196.0), 18.0, 3.6)],
        roads: &[&[v3(0.0, -216.0, 3.4), v3(0.0, -200.0, 3.6), v3(0.0, -150.0, 3.6), v3(0.0, -76.0, 4.2), v3(-42.0, -46.0, 11.0), v3(-10.0, -8.0, 20.0), v3(0.0, 24.0, 25.0)], &[v3(76.0, -178.0, 3.6), v3(128.0, -196.0, 3.6)]],
        pier: (v2(0.0, -205.0), SOUTH, 60.0),
        places: &[("The Docks", v2(0.0, -262.0)), ("Clock Square", v2(0.0, -150.0)), ("The Exchange", v2(0.0, 62.0)), ("The Great Light", v2(128.0, -196.0))],
    },
    Isle {
        name: "Millers' Down", kind: Kind::Downs, home: v2(5880.0, -3140.0), size: 680.0, points: 227,
        plots: &[(v2(0.0, -186.0), 29.0, 3.4), (v2(-104.0, 20.0), 9.0, 33.0), (v2(26.0, 96.0), 9.0, 41.0), (v2(132.0, 44.0), 9.0, 30.0), (v2(-60.0, -84.0), 14.0, 15.0)],
        roads: &[&[v3(0.0, -262.0, 1.7), v3(0.0, -232.0, 2.8), v3(0.0, -186.0, 3.4), v3(6.0, -130.0, 8.0), v3(-6.0, -60.0, 17.0), v3(20.0, 10.0, 29.0), v3(24.0, 84.0, 41.0)], &[v3(-6.0, -60.0, 17.0), v3(-60.0, -84.0, 15.0)], &[v3(20.0, 10.0, 29.0), v3(-60.0, 14.0, 31.0), v3(-94.0, 18.0, 33.0)]],
        pier: (v2(0.0, -230.0), SOUTH, 40.0),
        places: &[("Down End", v2(0.0, -186.0)), ("Three Sisters", v2(20.0, 60.0)), ("Barley Farm", v2(-60.0, -84.0))],
    },
    Isle {
        name: "Sawtooth", kind: Kind::Sawtooth, home: v2(-1200.0, -5340.0), size: 560.0, points: 187,
        plots: &[(v2(0.0, -96.0), 24.0, 3.2), (v2(-14.0, 30.0), 10.0, 36.0)],
        roads: &[&[v3(0.0, -150.0, 1.7), v3(0.0, -128.0, 2.7), v3(0.0, -96.0, 3.2), v3(32.0, -64.0, 9.0), v3(46.0, -20.0, 20.0), v3(14.0, 6.0, 30.0), v3(-14.0, 30.0, 36.0)]],
        pier: (v2(0.0, -124.0), SOUTH, 40.0),
        places: &[("Keelhaul", v2(0.0, -96.0)), ("The Teeth", v2(130.0, 60.0)), ("Last Anchor", v2(-14.0, 30.0))],
    },
    Isle {
        name: "Tanglefoot", kind: Kind::Tangle, home: v2(4400.0, 6100.0), size: 600.0, points: 201,
        plots: &[(v2(0.0, -168.0), 17.0, 2.3)],
        roads: &[&[v3(0.0, -222.0, 1.5), v3(0.0, -198.0, 2.1), v3(0.0, -168.0, 2.3), v3(0.0, -146.0, 1.9)]],
        pier: (v2(0.0, -196.0), SOUTH, 40.0),
        places: &[("Mudlark Landing", v2(0.0, -168.0)), ("The Stilts", v2(0.0, -70.0)), ("Heron Pool", v2(0.0, 20.0))],
    },
    Isle {
        name: "Pearl Hollow", kind: Kind::Hollow, home: v2(-6060.0, 2500.0), size: 540.0, points: 217,
        plots: &[(v2(0.0, -112.0), 30.0, 3.2), (v2(-86.0, 38.0), 17.0, 13.0), (v2(0.0, 106.0), 20.0, 24.0), (v2(85.0, 45.0), 17.0, 14.0)],
        roads: &[
            &[v3(0.0, -204.0, 1.7), v3(0.0, -176.0, 2.7), v3(0.0, -112.0, 3.2), v3(-44.0, -78.0, 3.6), v3(-76.0, -30.0, 5.6), v3(-86.0, 38.0, 13.0), v3(-56.0, 86.0, 19.0), v3(0.0, 106.0, 24.0)],
            &[v3(0.0, 106.0, 24.0), v3(54.0, 88.0, 19.0), v3(85.0, 45.0, 14.0)],
        ],
        pier: (v2(0.0, -172.0), SOUTH, 40.0),
        places: &[("Shell Row", v2(0.0, -112.0)), ("The Moot", v2(0.0, 34.0)), ("High Ledge", v2(0.0, 106.0))],
    },
    Isle {
        name: "Bellspire", kind: Kind::Bells, home: v2(4460.0, -6000.0), size: 580.0, points: 241,
        plots: &[(v2(0.0, -130.0), 26.0, 3.2), (v2(0.0, -36.0), 40.0, 34.0), (v2(-104.0, 66.0), 32.0, 46.0), (v2(78.0, 104.0), 36.0, 58.0)],
        roads: &[&[v3(0.0, -196.0, 1.7), v3(0.0, -168.0, 2.7), v3(0.0, -130.0, 3.2), v3(36.0, -112.0, 5.0), v3(64.0, -82.0, 12.0), v3(72.0, -40.0, 20.0), v3(56.0, 2.0, 28.0), v3(28.0, 6.0, 33.0), v3(12.0, -18.0, 34.0)]],
        pier: (v2(0.0, -164.0), SOUTH, 40.0),
        places: &[("Clapper Landing", v2(0.0, -130.0)), ("Bellspire", v2(0.0, -36.0)), ("The Foundry", v2(-104.0, 66.0)), ("The Great Bell", v2(78.0, 104.0))],
    },
    Isle {
        name: "Brinefield", kind: Kind::Brine, home: v2(-5560.0, 5700.0), size: 640.0, points: 257,
        plots: &[(v2(0.0, -166.0), 30.0, 3.0), (v2(0.0, 156.0), 24.0, 18.0)],
        roads: &[&[v3(0.0, -250.0, 1.7), v3(0.0, -216.0, 2.6), v3(0.0, -166.0, 3.0), v3(0.0, -80.0, 2.9), v3(0.0, 78.0, 5.2), v3(0.0, 100.0, 7.0), v3(0.0, 138.0, 18.0)]],
        pier: (v2(0.0, -212.0), SOUTH, 40.0),
        places: &[("Rakers' End", v2(0.0, -166.0)), ("The Pans", v2(80.0, 6.0)), ("The White Hall", v2(0.0, 156.0))],
    },
    Isle {
        name: "Ribhaven", kind: Kind::Ribs, home: v2(-6060.0, -4960.0), size: 580.0, points: 217,
        plots: &[(v2(0.0, -150.0), 14.0, 3.0), (v2(-4.0, 142.0), 26.0, 9.0)],
        roads: &[&[v3(0.0, -228.0, 1.7), v3(0.0, -196.0, 2.7), v3(0.0, -150.0, 3.0), v3(9.0, -100.0, 4.0), v3(12.0, -50.0, 5.5), v3(8.0, 0.0, 6.5), v3(0.0, 50.0, 7.5), v3(-4.0, 92.0, 8.5), v3(-4.0, 130.0, 9.0)]],
        pier: (v2(0.0, -192.0), SOUTH, 40.0),
        places: &[("Tail End", v2(0.0, -170.0)), ("Marrow Street", v2(12.0, -40.0)), ("The Jaws", v2(-4.0, 142.0))],
    },
    Isle {
        name: "Cutlass Cay", kind: Kind::Cutlass, home: v2(-6120.0, -1520.0), size: 580.0, points: 233,
        plots: &[(v2(0.0, -128.0), 30.0, 3.2), (v2(0.0, 84.0), 40.0, 26.0)],
        roads: &[&[v3(0.0, -224.0, 1.7), v3(0.0, -192.0, 2.7), v3(0.0, -128.0, 3.2), v3(38.0, -92.0, 7.0), v3(66.0, -50.0, 14.0), v3(54.0, -6.0, 20.0), v3(20.0, 14.0, 24.0), v3(0.0, 46.0, 26.0)]],
        pier: (v2(0.0, -188.0), SOUTH, 40.0),
        places: &[("Cutlass Cay", v2(0.0, -150.0)), ("Black Flag Fort", v2(0.0, 84.0)), ("The Grin", v2(0.0, 156.0))],
    },
    Isle {
        name: "Old Shellback", kind: Kind::Shellback, home: v2(-6560.0, 4360.0), size: 680.0, points: 273,
        plots: &[(v2(0.0, -200.0), 26.0, 3.2), (v2(0.0, 24.0), 13.0, 59.0)],
        roads: &[&[v3(0.0, -262.0, 1.7), v3(0.0, -234.0, 2.7), v3(0.0, -200.0, 3.2), v3(46.0, -172.0, 6.0), v3(86.0, -128.0, 15.0), v3(116.0, -70.0, 27.0), v3(110.0, 0.0, 40.0), v3(72.0, 52.0, 50.0), v3(28.0, 52.0, 58.2), v3(10.0, 37.0, 59.0), v3(0.0, 26.0, 59.0)]],
        pier: (v2(0.0, -230.0), SOUTH, 40.0),
        places: &[("Under-Rim", v2(0.0, -200.0)), ("The Lantern Shell", v2(0.0, 24.0)), ("Its Head", v2(219.0, -243.0))],
    },
    Isle {
        name: "Petalmere", kind: Kind::Petal, home: v2(-960.0, 6240.0), size: 640.0, points: 257,
        plots: &[(v2(0.0, -158.0), 28.0, 3.2), (v2(0.0, 84.0), 22.0, 41.0), (crate::more::PONDS[0].0, crate::more::PONDS[0].1, crate::more::PONDS[0].2), (crate::more::PONDS[1].0, crate::more::PONDS[1].1, crate::more::PONDS[1].2), (crate::more::PONDS[2].0, crate::more::PONDS[2].1, crate::more::PONDS[2].2)],
        roads: &[&[v3(0.0, -252.0, 1.7), v3(0.0, -220.0, 2.7), v3(0.0, -158.0, 3.2), v3(8.0, -116.0, 6.0), v3(36.0, -76.0, 14.0), v3(20.0, -34.0, 21.0), v3(-24.0, -14.0, 27.0), v3(-30.0, 28.0, 34.0), v3(0.0, 52.0, 40.0), v3(0.0, 66.0, 41.0)]],
        pier: (v2(0.0, -216.0), SOUTH, 40.0),
        places: &[("Petal Landing", v2(0.0, -158.0)), ("The Six Roofs", v2(0.0, 84.0)), ("Moon Ponds", v2(84.0, -20.0))],
    },
    Isle {
        name: "Capstead", kind: Kind::Caps, home: v2(5980.0, 3300.0), size: 600.0, points: 241,
        plots: &[(v2(0.0, -144.0), 28.0, 3.2), (crate::more::OLD_CAP.0, 26.0, 9.0)],
        roads: &[&[v3(0.0, -238.0, 1.7), v3(0.0, -206.0, 2.7), v3(0.0, -144.0, 3.2), v3(10.0, -96.0, 4.5), v3(26.0, -50.0, 6.5), v3(12.0, -4.0, 8.0), v3(0.0, 40.0, 9.0)]],
        pier: (v2(0.0, -202.0), SOUTH, 40.0),
        places: &[("Capstead", v2(0.0, -144.0)), ("Old Cap", v2(0.0, 62.0)), ("The Shiners", v2(-90.0, 0.0))],
    },
    Isle {
        // (the South Sea's starter island; its shape and everything on it are in sky.rs)
        name: "Sky Peak Island", kind: Kind::Peaks, home: v2(600.0, -20800.0), size: 880.0, points: 341,
        plots: &[(v2(0.0, -140.0), 16.0, 2.8), (v2(-205.0, 82.0), 9.0, 2.6), (v2(-75.0, 140.0), 9.0, 2.6), (v2(-310.0, -16.0), 9.0, 2.6), (v2(245.0, 59.0), 9.0, 2.6), (v2(95.0, 138.0), 9.0, 2.6), (v2(-205.0, -186.0), 9.0, 2.6), (v2(205.0, -190.0), 9.0, 2.6),
            (v2(-205.0, 150.0), 27.0, 74.0), (v2(-75.0, 215.0), 31.0, 84.0), (v2(0.0, 0.0), 55.0, 118.0), (v2(-310.0, 50.0), 27.0, 68.0), (v2(245.0, 130.0), 29.0, 76.0), (v2(95.0, 215.0), 33.0, 82.0), (v2(-205.0, -130.0), 29.0, 26.0), (v2(205.0, -130.0), 33.0, 28.0),
            // (the caves' ledges: nothing's strewn in front of them)
            (v2(-235.9, 209.5), 13.0, 1.5), (v2(-374.2, 39.7), 13.0, 1.5), (v2(129.5, 282.7), 13.0, 1.5), (v2(263.3, -121.2), 13.0, 1.5)],
        roads: &[&[v3(0.0, -158.0, 1.8), v3(0.0, -150.0, 2.6), v3(0.0, -140.0, 2.8)]],
        pier: (v2(0.0, -146.0), SOUTH, 64.0),
        places: &[("Crown Peak", v2(0.0, 0.0)), ("Human Village", v2(-205.0, 150.0)), ("Trading Village", v2(-75.0, 215.0)), ("Forge Peak", v2(-310.0, 50.0)), ("Windwatch", v2(245.0, 130.0)), ("Garden Peak", v2(95.0, 215.0)), ("Harbor Bluff", v2(-205.0, -130.0)), ("Lantern Bluff", v2(205.0, -130.0))],
    },
    Isle {
        name: "Kitewind", kind: Kind::Kites, home: v2(4700.0, -18700.0), size: 600.0, points: 241,
        plots: &[(v2(0.0, -144.0), 28.0, 3.2), (v2(-66.0, -10.0), 10.0, 8.0), (v2(-66.0, 52.0), 23.0, 60.0), (v2(74.0, 78.0), 18.0, 52.0)],
        roads: &[&[v3(0.0, -238.0, 1.7), v3(0.0, -206.0, 2.7), v3(0.0, -144.0, 3.2), v3(-22.0, -88.0, 4.6), v3(-52.0, -44.0, 6.8), v3(-66.0, -18.0, 8.0)]],
        pier: (v2(0.0, -202.0), SOUTH, 40.0),
        places: &[("Kitewind", v2(0.0, -144.0)), ("Kite Hill", v2(-66.0, 52.0)), ("Tether Rock", v2(74.0, 78.0))],
    },
    Isle {
        name: "Nestfall", kind: Kind::Nests, home: v2(-3500.0, -19000.0), size: 620.0, points: 249,
        plots: &[(v2(0.0, -144.0), 28.0, 3.2), (v2(-44.0, -52.0), 8.0, 7.0)],
        roads: &[&[v3(0.0, -238.0, 1.7), v3(0.0, -206.0, 2.7), v3(0.0, -144.0, 3.2), v3(8.0, -92.0, 4.8), v3(12.0, -40.0, 7.0), v3(4.0, 20.0, 9.5)]],
        pier: (v2(0.0, -202.0), SOUTH, 40.0),
        places: &[("Nestfall", v2(0.0, -144.0)), ("The Canopy", v2(0.0, 40.0)), ("The Big Eggs", v2(-44.0, -52.0))],
    },
    Isle {
        name: "Copperstep", kind: Kind::Copper, home: v2(5300.0, -23300.0), size: 600.0, points: 241,
        plots: &[(v2(0.0, -144.0), 28.0, 3.2)],
        roads: &[&[v3(0.0, -238.0, 1.7), v3(0.0, -206.0, 2.7), v3(0.0, -144.0, 3.2), v3(0.0, -104.0, 6.5), v3(0.0, -60.0, 8.0), v3(-3.0, -22.0, 5.0), v3(-6.0, 4.0, 1.9)]],
        pier: (v2(0.0, -202.0), SOUTH, 40.0),
        places: &[("Copperstep", v2(0.0, -144.0)), ("Sun Gate", v2(0.0, -74.0)), ("The Green Lake", v2(0.0, 52.0))],
    },
    Isle {
        name: "Drumreef", kind: Kind::Drums, home: v2(900.0, -25600.0), size: 600.0, points: 241,
        plots: &[(v2(0.0, -144.0), 28.0, 3.2), (v2(-150.0, 84.0), 22.0, 2.6), (v2(150.0, 84.0), 22.0, 2.6), (v2(0.0, 172.0), 20.0, 2.6)],
        roads: &[&[v3(0.0, -238.0, 1.7), v3(0.0, -206.0, 2.7), v3(0.0, -144.0, 3.2)]],
        pier: (v2(0.0, -202.0), SOUTH, 40.0),
        places: &[("Drumreef", v2(0.0, -144.0)), ("The Great Drums", v2(0.0, 34.0)), ("West Cay", v2(-150.0, 84.0)), ("East Cay", v2(150.0, 84.0)), ("Far Cay", v2(0.0, 172.0))],
    },
    Isle {
        name: "Thistledown", kind: Kind::Thistle, home: v2(-3700.0, -23600.0), size: 600.0, points: 241,
        plots: &[(v2(0.0, -144.0), 28.0, 3.2), (v2(20.0, 92.0), 11.0, 21.0), (v2(46.0, -70.0), 12.0, 7.0)],
        roads: &[&[v3(0.0, -238.0, 1.7), v3(0.0, -206.0, 2.7), v3(0.0, -144.0, 3.2), v3(14.0, -96.0, 5.0), v3(22.0, -50.0, 8.0), v3(8.0, 0.0, 12.0), v3(14.0, 50.0, 17.5), v3(20.0, 80.0, 21.0)]],
        pier: (v2(0.0, -202.0), SOUTH, 40.0),
        places: &[("Thistledown", v2(0.0, -144.0)), ("The Spinning Barn", v2(46.0, -70.0)), ("The Great Clock", v2(20.0, 92.0))],
    },
    Isle {
        name: "Thunderhead", kind: Kind::Thunder, home: v2(-7500.0, -21200.0), size: 600.0, points: 241,
        plots: &[(v2(0.0, -144.0), 28.0, 3.2), (v2(-10.0, -2.0), 10.0, 12.0), (v2(-10.0, 70.0), 27.0, 78.0), (v2(100.0, 40.0), 15.0, 58.0)],
        roads: &[&[v3(0.0, -238.0, 1.7), v3(0.0, -206.0, 2.7), v3(0.0, -144.0, 3.2), v3(14.0, -98.0, 5.4), v3(10.0, -52.0, 9.0), v3(-10.0, -10.0, 12.0)]],
        pier: (v2(0.0, -202.0), SOUTH, 40.0),
        places: &[("Thunderhead", v2(0.0, -144.0)), ("The Rods", v2(-10.0, 70.0)), ("Raven Rock", v2(100.0, 40.0))],
    },
    Isle {
        name: "Larkspire", kind: Kind::Spires, home: v2(7000.0, -17100.0), size: 600.0, points: 241,
        plots: &[(v2(0.0, -144.0), 28.0, 3.2), (v2(-10.0, -2.0), 10.0, 9.0), (v2(-10.0, 66.0), 23.0, 72.0), (v2(-118.0, 28.0), 13.0, 56.0), (v2(96.0, 46.0), 15.0, 62.0)],
        roads: &[&[v3(0.0, -238.0, 1.7), v3(0.0, -206.0, 2.7), v3(0.0, -144.0, 3.2), v3(12.0, -96.0, 4.8), v3(8.0, -50.0, 7.0), v3(-10.0, -10.0, 9.0)]],
        pier: (v2(0.0, -202.0), SOUTH, 40.0),
        places: &[("Larkspire", v2(0.0, -144.0)), ("The Organ Loft", v2(-10.0, 66.0)), ("Treble Rock", v2(-118.0, 28.0)), ("Bass Rock", v2(96.0, 46.0))],
    },
    Isle {
        name: "Glasshaven", kind: Kind::Glass, home: v2(8300.0, -20800.0), size: 660.0, points: 257,
        plots: &[(v2(0.0, -144.0), 28.0, 3.2), (v2(0.0, 52.0), 20.0, 13.0)],
        roads: &[&[v3(0.0, -238.0, 1.7), v3(0.0, -206.0, 2.7), v3(0.0, -144.0, 3.2), v3(4.0, -92.0, 5.0), v3(14.0, -40.0, 8.0), v3(4.0, 10.0, 11.5), v3(0.0, 32.0, 13.0)]],
        pier: (v2(0.0, -202.0), SOUTH, 40.0),
        places: &[("Glasshaven", v2(0.0, -144.0)), ("The Great Kiln", v2(0.0, 52.0))],
    },
    Isle {
        name: "Steamstair", kind: Kind::Steam, home: v2(8300.0, -26400.0), size: 780.0, points: 301,
        plots: &[(v2(0.0, -144.0), 28.0, 3.2), (v2(0.0, 66.0), 15.0, 45.0)],
        roads: &[&[v3(0.0, -238.0, 1.7), v3(0.0, -206.0, 2.7), v3(0.0, -144.0, 3.2), v3(4.0, -104.0, 5.0), v3(40.0, -62.0, 11.0), v3(68.0, -8.0, 20.0), v3(58.0, 44.0, 30.0), v3(26.0, 72.0, 41.0), v3(12.0, 68.0, 45.0)]],
        pier: (v2(0.0, -202.0), SOUTH, 40.0),
        places: &[("Steamstair", v2(0.0, -144.0)), ("The Top Pool", v2(-7.0, 74.0))],
    },
    Isle {
        name: "Canebrake", kind: Kind::Cane, home: v2(4700.0, -29600.0), size: 700.0, points: 273,
        plots: &[(v2(0.0, -144.0), 28.0, 3.2)],
        roads: &[&[v3(0.0, -238.0, 1.7), v3(0.0, -206.0, 2.7), v3(0.0, -144.0, 3.2), v3(6.0, -96.0, 4.6), v3(10.0, -48.0, 6.0), v3(0.0, -8.0, 3.4)]],
        pier: (v2(0.0, -202.0), SOUTH, 40.0),
        places: &[("Canebrake", v2(0.0, -144.0)), ("The Teahouse", v2(0.0, 46.0))],
    },
    Isle {
        name: "Stillwing", kind: Kind::Statue, home: v2(400.0, -31600.0), size: 780.0, points: 301,
        plots: &[(v2(0.0, -144.0), 28.0, 3.2), (v2(0.0, 112.0), 30.0, 16.0)],
        roads: &[&[v3(0.0, -238.0, 1.7), v3(0.0, -206.0, 2.7), v3(0.0, -144.0, 3.2), v3(4.0, -92.0, 5.0), v3(4.0, -40.0, 8.0), v3(0.0, 20.0, 11.0), v3(0.0, 78.0, 16.0)]],
        pier: (v2(0.0, -202.0), SOUTH, 40.0),
        places: &[("Stillwing", v2(0.0, -144.0)), ("The Stone Bird", v2(0.0, 112.0))],
    },
    Isle {
        name: "Waxwell", kind: Kind::Honey, home: v2(-4200.0, -29600.0), size: 640.0, points: 249,
        plots: &[(v2(0.0, -144.0), 28.0, 3.2), (v2(0.0, 66.0), 27.0, 14.0)],
        roads: &[&[v3(0.0, -238.0, 1.7), v3(0.0, -206.0, 2.7), v3(0.0, -144.0, 3.2), v3(6.0, -96.0, 5.0), v3(6.0, -40.0, 8.5), v3(0.0, 10.0, 12.0), v3(0.0, 44.0, 14.0)]],
        pier: (v2(0.0, -202.0), SOUTH, 40.0),
        places: &[("Waxwell", v2(0.0, -144.0)), ("The Great Comb", v2(0.0, 66.0))],
    },
    Isle {
        name: "Loftmoor", kind: Kind::Loft, home: v2(-8200.0, -27600.0), size: 620.0, points: 249,
        plots: &[(v2(0.0, -144.0), 28.0, 3.2), (v2(0.0, -20.0), 10.0, 9.0), (v2(0.0, 64.0), 37.0, 48.0)],
        roads: &[&[v3(0.0, -238.0, 1.7), v3(0.0, -206.0, 2.7), v3(0.0, -144.0, 3.2), v3(8.0, -96.0, 5.0), v3(8.0, -56.0, 7.4), v3(0.0, -28.0, 9.0)]],
        pier: (v2(0.0, -202.0), SOUTH, 40.0),
        places: &[("Loftmoor", v2(0.0, -144.0)), ("The Moor", v2(0.0, 64.0))],
    },
    Isle {
        name: "Rustholt", kind: Kind::Autumn, home: v2(-10200.0, -23800.0), size: 740.0, points: 289,
        plots: &[(v2(0.0, -144.0), 28.0, 3.2), (v2(0.0, 74.0), 30.0, 15.0)],
        roads: &[&[v3(0.0, -238.0, 1.7), v3(0.0, -206.0, 2.7), v3(0.0, -144.0, 3.2), v3(4.0, -92.0, 5.0), v3(-4.0, -40.0, 8.5), v3(4.0, 10.0, 12.0), v3(0.0, 48.0, 15.0)]],
        pier: (v2(0.0, -202.0), SOUTH, 40.0),
        places: &[("Rustholt", v2(0.0, -144.0)), ("The Great Maple", v2(0.0, 74.0)), ("The Mill", v2(112.0, 60.0))],
    },
    Isle {
        name: "Magpie Cross", kind: Kind::Magpie, home: v2(-9600.0, -17600.0), size: 700.0, points: 273,
        plots: &[(v2(0.0, -144.0), 28.0, 3.2), (v2(0.0, 36.0), 42.0, 8.5)],
        roads: &[&[v3(0.0, -238.0, 1.7), v3(0.0, -206.0, 2.7), v3(0.0, -144.0, 3.2), v3(2.0, -90.0, 5.6), v3(0.0, -38.0, 7.8), v3(0.0, 0.0, 8.5)]],
        pier: (v2(0.0, -202.0), SOUTH, 40.0),
        places: &[("Magpie Cross", v2(0.0, -144.0)), ("The Bazaar", v2(0.0, 36.0))],
    },
    Isle {
        name: "Flotsam", kind: Kind::Wrecks, home: v2(5500.0, -26300.0), size: 420.0, points: 211,
        plots: &[(v2(0.0, -72.0), 18.0, 1.72)],
        roads: &[&[v3(0.0, -116.0, 1.72), v3(0.0, -72.0, 1.72), v3(0.0, -20.0, 1.72), v3(0.0, 10.0, 1.72)]],
        pier: (v2(0.0, -112.0), SOUTH, 40.0),
        places: &[("Flotsam", v2(0.0, -72.0)), ("The Hollow Queen", v2(0.0, 34.0))],
    },
    // ---- The West Sea ----
    Isle {
        name: "Doom Island", kind: Kind::Doom, home: v2(-25600.0, -2400.0), size: 1080.0, points: 328,
        plots: &[(v2(300.0, -190.0), 60.0, 3.2), (v2(-190.0, 222.0), 80.0, 70.0), (v2(-330.0, -58.0), 50.0, 15.0), (v2(160.0, 262.0), 50.0, 17.0), (v2(24.0, 36.0), 18.0, 11.0)],
        roads: &[
            &[v3(384.0, -190.0, 2.3), v3(350.0, -190.0, 3.1), v3(300.0, -190.0, 3.2), v3(240.0, -150.0, 4.6), v3(170.0, -90.0, 8.0), v3(90.0, -20.0, 10.4), v3(24.0, 36.0, 11.0), v3(-20.0, 66.0, 13.0), v3(-74.0, 74.0, 19.0), v3(-128.0, 62.0, 28.0), v3(-190.0, 62.0, 38.0), v3(-246.0, 84.0, 48.0), v3(-238.0, 116.0, 57.0), v3(-190.0, 134.0, 69.0), v3(-190.0, 166.0, 70.0)],
            &[v3(300.0, -190.0, 3.2), v3(320.0, -130.0, 6.4), v3(332.0, -80.0, 14.0), v3(340.0, -12.0, 26.0)],
            &[v3(300.0, -190.0, 3.2), v3(230.0, -240.0, 3.8), v3(150.0, -262.0, 3.8), v3(60.0, -256.0, 3.6), v3(-30.0, -252.0, 3.6), v3(-120.0, -224.0, 4.4), v3(-200.0, -156.0, 7.4), v3(-270.0, -98.0, 12.0), v3(-330.0, -58.0, 15.0)],
            &[v3(24.0, 36.0, 11.0), v3(60.0, 90.0, 12.6), v3(110.0, 142.0, 14.2), v3(150.0, 196.0, 16.2), v3(160.0, 262.0, 17.0)],
            &[v3(-330.0, -58.0, 15.0), v3(-240.0, -30.0, 13.4), v3(-130.0, 0.0, 12.0), v3(-50.0, 18.0, 11.4), v3(24.0, 36.0, 11.0)],
        ],
        pier: (v2(366.0, -190.0), v2(1.0, 0.0), 64.0),
        places: &[("Dune Market", v2(300.0, -190.0)), ("The King's Castle", v2(-190.0, 222.0)), ("Ashen Heights", v2(-330.0, -58.0)), ("The Oasis", v2(-30.0, -176.0)), ("The Great Arch", v2(24.0, 36.0)), ("Raiders' Canyon", v2(160.0, 262.0)), ("Marine Outpost", v2(345.0, 72.0))],
    },
    Isle {
        name: "Camelback", kind: Kind::Humps, home: v2(-21600.0, 2200.0), size: 700.0, points: 273,
        plots: &[(v2(0.0, -144.0), 28.0, 3.2), (v2(0.0, 36.0), 30.0, 9.0), (v2(0.0, 142.0), 46.0, 10.0)],
        roads: &[&[v3(0.0, -238.0, 1.7), v3(0.0, -206.0, 2.7), v3(0.0, -144.0, 3.2), v3(2.0, -96.0, 5.0), v3(-2.0, -48.0, 7.0), v3(0.0, -10.0, 8.6), v3(0.0, 14.0, 9.0)]],
        pier: (v2(0.0, -202.0), SOUTH, 40.0),
        places: &[("Camelback", v2(0.0, -144.0)), ("The Caravanserai", v2(0.0, 36.0)), ("The Racing Ground", v2(0.0, 142.0))],
    },
    Isle {
        name: "High Mesa", kind: Kind::Mesa, home: v2(-33800.0, 5600.0), size: 760.0, points: 296,
        plots: &[(v2(0.0, -144.0), 28.0, 3.2), (v2(0.0, 104.0), 40.0, 64.0)],
        roads: &[&[v3(0.0, -238.0, 1.7), v3(0.0, -206.0, 2.7), v3(0.0, -144.0, 3.2), v3(10.0, -98.0, 5.4), v3(34.0, -56.0, 9.0), v3(92.0, -14.0, 16.0), v3(134.0, 44.0, 26.0), v3(138.0, 112.0, 37.0), v3(96.0, 178.0, 48.0), v3(32.0, 204.0, 57.0), v3(-2.0, 170.0, 63.0), v3(0.0, 136.0, 64.0)]],
        pier: (v2(0.0, -202.0), SOUTH, 40.0),
        places: &[("High Mesa", v2(0.0, -144.0)), ("The Cliff Town", v2(0.0, 8.0)), ("The Table", v2(0.0, 104.0))],
    },
    Isle {
        name: "Manyhue", kind: Kind::Dyes, home: v2(-23800.0, -11400.0), size: 690.0, points: 269,
        plots: &[(v2(0.0, -144.0), 28.0, 3.2), (v2(0.0, 76.0), 42.0, 9.0), (v2(0.0, 138.0), 18.0, 11.0)],
        roads: &[&[v3(0.0, -238.0, 1.7), v3(0.0, -206.0, 2.7), v3(0.0, -144.0, 3.2), v3(4.0, -96.0, 5.4), v3(-4.0, -50.0, 7.6), v3(3.0, -6.0, 8.8), v3(0.0, 50.0, 9.0)]],
        pier: (v2(0.0, -202.0), SOUTH, 40.0),
        places: &[("Manyhue", v2(0.0, -144.0)), ("The Vats", v2(0.0, 76.0)), ("The Dye-house", v2(0.0, 138.0))],
    },
    Isle {
        name: "Old Paw", kind: Kind::Paw, home: v2(-36600.0, 400.0), size: 720.0, points: 281,
        plots: &[(v2(0.0, -144.0), 28.0, 3.2), (v2(0.0, 92.0), 46.0, 7.0)],
        roads: &[&[v3(0.0, -238.0, 1.7), v3(0.0, -206.0, 2.7), v3(0.0, -144.0, 3.2), v3(4.0, -94.0, 5.0), v3(4.0, -40.0, 6.2), v3(0.0, 14.0, 7.0), v3(0.0, 52.0, 7.0)]],
        pier: (v2(0.0, -202.0), SOUTH, 40.0),
        places: &[("Old Paw", v2(0.0, -144.0)), ("The Old Lion", v2(0.0, 92.0)), ("The Diggings", v2(-36.0, 40.0))],
    },
    Isle {
        name: "Dategrove", kind: Kind::Grove, home: v2(-30200.0, 2400.0), size: 680.0, points: 265,
        plots: &[(v2(0.0, -144.0), 28.0, 3.2), (v2(0.0, 144.0), 26.0, 6.0)],
        roads: &[&[v3(0.0, -238.0, 1.7), v3(0.0, -206.0, 2.7), v3(0.0, -144.0, 3.2), v3(4.0, -96.0, 4.4), v3(0.0, -50.0, 4.6), v3(0.0, -10.0, 4.4), v3(-4.0, 13.0, 3.6)]],
        pier: (v2(0.0, -202.0), SOUTH, 40.0),
        places: &[("Dategrove", v2(0.0, -144.0)), ("The Pool", v2(0.0, 60.0)), ("The Elders' Towers", v2(0.0, 144.0))],
    },
    Isle {
        name: "Bluedome", kind: Kind::Azure, home: v2(-21800.0, -7600.0), size: 740.0, points: 289,
        plots: &[(v2(0.0, -144.0), 28.0, 3.2), (v2(0.0, 104.0), 44.0, 24.0)],
        roads: &[&[v3(0.0, -238.0, 1.7), v3(0.0, -206.0, 2.7), v3(0.0, -144.0, 3.2), v3(0.0, -94.0, 6.0), v3(0.0, -40.0, 10.4), v3(0.0, 10.0, 15.6), v3(0.0, 58.0, 20.8), v3(0.0, 80.0, 23.6)]],
        pier: (v2(0.0, -202.0), SOUTH, 40.0),
        places: &[("Bluedome", v2(0.0, -144.0)), ("The Hall of Tides", v2(0.0, 104.0))],
    },
    Isle {
        name: "Potsherd", kind: Kind::Pots, home: v2(-28200.0, -8600.0), size: 660.0, points: 257,
        plots: &[(v2(0.0, -144.0), 28.0, 3.2), (v2(0.0, 52.0), 38.0, 11.0)],
        roads: &[&[v3(0.0, -238.0, 1.7), v3(0.0, -206.0, 2.7), v3(0.0, -144.0, 3.2), v3(4.0, -96.0, 6.0), v3(-4.0, -50.0, 9.0), v3(0.0, 0.0, 10.6), v3(0.0, 30.0, 11.0)]],
        pier: (v2(0.0, -202.0), SOUTH, 40.0),
        places: &[("Potsherd", v2(0.0, -144.0)), ("The Kilns", v2(0.0, 52.0)), ("The Broken Jar", v2(-62.0, 104.0))],
    },
    Isle {
        name: "Kingsrow", kind: Kind::Kings, home: v2(-33200.0, -4800.0), size: 760.0, points: 296,
        plots: &[(v2(0.0, -144.0), 28.0, 3.2), (v2(0.0, 128.0), 62.0, 8.0), (v2(0.0, -30.0), 24.0, 8.0), (v2(0.0, 20.0), 24.0, 8.0)],
        roads: &[&[v3(0.0, -238.0, 1.7), v3(0.0, -206.0, 2.7), v3(0.0, -144.0, 3.2), v3(0.0, -96.0, 6.4), v3(0.0, -60.0, 8.0), v3(0.0, 0.0, 8.0), v3(0.0, 58.0, 8.0)]],
        pier: (v2(0.0, -202.0), SOUTH, 40.0),
        places: &[("Kingsrow", v2(0.0, -144.0)), ("The Road of Kings", v2(0.0, -20.0)), ("The Stepped Tomb", v2(0.0, 128.0))],
    },
    Isle {
        name: "The Roar", kind: Kind::Arena, home: v2(-30400.0, -1400.0), size: 620.0, points: 243,
        plots: &[(v2(0.0, -150.0), 36.0, 3.4), (v2(0.0, 44.0), 166.0, 3.6)],
        roads: &[&[v3(0.0, -238.0, 1.7), v3(0.0, -206.0, 2.7), v3(0.0, -150.0, 3.4), v3(0.0, -100.0, 3.6), v3(0.0, -46.0, 3.6), v3(0.0, 0.0, 3.6), v3(0.0, 24.0, 3.6)]],
        pier: (v2(0.0, -202.0), SOUTH, 40.0),
        places: &[("The Gate", v2(0.0, -140.0)), ("The Ring", v2(0.0, 44.0))],
    },
    Isle {
        name: "Halfburied", kind: Kind::Sunk, home: v2(-19600.0, -2400.0), size: 700.0, points: 273,
        plots: &[(v2(0.0, -144.0), 28.0, 3.2), (v2(0.0, 100.0), 34.0, 5.0)],
        roads: &[&[v3(0.0, -238.0, 1.7), v3(0.0, -206.0, 2.7), v3(0.0, -144.0, 3.2), v3(4.0, -96.0, 5.0), v3(-4.0, -44.0, 5.4), v3(4.0, 6.0, 5.2), v3(0.0, 62.0, 5.0)]],
        pier: (v2(0.0, -202.0), SOUTH, 40.0),
        places: &[("Halfburied", v2(0.0, -144.0)), ("The Sunken Hall", v2(0.0, 100.0))],
    },
    Isle {
        name: "Whitepan", kind: Kind::Salt, home: v2(-25000.0, -5700.0), size: 720.0, points: 281,
        plots: &[(v2(0.0, -144.0), 28.0, 3.2), (v2(0.0, 84.0), 44.0, 4.2)],
        roads: &[&[v3(0.0, -238.0, 1.7), v3(0.0, -206.0, 2.7), v3(0.0, -144.0, 3.2), v3(2.0, -96.0, 3.8), v3(-2.0, -44.0, 4.0), v3(0.0, 8.0, 4.2), v3(0.0, 50.0, 4.2)]],
        pier: (v2(0.0, -202.0), SOUTH, 40.0),
        places: &[("Whitepan", v2(0.0, -144.0)), ("The Salt Queen", v2(0.0, 84.0))],
    },
    Isle {
        name: "Gildvein", kind: Kind::Gild, home: v2(-20000.0, 6400.0), size: 720.0, points: 281,
        plots: &[(v2(0.0, -144.0), 28.0, 3.2), (v2(0.0, 66.0), 40.0, 9.0)],
        roads: &[&[v3(0.0, -238.0, 1.7), v3(0.0, -206.0, 2.7), v3(0.0, -144.0, 3.2), v3(0.0, -96.0, 5.6), v3(-3.0, -50.0, 7.6), v3(0.0, -6.0, 8.8), v3(0.0, 40.0, 9.0)]],
        pier: (v2(0.0, -202.0), SOUTH, 40.0),
        places: &[("Gildvein", v2(0.0, -144.0)), ("The Workings", v2(0.0, 66.0))],
    },
    Isle {
        name: "Spikebloom", kind: Kind::Spikes, home: v2(-29800.0, 7000.0), size: 680.0, points: 265,
        plots: &[(v2(0.0, -144.0), 28.0, 3.2), (v2(0.0, 84.0), 33.0, 10.0)],
        roads: &[&[v3(0.0, -238.0, 1.7), v3(0.0, -206.0, 2.7), v3(0.0, -144.0, 3.2), v3(5.0, -96.0, 5.4), v3(-6.0, -50.0, 7.6), v3(5.0, -4.0, 9.2), v3(0.0, 44.0, 10.0)]],
        pier: (v2(0.0, -202.0), SOUTH, 40.0),
        places: &[("Spikebloom", v2(0.0, -144.0)), ("The Old Ring", v2(0.0, 84.0))],
    },
    Isle {
        name: "Nightsand", kind: Kind::Night, home: v2(-36800.0, -8600.0), size: 690.0, points: 269,
        plots: &[(v2(0.0, -144.0), 28.0, 3.2), (v2(0.0, 92.0), 34.0, 5.0), (v2(0.0, 133.0), 17.0, 7.0)],
        roads: &[&[v3(0.0, -238.0, 1.7), v3(0.0, -206.0, 2.7), v3(0.0, -144.0, 3.2), v3(-5.0, -96.0, 4.6), v3(5.0, -50.0, 5.2), v3(-3.0, -6.0, 5.2), v3(0.0, 40.0, 5.0)]],
        pier: (v2(0.0, -202.0), SOUTH, 40.0),
        places: &[("Nightsand", v2(0.0, -144.0)), ("The Mirror", v2(0.0, 92.0))],
    },
    Isle {
        name: "Echo Gap", kind: Kind::Split, home: v2(-32200.0, -11000.0), size: 710.0, points: 277,
        plots: &[(v2(0.0, -144.0), 28.0, 3.2), (v2(0.0, 112.0), 36.0, 7.0)],
        roads: &[&[v3(0.0, -238.0, 1.7), v3(0.0, -206.0, 2.7), v3(0.0, -144.0, 3.2), v3(0.0, -104.0, 4.4), v3(16.0, -62.0, 5.4), v3(-14.0, -18.0, 6.2), v3(13.0, 26.0, 6.8), v3(0.0, 66.0, 7.0), v3(0.0, 100.0, 7.0)]],
        pier: (v2(0.0, -202.0), SOUTH, 40.0),
        places: &[("Echo Gap", v2(0.0, -144.0)), ("The Gap", v2(0.0, -20.0)), ("The Echo", v2(0.0, 112.0))],
    },
    Isle {
        name: "Noonstone", kind: Kind::Noon, home: v2(-19700.0, -11200.0), size: 730.0, points: 285,
        plots: &[(v2(0.0, -144.0), 28.0, 3.2), (v2(0.0, 84.0), 58.0, 11.0), (v2(92.0, 150.0), 22.0, 21.0)],
        roads: &[&[v3(0.0, -238.0, 1.7), v3(0.0, -206.0, 2.7), v3(0.0, -144.0, 3.2), v3(0.0, -96.0, 5.2), v3(0.0, -50.0, 7.4), v3(0.0, -4.0, 10.0), v3(0.0, 36.0, 11.0)], &[v3(0.0, 36.0, 11.0), v3(30.0, 46.0, 11.0), v3(60.0, 70.0, 11.2), v3(84.0, 104.0, 15.0), v3(90.0, 132.0, 20.6)]],
        pier: (v2(0.0, -202.0), SOUTH, 40.0),
        places: &[("Noonstone", v2(0.0, -144.0)), ("The Great Dial", v2(0.0, 84.0)), ("The Watch-house", v2(92.0, 150.0))],
    },
    // ---- The North Sea ----
    Isle {
        name: "Frostbite Island", kind: Kind::Frost, home: v2(-1000.0, 19600.0), size: 1000.0, points: 304,
        plots: &[(v2(-2.0, -150.0), 50.0, 4.2), (v2(-222.0, 56.0), 52.0, 4.6), (v2(292.0, 46.0), 18.0, 3.6), (v2(194.0, 76.0), 13.0, 21.0), (v2(294.0, 96.0), 11.0, 15.0), (v2(296.0, 142.0), 11.0, 30.0), (v2(262.0, 196.0), 11.0, 55.0), (v2(168.0, 106.0), 11.0, 25.0), (v2(212.0, 120.0), 11.0, 33.0), (v2(172.0, 176.0), 11.0, 48.0), (v2(166.0, 248.0), 16.0, 71.0), (v2(194.0, 262.0), 8.0, 71.0)],
        roads: &[
            &[v3(0.0, -254.0, 1.7), v3(0.0, -226.0, 2.7), v3(2.0, -198.0, 3.8), v3(10.0, -170.0, 4.2), v3(6.0, -140.0, 4.4), v3(-6.0, -102.0, 6.0), v3(-60.0, -50.0, 8.8), v3(-120.0, 2.0, 7.6), v3(-166.0, 36.0, 5.2), v3(-214.0, 43.0, 4.6), v3(-262.0, 44.0, 4.2), v3(-302.0, 44.0, 2.6)],
            &[v3(6.0, -140.0, 4.4), v3(60.0, -92.0, 7.0), v3(130.0, -34.0, 8.8), v3(208.0, 6.0, 6.6), v3(258.0, 32.0, 4.4), v3(286.0, 42.0, 3.6), v3(316.0, 44.0, 2.6)],
            &[v3(286.0, 42.0, 3.6), v3(286.0, 58.0, 4.0), v3(238.0, 86.0, 20.0), v3(262.0, 128.0, 33.0), v3(214.0, 160.0, 48.0), v3(228.0, 204.0, 60.0), v3(190.0, 232.0, 70.0), v3(172.0, 236.0, 71.0)],
        ],
        pier: (v2(0.0, -222.0), SOUTH, 66.0),
        places: &[("Ember Bay", v2(0.0, -150.0)), ("Rimehook", v2(-222.0, 56.0)), ("Bear Hollow", v2(226.0, 140.0)), ("The Pinewood", v2(10.0, -20.0)), ("The Fang", v2(-26.0, 196.0))],
    },
    Isle {
        name: "Hearthhold", kind: Kind::Hearth, home: v2(3900.0, 21000.0), size: 700.0, points: 273,
        plots: &[(v2(0.0, -144.0), 28.0, 3.2), (v2(0.0, 84.0), 42.0, 8.0)],
        roads: &[&[v3(0.0, -238.0, 1.7), v3(0.0, -206.0, 2.7), v3(0.0, -144.0, 3.2), v3(4.0, -96.0, 5.2), v3(-4.0, -48.0, 6.8), v3(3.0, 0.0, 7.6), v3(0.0, 46.0, 8.0)]],
        pier: (v2(0.0, -202.0), SOUTH, 40.0),
        places: &[("Hearthhold", v2(0.0, -144.0)), ("The Long Hall", v2(0.0, 98.0)), ("The Old Fire", v2(0.0, 66.0))],
    },
    Isle {
        name: "Glimmer", kind: Kind::Glimmer, home: v2(-5600.0, 20200.0), size: 690.0, points: 269,
        plots: &[(v2(0.0, -144.0), 28.0, 3.2), (v2(0.0, 92.0), 36.0, 8.0)],
        roads: &[&[v3(0.0, -238.0, 1.7), v3(0.0, -206.0, 2.7), v3(0.0, -144.0, 3.2), v3(-4.0, -96.0, 5.2), v3(5.0, -48.0, 6.6), v3(-3.0, 0.0, 7.6), v3(0.0, 52.0, 8.0)]],
        pier: (v2(0.0, -202.0), SOUTH, 40.0),
        places: &[("Glimmer", v2(0.0, -144.0)), ("The Ice Seat", v2(0.0, 92.0))],
    },
    Isle {
        name: "Tuskreach", kind: Kind::Tusk, home: v2(8600.0, 19000.0), size: 720.0, points: 281,
        plots: &[(v2(0.0, -144.0), 28.0, 3.2), (v2(0.0, 84.0), 44.0, 8.0)],
        roads: &[&[v3(0.0, -238.0, 1.7), v3(0.0, -206.0, 2.7), v3(0.0, -144.0, 3.2), v3(4.0, -96.0, 5.0), v3(-4.0, -50.0, 6.6), v3(3.0, -4.0, 7.6), v3(0.0, 40.0, 8.0)]],
        pier: (v2(0.0, -202.0), SOUTH, 40.0),
        places: &[("Tuskreach", v2(0.0, -144.0)), ("The Herd", v2(0.0, 84.0))],
    },
    Isle {
        name: "Kettle", kind: Kind::Kettle, home: v2(-9900.0, 22600.0), size: 700.0, points: 273,
        plots: &[(v2(0.0, -144.0), 28.0, 3.2), (v2(0.0, 84.0), 40.0, 7.0)],
        roads: &[&[v3(0.0, -238.0, 1.7), v3(0.0, -206.0, 2.7), v3(0.0, -144.0, 3.2), v3(4.0, -96.0, 4.8), v3(-4.0, -48.0, 5.8), v3(3.0, 0.0, 6.6), v3(0.0, 42.0, 7.0)]],
        pier: (v2(0.0, -202.0), SOUTH, 40.0),
        places: &[("Kettle", v2(0.0, -144.0)), ("The Pools", v2(0.0, 84.0)), ("Old Faithless", v2(2.0, 116.0))],
    },
    Isle {
        name: "Frozen Wake", kind: Kind::Wake, home: v2(600.0, 24600.0), size: 690.0, points: 269,
        plots: &[(v2(0.0, -144.0), 28.0, 3.2), (v2(0.0, 84.0), 68.0, 3.4)],
        roads: &[&[v3(0.0, -238.0, 1.7), v3(0.0, -206.0, 2.7), v3(0.0, -144.0, 3.2), v3(2.0, -96.0, 3.4), v3(-2.0, -52.0, 3.6), v3(0.0, -10.0, 3.6), v3(0.0, 20.0, 3.4)]],
        pier: (v2(0.0, -202.0), SOUTH, 40.0),
        places: &[("Frozen Wake", v2(0.0, -144.0)), ("The Caught Fleet", v2(0.0, 84.0))],
    },
    Isle {
        name: "Lanternpine", kind: Kind::Lamps, home: v2(-4400.0, 25400.0), size: 710.0, points: 277,
        plots: &[(v2(0.0, -144.0), 28.0, 3.2), (v2(0.0, 84.0), 40.0, 11.0)],
        roads: &[&[v3(0.0, -238.0, 1.7), v3(0.0, -206.0, 2.7), v3(0.0, -144.0, 3.2), v3(5.0, -96.0, 6.0), v3(-5.0, -48.0, 8.4), v3(4.0, 0.0, 10.2), v3(0.0, 44.0, 11.0)]],
        pier: (v2(0.0, -202.0), SOUTH, 40.0),
        places: &[("Lanternpine", v2(0.0, -144.0)), ("The Three Firs", v2(0.0, 84.0))],
    },
    Isle {
        name: "Northlight", kind: Kind::Aurora, home: v2(8800.0, 32300.0), size: 700.0, points: 273,
        plots: &[(v2(0.0, -144.0), 28.0, 3.2), (v2(0.0, 96.0), 24.0, 30.0)],
        roads: &[&[v3(0.0, -238.0, 1.7), v3(0.0, -206.0, 2.7), v3(0.0, -144.0, 3.2), v3(4.0, -96.0, 5.4), v3(-8.0, -44.0, 8.4), v3(14.0, 4.0, 14.8), v3(-10.0, 44.0, 23.4), v3(0.0, 74.0, 30.0)]],
        pier: (v2(0.0, -202.0), SOUTH, 40.0),
        places: &[("Northlight", v2(0.0, -144.0)), ("The Observatory", v2(0.0, 96.0))],
    },
    Isle {
        name: "The Anvil", kind: Kind::Anvil, home: v2(5200.0, 26400.0), size: 760.0, points: 296,
        plots: &[(v2(0.0, -144.0), 28.0, 3.2), (v2(0.0, 62.0), 34.0, 9.0)],
        roads: &[&[v3(0.0, -238.0, 1.7), v3(0.0, -206.0, 2.7), v3(0.0, -144.0, 3.2), v3(4.0, -96.0, 5.4), v3(-4.0, -56.0, 7.2), v3(3.0, -16.0, 8.6), v3(0.0, 28.0, 9.0)]],
        pier: (v2(0.0, -202.0), SOUTH, 40.0),
        places: &[("The Anvil", v2(0.0, -144.0)), ("The Great Anvil", v2(0.0, 62.0)), ("The Chimney", v2(0.0, 172.0))],
    },
    Isle {
        name: "Skatemere", kind: Kind::Skate, home: v2(9400.0, 24200.0), size: 720.0, points: 281,
        plots: &[(v2(0.0, -144.0), 28.0, 3.2), (v2(0.0, 92.0), 54.0, 6.0)],
        roads: &[&[v3(0.0, -238.0, 1.7), v3(0.0, -206.0, 2.7), v3(0.0, -144.0, 3.2), v3(4.0, -96.0, 5.0), v3(-4.0, -50.0, 6.0), v3(3.0, -6.0, 6.4), v3(0.0, 40.0, 6.0)]],
        pier: (v2(0.0, -202.0), SOUTH, 40.0),
        places: &[("Skatemere", v2(0.0, -144.0)), ("The Mere", v2(0.0, 92.0))],
    },
    Isle {
        name: "Rimewater", kind: Kind::Rime, home: v2(-9200.0, 28000.0), size: 680.0, points: 265,
        plots: &[(v2(0.0, -144.0), 28.0, 3.2), (v2(0.0, 84.0), 36.0, 5.0)],
        roads: &[&[v3(0.0, -238.0, 1.7), v3(0.0, -206.0, 2.7), v3(0.0, -144.0, 3.2), v3(4.0, -96.0, 4.0), v3(-4.0, -48.0, 4.6), v3(3.0, 0.0, 5.0), v3(0.0, 48.0, 5.0)]],
        pier: (v2(0.0, -202.0), SOUTH, 40.0),
        places: &[("Rimewater", v2(0.0, -144.0)), ("The Meeting House", v2(0.0, 88.0))],
    },
    Isle {
        name: "Stairfall", kind: Kind::Falls, home: v2(-1200.0, 29600.0), size: 730.0, points: 285,
        plots: &[(v2(0.0, -144.0), 28.0, 3.2), (v2(0.0, 38.0), 17.0, 8.0)],
        roads: &[&[v3(0.0, -238.0, 1.7), v3(0.0, -206.0, 2.7), v3(0.0, -144.0, 3.2), v3(4.0, -96.0, 5.2), v3(-4.0, -54.0, 6.8), v3(2.0, -12.0, 7.8), v3(0.0, 24.0, 8.0)], &[v3(0.0, 24.0, 8.0), v3(-32.0, 36.0, 8.8), v3(-68.0, 52.0, 14.0), v3(-70.0, 76.0, 22.0), v3(-46.0, 76.0, 22.6)]],
        pier: (v2(0.0, -202.0), SOUTH, 40.0),
        places: &[("Stairfall", v2(0.0, -144.0)), ("The Fall", v2(0.0, 70.0))],
    },
    Isle {
        name: "Tallow", kind: Kind::Tallow, home: v2(-6400.0, 31400.0), size: 680.0, points: 265,
        plots: &[(v2(0.0, -144.0), 28.0, 3.2), (v2(0.0, 84.0), 38.0, 9.0)],
        roads: &[&[v3(0.0, -238.0, 1.7), v3(0.0, -206.0, 2.7), v3(0.0, -144.0, 3.2), v3(-4.0, -96.0, 5.4), v3(5.0, -48.0, 7.6), v3(-3.0, 0.0, 8.8), v3(0.0, 44.0, 9.0)]],
        pier: (v2(0.0, -202.0), SOUTH, 40.0),
        places: &[("Tallow", v2(0.0, -144.0)), ("The Candles", v2(0.0, 84.0))],
    },
    Isle {
        name: "Juneglass", kind: Kind::Globe, home: v2(3400.0, 31400.0), size: 690.0, points: 269,
        plots: &[(v2(0.0, -144.0), 28.0, 3.2), (v2(0.0, 84.0), 33.0, 9.0)],
        roads: &[&[v3(0.0, -238.0, 1.7), v3(0.0, -206.0, 2.7), v3(0.0, -144.0, 3.2), v3(4.0, -96.0, 5.4), v3(-4.0, -48.0, 7.4), v3(3.0, 0.0, 8.6), v3(0.0, 46.0, 9.0), v3(0.0, 68.0, 9.0)]],
        pier: (v2(0.0, -202.0), SOUTH, 40.0),
        places: &[("Juneglass", v2(0.0, -144.0)), ("The Garden", v2(0.0, 84.0))],
    },
    Isle {
        name: "Ironfjord", kind: Kind::Fjord, home: v2(-10800.0, 32200.0), size: 740.0, points: 289,
        plots: &[(v2(0.0, -144.0), 28.0, 3.2), (v2(0.0, 84.0), 44.0, 7.0)],
        roads: &[&[v3(0.0, -238.0, 1.7), v3(0.0, -206.0, 2.7), v3(0.0, -144.0, 3.2), v3(0.0, -104.0, 4.4), v3(16.0, -62.0, 5.4), v3(-14.0, -18.0, 6.2), v3(4.0, 14.0, 6.8), v3(0.0, 40.0, 7.0), v3(0.0, 62.0, 7.0)]],
        pier: (v2(0.0, -202.0), SOUTH, 40.0),
        places: &[("Ironfjord", v2(0.0, -144.0)), ("The Iron Gate", v2(0.0, 32.0)), ("The Northern Guns", v2(0.0, 84.0))],
    },
    Isle {
        name: "Sledgerun", kind: Kind::Sledge, home: v2(-1800.0, 32380.0), size: 730.0, points: 285,
        plots: &[(v2(0.0, -144.0), 28.0, 3.2), (v2(0.0, 50.0), 24.0, 9.0), (v2(0.0, 176.0), 9.0, 56.0)],
        roads: &[&[v3(0.0, -238.0, 1.7), v3(0.0, -206.0, 2.7), v3(0.0, -144.0, 3.2), v3(4.0, -96.0, 5.2), v3(-4.0, -54.0, 7.0), v3(3.0, -14.0, 8.4), v3(0.0, 28.0, 9.0)]],
        pier: (v2(0.0, -202.0), SOUTH, 40.0),
        places: &[("Sledgerun", v2(0.0, -144.0)), ("The Run", v2(0.0, 158.0)), ("The Kennels", v2(0.0, 54.0))],
    },
    Isle {
        name: "Ringstones", kind: Kind::Stones, home: v2(9000.0, 29400.0), size: 700.0, points: 273,
        plots: &[(v2(0.0, -144.0), 28.0, 3.2), (v2(0.0, 84.0), 38.0, 11.0)],
        roads: &[&[v3(0.0, -238.0, 1.7), v3(0.0, -206.0, 2.7), v3(0.0, -144.0, 3.2), v3(4.0, -96.0, 5.8), v3(-4.0, -48.0, 8.4), v3(3.0, 0.0, 10.2), v3(0.0, 42.0, 11.0)]],
        pier: (v2(0.0, -202.0), SOUTH, 40.0),
        places: &[("Ringstones", v2(0.0, -144.0)), ("The Ring", v2(0.0, 84.0))],
    },
];

fn hill(p: Vec2, c: Vec2, w: f32) -> f32 {
    (-(p - c).length_squared() / (w * w)).exp()
}

impl Isle {
    /// Its middle in the world, now.
    pub fn at(&self) -> Vec2 {
        if self.kind == Kind::Shellback { crate::roam::now() } else { self.home }
    }

    /// The land behind (Jacob, Dec 30, 2026: "make the islands bigger, because the world is lifesize"): its middle from the isle's own, and
    /// how far out it goes. The first isle there was, its town and its pier, is where it always was, at the south of it.
    pub fn wild(&self) -> Option<(Vec2, f32)> {
        // (where its south shore is, how far out it goes, and how far to one side its middle is)
        let (south, r, x) = match self.kind {
            Kind::Driftwood => (46.0, 500.0, 30.0),
            Kind::Gullrest => (10.0, 380.0, -40.0),
            Kind::Cinder => (-150.0, 640.0, 60.0),
            Kind::Greenmantle => (-130.0, 740.0, -60.0),
            Kind::Halcyon => (-100.0, 720.0, 40.0),
            Kind::Downs => (-130.0, 720.0, 0.0),
            Kind::Sawtooth => (66.0, 460.0, -30.0),
            Kind::Tangle => (-90.0, 620.0, 40.0),
            Kind::Hollow => (70.0, 560.0, -50.0),
            Kind::Brine => (-110.0, 640.0, 60.0),
            Kind::Ribs => (-120.0, 620.0, 30.0),
            Kind::Cutlass => (-90.0, 620.0, -40.0),
            Kind::Petal => (-120.0, 640.0, 50.0),
            Kind::Caps => (-110.0, 620.0, -60.0),
            Kind::Kites => (-120.0, 640.0, -40.0),
            Kind::Nests => (-120.0, 660.0, 40.0),
            Kind::Copper => (-110.0, 640.0, 30.0),
            Kind::Thistle => (-130.0, 660.0, -50.0),
            Kind::Thunder => (-120.0, 660.0, 50.0),
            Kind::Spires => (-120.0, 620.0, 30.0),
            Kind::Glass => (-130.0, 680.0, 0.0),
            Kind::Steam => (-140.0, 680.0, -60.0),
            Kind::Cane => (-130.0, 680.0, 40.0),
            Kind::Statue => (-130.0, 740.0, 0.0),
            Kind::Honey => (-120.0, 640.0, -30.0),
            Kind::Loft => (-120.0, 620.0, 60.0),
            Kind::Autumn => (-130.0, 720.0, -30.0),
            Kind::Magpie => (-130.0, 660.0, 20.0),
            Kind::Humps => (-130.0, 660.0, 40.0),
            Kind::Hearth => (-130.0, 680.0, 30.0),
            Kind::Glimmer => (-120.0, 620.0, -40.0),
            Kind::Tusk => (-130.0, 720.0, 40.0),
            Kind::Kettle => (-120.0, 660.0, -30.0),
            Kind::Wake => (-120.0, 600.0, 50.0),
            Kind::Lamps => (-130.0, 700.0, -50.0),
            Kind::Aurora => (-120.0, 660.0, 40.0),
            Kind::Anvil => (-130.0, 720.0, 30.0),
            Kind::Skate => (-130.0, 680.0, -30.0),
            Kind::Rime => (-120.0, 600.0, 40.0),
            Kind::Falls => (-130.0, 700.0, 30.0),
            Kind::Tallow => (-120.0, 620.0, -40.0),
            Kind::Globe => (-120.0, 660.0, 40.0),
            Kind::Fjord => (-130.0, 740.0, -30.0),
            Kind::Sledge => (-130.0, 700.0, 30.0),
            Kind::Stones => (-120.0, 660.0, -40.0),
            Kind::Mesa => (-130.0, 700.0, -50.0),
            Kind::Paw => (-130.0, 680.0, -30.0),
            Kind::Grove => (-120.0, 620.0, 50.0),
            Kind::Azure => (-130.0, 680.0, -40.0),
            Kind::Pots => (-120.0, 620.0, -30.0),
            Kind::Kings => (-140.0, 700.0, 30.0),
            Kind::Sunk => (-130.0, 660.0, -40.0),
            Kind::Salt => (-130.0, 640.0, 30.0),
            Kind::Gild => (-130.0, 680.0, -30.0),
            Kind::Spikes => (-120.0, 640.0, 50.0),
            Kind::Night => (-130.0, 640.0, -40.0),
            Kind::Split => (-130.0, 680.0, 40.0),
            Kind::Noon => (-130.0, 680.0, -50.0),
            Kind::Dyes => (-120.0, 640.0, 30.0),
            _ => return None,
        };
        Some((v2(x, south + r), r))
    }

    /// How far across the whole of its ground is (`size`: how far across what was there first is), and where the middle of that is.
    pub fn span(&self) -> f32 {
        // (all of the land behind, and all of what was there first)
        self.wild().map_or(self.size, |(c, r)| (c.y + r * 1.18 + 40.0 - self.south()).max(r * 2.36 + 90.0))
    }
    pub fn mid(&self) -> Vec2 {
        self.wild().map_or(Vec2::ZERO, |(c, _)| v2(c.x, self.south() + self.span() * 0.5))
    }
    /// The south edge of its ground.
    fn south(&self) -> f32 {
        let (c, r) = self.wild().unwrap_or((Vec2::ZERO, 0.0));
        (-self.size * 0.5 - 6.0).min(c.y - r * 1.18 - 40.0)
    }
    /// The middle of its ground in the world.
    pub fn middle(&self) -> Vec2 {
        self.at() + self.mid()
    }
    /// How many places its heights are measured at, each way.
    pub fn grid(&self) -> usize {
        self.wild().map_or(self.points, |_| (self.span() / 3.3) as usize)
    }
    /// Whether a place (from its own middle) is over its ground at all.
    pub fn within(&self, p: Vec2) -> bool {
        (p - self.mid()).abs().max_element() < self.span() * 0.5
    }

    /// Metres in from the shore of the land behind.
    pub fn behind(&self, p: Vec2) -> f32 {
        let Some((c, r)) = self.wild() else { return -1e4 };
        let q = p - c;
        let (a, k, seed) = (q.y.atan2(q.x), self.kind as u32 as f32 * 1.7, 3000 + self.kind as u32 * 20);
        let mut d = r * (1.0 + 0.07 * (3.0 * a + k).sin() + 0.045 * (5.0 * a + k * 2.3).sin()) + (fbm(p / 120.0, seed) - 0.5) * 130.0 + (fbm(p / 26.0, seed + 5) - 0.5) * 20.0 - q.length();
        // (a lake or two, far enough in)
        for (l, w) in self.lakes() { d = d.min(p.distance(l) - w + (fbm(p / 24.0, seed + 9) - 0.5) * 26.0) }
        d
    }

    /// Its lakes: where, and how far across from the middle.
    pub fn lakes(&self) -> [(Vec2, f32); 2] {
        let Some((c, r)) = self.wild() else { return [(Vec2::splat(1e6), 1.0); 2] };
        let h = |i: i32| crate::land::hash(self.kind as i32, i, 3900);
        [0, 1].map(|i| {
            let a = 0.5 + 2.2 * i as f32 * 0.62 + 0.7 * h(i);
            (c + Vec2::from_angle(a) * r * (0.42 + 0.12 * h(i + 4)), if h(i + 8) < 0.25 || matches!(self.kind, Kind::Mesa | Kind::Split) { 1.0 } else { 34.0 + 34.0 * h(i + 12) })
        })
    }

    /// How far out in the land behind a place is: 0 on the first isle, 1 well away from it.
    pub fn afield(&self, p: Vec2) -> f32 {
        if self.wild().is_none() { return 0.0 }
        smooth(10.0, 190.0, -self.core(p))
    }

    /// Metres inland from the shoreline (below 0: out at sea).
    pub fn inland(&self, p: Vec2) -> f32 {
        let d = self.first(p);
        if self.wild().is_none() || self.kind == Kind::Tangle { return d }
        // (the two run into one another)
        let e = self.behind(p);
        let k = ((e - d) / 28.0 * 0.5 + 0.5).clamp(0.0, 1.0);
        let d = d + (e - d) * k + 28.0 * k * (1.0 - k);
        if self.kind == Kind::Hollow { d.min(self.cove(p)) } else { d }
    }

    /// Pearl Hollow's cove and the way in to it.
    fn cove(&self, p: Vec2) -> f32 {
        let cove = p.length() - 60.0 + (fbm(p / 18.0, 942) - 0.5) * 16.0;
        let (way, along) = (v2(0.77, -0.64), p.dot(v2(0.77, -0.64)).max(0.0));
        cove.min(p.distance(way * along) - 13.0 + (fbm(p / 13.0, 943) - 0.5) * 8.0)
    }

    /// How far in on the isle as it first was, for telling the land behind from it.
    pub fn core(&self, p: Vec2) -> f32 {
        if self.kind == Kind::Tangle { 226.0 - p.length() } else { self.first(p) }
    }

    /// The same, of the isle as it first was.
    pub fn first(&self, p: Vec2) -> f32 {
        let a = p.y.atan2(p.x);
        let round = |r: f32, k: f32, seed: u32| r * (1.0 + 0.085 * (3.0 * a + k).sin() + 0.05 * (5.0 * a + k * 2.7).sin()) + (fbm(p / 26.0, seed) - 0.5) * 20.0 - p.length();
        match self.kind {
            Kind::Driftwood => 148.0 + 13.0 * (3.0 * a + 0.6).sin() + 8.0 * (5.0 * a + 2.3).sin() + (fbm(p / 26.0, 40) - 0.5) * 18.0 - p.length(),
            Kind::Gullrest => round(98.0, 1.4, 140),
            Kind::Cinder => round(306.0, 0.2, 240),
            Kind::Greenmantle => round(276.0, 0.9, 340),
            Kind::Lantern => {
                let middle = 152.0 + 9.0 * (2.0 * a + 1.0).sin() + 6.0 * (5.0 * a).sin();
                let wide = 25.0 + 9.0 * (3.0 * a + 0.4).sin() + (fbm(p / 22.0, 440) - 0.5) * 16.0;
                // (the tide gate: where boats come in, to the south-east)
                let gate = 1.0 - smooth(0.13, 0.24, (a + std::f32::consts::FRAC_PI_4).abs());
                wide - (p.length() - middle).abs() - gate * 60.0
            }
            Kind::Concord => wall_edge(p + self.at()) + FOOT * 0.98,
            Kind::Halcyon => round(252.0, 2.2, 540) - 26.0 * smooth(-120.0, -250.0, p.y) * smooth(130.0, 40.0, p.x.abs()),
            Kind::Downs => round(270.0, 3.1, 640),
            Kind::Sawtooth => {
                // a broken ring: the harbour side is whole, the rest is fingers of rock
                let torn = (noise(Vec2::new(a.cos() * 3.4 + 9.0, a.sin() * 3.4), 740) - 0.5) * 120.0 * smooth(-0.6, 0.6, a.sin() + 0.35);
                round(146.0, 0.7, 741) + torn
            }
            Kind::Tangle => {
                let creek = |s: f32, k: u32| (fbm(p / s, k) * 2.0 - 1.0).abs();
                let land = round(232.0, 1.9, 840).max(self.behind(p));
                // creeks through the mud, wide pools, and a dry end where the pier is
                let wet = smooth(0.11, 0.03, creek(74.0, 841)) * 40.0 + smooth(46.0, 30.0, p.distance(v2(0.0, 20.0))) * 60.0 + smooth(34.0, 20.0, p.distance(v2(0.0, -80.0))) * 60.0;
                land.min(30.0) - wet * smooth(-126.0, -106.0, p.y)
            }
            Kind::Hollow => {
                // the cove, and the way in to it from the south-east
                let cove = p.length() - 60.0 + (fbm(p / 18.0, 942) - 0.5) * 16.0;
                let (way, along) = (v2(0.77, -0.64), p.dot(v2(0.77, -0.64)).max(0.0));
                let gate = p.distance(way * along) - 13.0 + (fbm(p / 13.0, 943) - 0.5) * 8.0;
                round(208.0, 2.6, 940).min(cove).min(gate)
            }
            Kind::Bells => {
                let edge = (fbm(p / 24.0, 1040) - 0.5) * 26.0;
                let foot = |c: Vec2, r: f32| r - p.distance(c);
                let low = 52.0 - (p - v2(4.0, -134.0)).length();
                low.max(foot(v2(8.0, -38.0), 90.0)).max(foot(crate::far::SPIRES[1].0, 52.0)).max(foot(crate::far::SPIRES[2].0, 58.0)) + edge
            }
            Kind::Brine => round(252.0, 4.0, 1140),
            Kind::Cutlass => {
                // torn on the seaward side
                let torn = (noise(Vec2::new(a.cos() * 3.0 + 5.0, a.sin() * 3.0), 1340) - 0.5) * 70.0 * smooth(-0.5, 0.5, a.sin());
                round(222.0, 5.2, 1341) + torn
            }
            Kind::Shellback => {
                let q = (p - crate::more::SHELL.0) / crate::more::SHELL.1;
                let rim = (1.0 - q.length()) * 180.0;
                // (and a beach by its rim, for the town)
                rim.max(68.0 - (p - v2(0.0, -196.0)).length() + (fbm(p / 20.0, 1440) - 0.5) * 16.0)
            }
            Kind::Petal => round(250.0, 0.4, 1540),
            Kind::Caps => round(236.0, 2.9, 1640),
            Kind::Peaks => crate::sky::inland(p),
            Kind::Spires | Kind::Glass | Kind::Steam | Kind::Cane | Kind::Statue | Kind::Honey | Kind::Loft | Kind::Autumn | Kind::Magpie => crate::outer::shore(self.kind, p),
            Kind::Wrecks => crate::camps::raft(p),
            Kind::Doom => crate::doom::shore(p),
            Kind::Frost => crate::frost::shore(p),
            Kind::Arena => crate::arena::shore(p),
            Kind::Kites | Kind::Nests | Kind::Copper | Kind::Drums | Kind::Thistle | Kind::Thunder => crate::south::shore(self.kind, p, round(236.0 + 8.0 * (self.kind == Kind::Nests) as i32 as f32, 2.9, 2000 + self.points as u32 + self.kind as u32 * 10)),
            Kind::Ribs => {
                let q = v2(p.x * 1.42, p.y);
                226.0 * (1.0 + 0.07 * (3.0 * a + 1.0).sin() + 0.05 * (5.0 * a).sin()) + (fbm(p / 26.0, 1240) - 0.5) * 24.0 - q.length()
            }
            _ => crate::west::shore(self.kind, p),
        }
    }

    pub fn height(&self, p: Vec2) -> f32 {
        let d = self.inland(p);
        let shore = |floor: f32| if d < 0.0 { (d * 0.16).max(floor) } else { 3.0 * (1.0 - (-d / 17.0).exp()) };
        let ridges = |s: f32, k: u32| 1.0 - (fbm(p / s, k) * 2.0 - 1.0).abs();
        let mut h = match self.kind {
            Kind::Driftwood => {
                let mut h = if d < 0.0 { (d * 0.13).max(-9.0) } else { 3.0 * (1.0 - (-d / 17.0).exp()) + smooth(18.0, 60.0, d) * fbm(p / 40.0, 7) * 6.5 };
                // two mountains, with Red Pass between them
                let peaks = 50.0 * hill(p, Vec2::new(-46.0, 74.0), 34.0) + 40.0 * hill(p, Vec2::new(46.0, 72.0), 31.0);
                let crease = 1.0 - (noise(p / 9.0, 25) * 2.0 - 1.0).abs();
                h += smooth(6.0, 45.0, d) * peaks * (0.45 + 0.55 * ridges(24.0, 21) + 0.16 * crease);
                h
            }
            Kind::Gullrest => shore(-22.0) + smooth(10.0, 40.0, d) * (fbm(p / 26.0, 107) * 5.0 + 14.0 * hill(p, v2(10.0, 56.0), 26.0)),
            Kind::Cinder => {
                let r = p.distance(v2(20.0, 30.0));
                let cone = 178.0 * (-(r / 120.0).powf(1.25)).exp() * (0.86 + 0.20 * ridges(46.0, 221)) + fbm(p / 34.0, 207) * 7.0;
                let kettle = 116.0 + (cone - 116.0) * smooth(23.0, 41.0, r);
                shore(-22.0) + smooth(14.0, 150.0, d) * if r < 41.0 { kettle } else { cone }
            }
            Kind::Lantern => shore(if p.length() < 152.0 { -3.4 } else { -22.0 }) + smooth(6.0, 20.0, d) * fbm(p / 15.0, 407) * 1.7,
            Kind::Greenmantle => {
                let hills = 60.0 * hill(p, v2(-20.0, 112.0), 104.0) + 66.0 * hill(p, v2(124.0, 24.0), 62.0) + 30.0 * hill(p, v2(-140.0, -20.0), 70.0);
                shore(-22.0) + smooth(10.0, 70.0, d) * (hills * (0.72 + 0.40 * ridges(38.0, 321)) + fbm(p / 40.0, 307) * 9.0)
            }
            Kind::Concord => return self.concord(p),
            Kind::Peaks => return crate::sky::height(p, d),
            Kind::Spires | Kind::Glass | Kind::Steam | Kind::Cane | Kind::Statue | Kind::Honey | Kind::Loft | Kind::Autumn | Kind::Magpie => crate::outer::height(self.kind, p, d),
            Kind::Wrecks => return crate::camps::raft_height(p),
            Kind::Doom => crate::doom::height(p, d, self.way(p).0),
            Kind::Frost => crate::frost::height(p, d, self.way(p).0),
            Kind::Arena => crate::arena::height(p, d),
            Kind::Kites | Kind::Nests | Kind::Copper | Kind::Drums | Kind::Thistle | Kind::Thunder => crate::south::height(self.kind, p, d),
            Kind::Halcyon => {
                let hills = 27.0 * hill(p, v2(0.0, 66.0), 78.0) + 44.0 * hill(p, v2(-120.0, 130.0), 62.0) + 34.0 * hill(p, v2(136.0, 104.0), 58.0);
                shore(-22.0) + smooth(12.0, 70.0, d) * (hills * (0.8 + 0.3 * ridges(40.0, 521)) + fbm(p / 40.0, 507) * 5.0)
            }
            Kind::Downs => {
                let hills = 32.0 * hill(p, v2(-104.0, 24.0), 74.0) + 40.0 * hill(p, v2(26.0, 100.0), 86.0) + 28.0 * hill(p, v2(136.0, 40.0), 72.0) + 9.0 * hill(p, v2(-20.0, -60.0), 80.0);
                shore(-22.0) + smooth(10.0, 80.0, d) * (hills + fbm(p / 70.0, 607) * 9.0)
            }
            Kind::Sawtooth => {
                let teeth = ridges(26.0, 721).powi(3);
                shore(-24.0) + smooth(4.0, 40.0, d) * (30.0 * hill(p, v2(-10.0, 34.0), 58.0) + 40.0 * teeth * smooth(-70.0, 10.0, p.y) * (1.0 - 0.9 * self.afield(p)) + fbm(p / 14.0, 707) * 6.0)
            }
            Kind::Hollow => {
                let r = p.length() + (fbm(p / 21.0, 921) - 0.5) * 26.0;
                let out = 214.0 - p.length();
                // a wall of rock round all but the south, in two leaps
                let wall = smooth(70.0, 86.0, r) * 17.0 + smooth(98.0, 122.0, r) * (22.0 + 26.0 * ridges(38.0, 923));
                let open = smooth(-92.0, -30.0, p.y + 0.15 * p.x);
                shore(if p.length() < 78.0 { -3.0 } else { -22.0 }) + open * wall * smooth(4.0, 58.0, out) * smooth(2.0, 12.0, d) + smooth(8.0, 30.0, d) * fbm(p / 20.0, 907) * 2.0
            }
            Kind::Bells => {
                let mut h = shore(-24.0) + smooth(4.0, 24.0, d) * fbm(p / 14.0, 1007) * 4.0;
                for (c, r, z) in crate::far::SPIRES {
                    let ribs = (noise(Vec2::new((p - c).y.atan2((p - c).x) * 7.0, c.x), 1021) - 0.5) * 9.0 + (fbm(p / 9.0, 1031) - 0.5) * 9.0;
                    let off = p.distance(c) + ribs;
                    // sheer, with a skirt of fallen rock
                    let t = smooth(r + 13.0, r + 2.0, off) * 0.86 + smooth(r + 30.0, r + 8.0, off) * 0.14;
                    if t > 0.0 {
                        h = h.max(z * t + (h.min(0.0)) * (1.0 - t) + (fbm(p / 16.0, 1041) - 0.5) * 2.0 * t);
                    }
                }
                h
            }
            Kind::Brine => {
                let hill = 19.0 * smooth(74.0, 26.0, p.distance(v2(0.0, 156.0)) + (fbm(p / 20.0, 1121) - 0.5) * 22.0);
                shore(-22.0).min(2.6) + smooth(10.0, 50.0, d) * fbm(p / 40.0, 1107) * 1.4 + hill * smooth(10.0, 40.0, d)
            }
            Kind::Ribs => shore(-22.0) + smooth(10.0, 50.0, d) * (6.5 * smooth(-190.0, 120.0, p.y) + 7.0 * crate::far::dunes(p) * smooth(16.0, 60.0, (p.x - self.street(p.y)).abs())),
            Kind::Cutlass => {
                let cliffs = 34.0 * hill(p, v2(0.0, 118.0), 92.0) + 26.0 * ridges(34.0, 1321).powi(2) * smooth(-70.0, 30.0, p.y) * (1.0 - 0.9 * self.afield(p)) + 22.0 * hill(p, v2(-110.0, 10.0), 48.0) + 20.0 * hill(p, v2(116.0, 30.0), 50.0);
                shore(-23.0) + smooth(6.0, 46.0, d) * (cliffs + fbm(p / 24.0, 1307) * 6.0)
            }
            Kind::Shellback => {
                let t = crate::more::dome(p);
                let beach = shore(-22.0);
                if t <= 0.0 { beach } else {
                    // each plate a little domed, a groove round it
                    let e = crate::more::scute(p).0;
                    let plate = 1.7 * smooth(0.0, 9.0, e) - 1.3 * smooth(2.2, 0.0, e);
                    (57.0 * t.powf(0.62) + plate * smooth(0.0, 0.10, t)).max(beach)
                }
            }
            Kind::Petal => {
                let r = p.distance(v2(0.0, 84.0)) + (fbm(p / 46.0, 1521) - 0.5) * 40.0;
                let h = 44.0 * smooth(236.0, 8.0, r) - 2.0;
                shore(-22.0) + smooth(12.0, 40.0, d) * crate::more::terrace(h.max(0.0)) + smooth(6.0, 26.0, d) * fbm(p / 22.0, 1507) * 0.9
            }
            Kind::Caps => {
                let hills = 15.0 * hill(p, v2(-96.0, 66.0), 62.0) + 12.0 * hill(p, v2(104.0, 40.0), 56.0) + 9.0 * hill(p, v2(10.0, 150.0), 60.0);
                shore(-22.0) + smooth(10.0, 50.0, d) * (hills + fbm(p / 30.0, 1607) * 7.0)
            }
            // (never much above the tide)
            Kind::Tangle => if d < 0.0 { (d * 0.10).max(if p.length() < 190.0 { -2.2 } else { -22.0 }) } else { 1.5 * (1.0 - (-d / 9.0).exp()) + smooth(8.0, 30.0, d) * fbm(p / 17.0, 807) * 1.1 },
            _ => crate::west::height(self.kind, p, d, self.way(p).0),
        };
        h += self.relief(p, d);
        for &(c, r, z) in self.plots {
            h = z + (h - z) * smooth(r, r + 16.0, p.distance(c));
        }
        let (off, z) = self.way(p);
        // (wider on the bigger isles, whose ground is made coarser)
        let (flat, side) = if self.kind == Kind::Driftwood { (2.6, 12.0) } else { (4.6, 19.0) };
        h = z + (h - z) * smooth(flat, side, off);
        // (the pans are level right up to the causeway)
        if let (Kind::Brine, Some((i, e))) = (self.kind, crate::far::pan(p)) {
            h += (crate::far::pan_height(i.1) - 0.12 - h) * smooth(-0.5, 1.0, e);
        }
        crate::wilds::level(self, p, crate::camps::level(self, p, crate::south::level(self, p, h)))
    }

    /// The hills and mountains of the land behind.
    fn relief(&self, p: Vec2, d: f32) -> f32 {
        let far = self.afield(p);
        if far <= 0.0 || d <= 0.0 { return 0.0 }
        // (how high its mountains stand, and how much of it they take)
        let (high, much) = match self.kind {
            Kind::Tangle => (0.0, 0.0),
            Kind::Brine => (16.0, 0.3),
            Kind::Ribs => (46.0, 0.4),
            Kind::Glass => (40.0, 0.4),
            Kind::Humps | Kind::Paw | Kind::Kings | Kind::Grove => (50.0, 0.42),
            Kind::Wake | Kind::Rime => (60.0, 0.42),
            Kind::Anvil | Kind::Fjord | Kind::Falls | Kind::Aurora => (210.0, 0.62),
            Kind::Azure | Kind::Pots | Kind::Noon | Kind::Dyes | Kind::Spikes => (72.0, 0.45),
            Kind::Salt => (26.0, 0.25),
            Kind::Sunk | Kind::Night => (46.0, 0.4),
            Kind::Split | Kind::Gild => (118.0, 0.55),
            Kind::Mesa => (118.0, 0.55),
            Kind::Downs | Kind::Honey => (62.0, 0.45),
            Kind::Driftwood | Kind::Gullrest | Kind::Thistle | Kind::Autumn | Kind::Caps => (92.0, 0.5),
            Kind::Petal | Kind::Cane | Kind::Magpie | Kind::Loft | Kind::Statue | Kind::Nests => (128.0, 0.5),
            Kind::Cinder | Kind::Thunder | Kind::Sawtooth | Kind::Cutlass => (190.0, 0.6),
            _ => (156.0, 0.55),
        };
        let k = 3000 + self.kind as u32 * 20;
        let rolling = fbm(p / 150.0, k + 11) * (6.0 + high * 0.14);
        let range = smooth(1.0 - much, 1.12 - much * 0.72, fbm(p / 420.0, k + 12) * 1.35);
        let ridge = 1.0 - (fbm(p / 230.0, k + 13) * 2.0 - 1.0).abs();
        let crag = 1.0 - (fbm(p / 62.0, k + 14) * 2.0 - 1.0).abs();
        let peaks = high * range * (ridge.powi(3) * 0.95 + 0.14 * crag * ridge + 0.10);
        let peaks = peaks * smooth(20.0, 190.0, d);
        if crate::west::ours(self.kind) { return far * crate::west::relief(self.kind, p, d, rolling, peaks) }
        far * (rolling * smooth(6.0, 90.0, d) + peaks)
    }

    /// The Great Wall where the citadel is: level on top, a straight cutting for the climb, a quay at the foot.
    fn concord(&self, p: Vec2) -> f32 {
        let mut h = wall_height(p + self.at());
        let level = smooth(LIP - 8.0, LIP - 34.0, p.x.abs()).min(smooth(560.0, 470.0, p.y.abs()));
        h += (TOP - h) * level;
        let ramp = TOP + (QUAY - TOP) * ((-LIP - p.x) / FOOT).clamp(0.0, 1.0);
        if p.x < 0.0 && p.x > -LIP - FOOT - 1.0 {
            h += (ramp - h) * smooth(26.0, 11.0, p.y.abs());
        }
        // the quay's shelf, running out into a beach
        if p.x < -LIP - 60.0 {
            let shelf = QUAY - 0.07 * (-p.x - 640.0).max(0.0) * 2.4 - smooth(118.0, 175.0, p.y.abs() + (fbm(p / 24.0, 540) - 0.5) * 30.0) * 26.0;
            h = h.max(shelf.max(-24.0));
        }
        h
    }

    /// Where the first road is (x) at a height up the map: the middle of Ribhaven's street.
    pub fn street(&self, y: f32) -> f32 {
        let r = self.roads[0];
        r.windows(2).find(|s| y <= s[1].y).map_or(r[r.len() - 1].x, |s| s[0].x + (s[1].x - s[0].x) * smooth(s[0].y, s[1].y, y))
    }

    /// How far off the nearest road is, and the road's height there.
    pub fn road(&self, p: Vec2) -> (f32, f32) {
        // (and the tracks off it to the bases and camps)
        let (near, z) = self.way(p);
        (near.min(crate::camps::trodden(self, p) + 0.6).min(crate::wilds::trodden(self, p)), z)
    }

    pub fn way(&self, p: Vec2) -> (f32, f32) {
        let (mut near, mut z, mut sum) = (f32::MAX, 0.0, 0.0);
        for line in self.roads {
            for s in line.windows(2) {
                let (a, b) = (s[0].truncate(), s[1].truncate());
                let t = ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0.0, 1.0);
                let d = p.distance(a + (b - a) * t);
                near = near.min(d);
                // (all of them, the nearest much the most: where two legs meet at a bend there's no step between them)
                let w = 1.0 / (0.6 + d).powi(4);
                z += (s[0].z + (s[1].z - s[0].z) * t) * w;
                sum += w;
            }
        }
        (near, if sum > 0.0 { z / sum } else { 0.0 })
    }

    /// Metres outside the nearest building plot (below 0: on it).
    pub fn plot(&self, p: Vec2) -> f32 {
        self.plots.iter().map(|(c, r, _)| p.distance(*c) - r).fold(f32::MAX, f32::min).min(crate::camps::clear(self, p)).min(crate::south::laid(self, p)).min(crate::wilds::clear(self, p))
    }

    /// Too far out: which way is away (the current turns swimmers back).
    pub fn beyond(&self, p: Vec2) -> Option<Vec2> {
        if self.kind == Kind::Concord {
            // (and nobody walks off along the Wall's top yet)
            return if p.y.abs() > 655.0 { Some(Vec2::Y * p.y.signum()) } else if p.x.abs() > 735.0 { Some(Vec2::X * p.x.signum()) } else { None };
        }
        let q = p - self.mid();
        (q.length() > self.span() * 0.5 - 14.0).then(|| q.normalize())
    }
}

/// The seas there's a chart of: their names, the middle of the chart, and how far across it is.
// (nothing's put past 32768 from the middle of the world: beyond that a place is only known to 4 mm, and a walker catches on joints)
pub const SEAS: [(&str, Vec2, f32); 4] = [("The East Sea", v2(1000.0, -2400.0), 24800.0), ("The South Sea", v2(-900.0, -23400.0), 22600.0), ("The West Sea", v2(-28000.0, -2000.0), 22800.0), ("The North Sea", v2(-600.0, 26600.0), 22800.0)];

/// Which sea a place is in: the Wild Water's middle is the line between them (it runs all round the East Sea but the east of it).
pub fn sea_of(p: Vec2) -> usize {
    if p.x < -15200.0 { 2 } else if p.y > 13200.0 { 3 } else { (p.y < -11400.0) as usize }
}

/// The isle nearest a place in the world.
pub fn nearest(p: Vec2) -> usize {
    let off = |i: &Isle| p.distance(i.middle()) - i.span() * 0.5;
    (0..ISLES.len()).min_by(|&a, &b| off(&ISLES[a]).total_cmp(&off(&ISLES[b]))).unwrap_or(0)
}

// ---- The Great Wall ----

/// The Wall's middle line (x) at `y` in the world: straight at the citadel, winding away from it.
pub fn wall_line(y: f32) -> f32 {
    let far = y - ISLES[5].at().y;
    let k = smooth(650.0, 2600.0, far.abs());
    ISLES[5].at().x + k * ((fbm(Vec2::new(y / 2600.0, 3.3), 611) - 0.5) * 1500.0 + (far.abs() - 650.0).max(0.0) * 0.05)
}

/// Metres in from the edge of its top (below 0: down the cliffs).
pub fn wall_edge(p: Vec2) -> f32 {
    let far = smooth(420.0, 1100.0, (p.y - ISLES[5].at().y).abs());
    let side = if p.x > wall_line(p.y) { 7.0 } else { 0.0 };
    // buttresses and gullies
    let ribs = (fbm(Vec2::new(p.y / 210.0, side), 621) - 0.5) * (50.0 + 190.0 * far) + (noise(Vec2::new(p.y / 31.0, side + 0.5), 631) - 0.5) * 42.0 + (noise(Vec2::new(p.y / 12.0, side + 0.5), 641) - 0.5) * 12.0;
    LIP + ribs * 0.7 - (p.x - wall_line(p.y)).abs()
}

pub fn wall_height(p: Vec2) -> f32 {
    let d = wall_edge(p);
    let far = smooth(520.0, 1500.0, (p.y - ISLES[5].at().y).abs());
    // peaks along the top, away from the citadel
    let ridge = 1.0 - (fbm(Vec2::new(p.x / 420.0, p.y / 420.0), 651) * 2.0 - 1.0).abs();
    let top = TOP + far * (ridge * 330.0 - 130.0) * smooth(0.0, 260.0, d);
    if d >= 0.0 {
        return top;
    }
    // sheer, with two ledges
    let t = (-d / FOOT).clamp(0.0, 1.3);
    let ledge = |at: f32| smooth(at - 0.05, at, t) - smooth(at, at + 0.05, t);
    let fall = t + 0.035 * ledge(0.36 + 0.10 * noise(Vec2::new(p.y / 260.0, 0.5), 661)) - 0.03 * ledge(0.70);
    (TOP * (1.0 - fall)).max(-24.0)
}
