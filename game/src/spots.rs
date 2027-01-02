// (worked out from the roads: which way each looks, and where its track comes in)
pub static SPOTS: [Spot; 31] = [
    // Driftwood Isle
    Spot { isle: 0, what: What::Bandits, at: Vec2::new(68.0, -10.0), z: 7.1, r: 15.0, turn: -1.3171, from: Vec3::new(14.0, -24.0, 6.0) },
    // Greenmantle
    Spot { isle: 4, what: What::Bandits, at: Vec2::new(94.0, -170.0), z: 6.1, r: 16.0, turn: -2.1588, from: Vec3::new(35.8, -131.2, 14.2) },
    // Ribhaven
    Spot { isle: 13, what: What::Bandits, at: Vec2::new(-60.0, -13.0), z: 9.6, r: 16.0, turn: 1.5708, from: Vec3::new(8.9, -13.0, 6.2) },
    // Capstead
    Spot { isle: 17, what: What::Bandits, at: Vec2::new(60.0, -60.0), z: 7.5, r: 16.0, turn: -1.8568, from: Vec3::new(26.0, -50.0, 6.5) },
    // Port Halcyon
    Spot { isle: 6, what: What::Keep, at: Vec2::new(-118.0, -76.0), z: 6.2, r: 36.0, turn: 1.9468, from: Vec3::new(-42.0, -46.0, 11.0) },
    // Millers' Down
    Spot { isle: 7, what: What::Star, at: Vec2::new(104.0, -142.0), z: 7.6, r: 36.0, turn: -1.6775, from: Vec3::new(5.8, -131.5, 7.9) },
    // Brinefield
    Spot { isle: 12, what: What::Stockade, at: Vec2::new(100.0, 118.0), z: 3.3, r: 34.0, turn: -1.5708, from: Vec3::new(0.0, 118.0, 12.2) },
    // Sawtooth
    Spot { isle: 8, what: What::Den, at: Vec2::new(50.0, -94.0), z: 4.3, r: 15.0, turn: -2.3562, from: Vec3::new(26.0, -70.0, 7.9) },
    // Tanglefoot
    Spot { isle: 9, what: What::Den, at: Vec2::new(36.0, -156.0), z: 2.2, r: 17.0, turn: -1.5708, from: Vec3::new(0.0, -156.0, 2.1) },
    // Kitewind
    Spot { isle: 19, what: What::Star, at: Vec2::new(72.0, -96.0), z: 5.9, r: 36.0, turn: -1.4418, from: Vec3::new(-12.8, -107.0, 4.1) },
    // Thunderhead
    Spot { isle: 24, what: What::Keep, at: Vec2::new(96.0, -108.0), z: 6.7, r: 37.0, turn: -1.6921, from: Vec3::new(14.0, -98.0, 5.4) },
    // Steamstair
    Spot { isle: 27, what: What::Star, at: Vec2::new(126.0, -66.0), z: 3.6, r: 42.0, turn: -2.0491, from: Vec3::new(56.6, -30.0, 16.3) },
    // Glasshaven
    Spot { isle: 26, what: What::Stockade, at: Vec2::new(150.0, -78.0), z: 6.3, r: 35.0, turn: -1.7608, from: Vec3::new(11.8, -51.4, 7.3) },
    // Canebrake
    Spot { isle: 28, what: What::Bandits, at: Vec2::new(-44.0, -38.0), z: 8.9, r: 16.0, turn: 1.8158, from: Vec3::new(4.5, -25.9, 4.6) },
    // Rustholt
    Spot { isle: 32, what: What::Bandits, at: Vec2::new(38.0, -76.0), z: 10.0, r: 16.0, turn: -1.4181, from: Vec3::new(2.4, -81.5, 5.7) },
    // Waxwell
    Spot { isle: 30, what: What::Bandits, at: Vec2::new(52.0, -50.0), z: 7.9, r: 16.0, turn: -1.5708, from: Vec3::new(6.0, -50.0, 7.9) },
    // Stillwing
    Spot { isle: 29, what: What::Bandits, at: Vec2::new(36.0, 60.0), z: 13.2, r: 16.0, turn: -1.5708, from: Vec3::new(0.0, 60.0, 14.4) },
    // Larkspire
    Spot { isle: 25, what: What::Bandits, at: Vec2::new(48.0, -114.0), z: 6.0, r: 16.0, turn: -1.8158, from: Vec3::new(9.9, -104.5, 4.5) },
    // Doom Island
    Spot { isle: 35, what: What::Keep, at: Vec2::new(345.0, 84.0), z: 33.0, r: 36.0, turn: 0.0, from: Vec3::new(340.0, -12.0, 26.0) },
    // Old Paw
    Spot { isle: 39, what: What::Bandits, at: Vec2::new(60.0, -62.0), z: 7.0, r: 16.0, turn: -1.5351, from: Vec3::new(4.0, -64.0, 5.7) },
    // Bluedome
    Spot { isle: 41, what: What::Keep, at: Vec2::new(-116.0, -62.0), z: 7.0, r: 36.0, turn: 1.5708, from: Vec3::new(0.0, -62.0, 8.6) },
    // Whitepan
    Spot { isle: 46, what: What::Den, at: Vec2::new(54.0, -66.0), z: 3.9, r: 16.0, turn: -1.5708, from: Vec3::new(0.0, -66.0, 3.9) },
    // Gildvein
    Spot { isle: 47, what: What::Stockade, at: Vec2::new(-112.0, -60.0), z: 7.2, r: 34.0, turn: 1.5708, from: Vec3::new(-2.5, -60.0, 7.2) },
    // Nightsand
    Spot { isle: 49, what: What::Bandits, at: Vec2::new(58.0, -50.0), z: 5.4, r: 16.0, turn: -1.5708, from: Vec3::new(5.0, -50.0, 5.2) },
    // Noonstone
    Spot { isle: 51, what: What::Star, at: Vec2::new(-116.0, -60.0), z: 7.4, r: 36.0, turn: 1.5708, from: Vec3::new(0.0, -60.0, 7.0) },
    // Hearthhold
    Spot { isle: 53, what: What::Stockade, at: Vec2::new(-112.0, -60.0), z: 6.4, r: 34.0, turn: 1.5708, from: Vec3::new(-2.0, -60.0, 6.4) },
    // Glimmer
    Spot { isle: 54, what: What::Bandits, at: Vec2::new(58.0, -50.0), z: 6.5, r: 16.0, turn: -1.5708, from: Vec3::new(4.6, -50.0, 6.5) },
    // Frozen Wake
    Spot { isle: 57, what: What::Den, at: Vec2::new(54.0, -66.0), z: 3.5, r: 16.0, turn: -1.5708, from: Vec3::new(-0.7, -66.0, 3.5) },
    // Lanternpine
    Spot { isle: 58, what: What::Bandits, at: Vec2::new(58.0, -50.0), z: 8.3, r: 16.0, turn: -1.5708, from: Vec3::new(-4.6, -50.0, 8.3) },
    // Northlight
    Spot { isle: 59, what: What::Star, at: Vec2::new(-116.0, -60.0), z: 7.5, r: 36.0, turn: 1.5708, from: Vec3::new(-4.3, -60.0, 7.5) },
    // Sledgerun
    Spot { isle: 67, what: What::Den, at: Vec2::new(54.0, -66.0), z: 6.5, r: 16.0, turn: -1.5708, from: Vec3::new(-1.7, -66.0, 6.5) },
];
