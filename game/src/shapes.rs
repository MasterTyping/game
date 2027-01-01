//! 모형을 조립할 도형. 기본 도형의 크기는 모두 가로세로높이 1이고, GLB 부품은 게임의 미터 단위 그대로다.

use bytemuck::{Pod, Zeroable};
use glam::{Vec2, Vec3};
use image::RgbaImage;
use std::collections::HashMap;
use std::f32::consts::TAU;
use std::ops::{Range, RangeInclusive};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Vertex {
    pub position: Vec3,
    pub normal: Vec3,
    /// 인스턴스 색에 곱한다. 기본 도형은 흰색이다.
    pub color: Vec3,
    pub uv: Vec2,
    /// 텍스처 번호. 0은 흰색이다.
    pub layer: u32,
    /// 따라가는 뼈 넷과 그 비율. 뼈가 없는 도형은 쓰지 않는다.
    pub joints: [u8; 4],
    pub weights: [u8; 4],
}

/// 텍스처 한 변의 크기. 모두 같아야 한 묶음에 담긴다.
pub const TEXTURE_SIZE: u32 = 1024;

pub struct Meshes {
    pub vertices: Vec<Vertex>,
    /// `Shape` 순서대로 각 도형이 차지하는 정점.
    pub ranges: Vec<Range<u32>>,
    pub textures: Vec<RgbaImage>,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Shape {
    Box,
    Ball,
    Cylinder,
    /// 뾰족한 끝이 위를 향한다.
    Cone,
    /// 구멍이 위아래로 뚫린 고리.
    Ring,
    /// 각진 바위나 보석.
    Rock,
    /// 가는 선을 잇는 성긴 공. 많이 겹쳐 쓴다.
    Dab,
    /// 시작 화면의 성을 그린 판. 앞은 +z다.
    Plate,
    /// 화면을 채우는 유리구슬. `Ball`로는 둘레의 각이 보인다.
    Globe,
    /// 1P와, 변신한 고양이.
    One,
    Cat,
    /// 2P와, 변신한 새.
    Two,
    Bird,
    /// 이불 밖으로 나오는 두 사람의 머리와 깃, 벗어 둔 2P의 모자. 침상에 누웠을 때 쓴다.
    OneHead,
    TwoHead,
    TwoHat,
    Telescope,
    Backpack,
    Suitcase,
    Armchair,
    Woodlog,
    /// 물건을 놓는 면이 0.35, 바닥이 -0.5다.
    Stand,
    Banner,
    Coin,
    Key,
    /// 원점은 바닥이고, 유리구슬이 놓이는 자리는 높이 1.88, 반지름은 0.36이다.
    SavePost,
    /// 원점은 기둥에 매인 자리다. 흰 천이라 게임에서 색을 입힌다.
    SaveFlag,
    /// 뾰족한 홍예의 돌문틀. 안쪽 반너비가 1.2이고 뒤는 막혀 있다. 원점은 바닥에서 1.95 위다.
    Portal,
    /// 보스의 몸. 저마다의 뼈대를 따르고, 눈과 손에 든 것은 게임이 뼈에 붙인다.
    Palang,
    PalangFace,
    PalangHair,
    PalangArms,
    PalangGold,
    Jekkak,
    JekkakFace,
    JekkakEyes,
    JekkakEmber,
    JekkakStaff,
    JekkakNib,
    Golem,
    GolemCrystal,
    GolemCore,
    GolemCrown,
    /// 이펙트에 쓰는 푸른 결정과 금빛 결정. 한 변이 1인 상자를 채운다.
    Splinter,
    GoldSplinter,
    Thief,
    /// 도둑의 뼈대를 함께 쓴다.
    ThiefArmor,
    /// 목도리의 글자와 두 눈. 스스로 빛난다.
    ThiefRunes,
    ThiefEyes,
    /// 꼬마 구름에게서 벗겨지는 두건과 고양이 탈. 뼈 없이 쓴다.
    ThiefHood,
    /// 꼬마 구름
    Cloud,
    /// 아리 공주와, 보스들에게서 되찾아 걸친 것. 뼈대를 함께 쓴다.
    Ari,
    /// 얼굴과 긴 머리. 눈꺼풀, 눈썹, 입술까지 뼈를 따른다.
    AriHead,
    AriArms,
    /// 기본 적. 발밑이 -0.6이고, 저마다의 뼈대를 따른다. 정원, 태엽 탑, 수정 온실, 심장의 차례로 넷씩이다.
    Nature,
    FreshWater,
    Electricity,
    Energy,
    WarmFire,
    Steam,
    WildFire,
    Magma,
    SeaWater,
    Sand,
    Ice,
    Mineral,
    Air,
    Earth,
    Storm,
    Fog,
    /// 원점에서 도는 바람개비. 앞은 -z다.
    Pinwheel,
    WindKey,
    /// 높이 1인 흰 꽃잎. 뿌리가 아래다.
    Petal,
    Crown,
    HandMirror,
    ThiefWheel,
    /// 이를 뺀 반지름이 1인 흰 톱니바퀴. z축으로 돈다.
    Gear,
    /// 지름이 1쯤인 흰 잎 뭉치와 꽃. 꽃은 +z를 본다.
    Bush,
    Flower,
    Strawberry,
    Watermelon,
    /// 반지름이 1쯤인 커다란 흰 꽃. +z를 본다.
    Bloom,
    /// 모리. 바닥이 -1.22다.
    Mole,
    // 방을 채우는 소품. 원점은 바닥에 닿는 점이고 +z가 앞이다. 늘어뜨리는 것은 매달린 점이 원점이다.
    // 정원과 안뜰
    OakTree,
    Shrub,
    FernClump,
    GrassTuft,
    Wildflowers,
    Boulder,
    MossyLog,
    ClayPots,
    Barrels,
    HayCart,
    StoneLantern,
    BrokenColumn,
    VineCurtain,
    ToadstoolRing,
    IronFence,
    BeeHive,
    // 태엽 탑
    GearHeap,
    CrateStack,
    WorkBench,
    PipeCluster,
    SteamBoiler,
    SpringCoils,
    LampPost,
    CableSpool,
    OilCans,
    HangingChains,
    ValveWheel,
    DrawingEasel,
    PartsShelf,
    BrassVases,
    CoalPile,
    ClockCase,
    // 수정 온실
    CrystalCluster,
    CrystalSpire,
    GlassCloche,
    PlanterBox,
    GiantFern,
    LilyBasin,
    RoseTrellis,
    RootTangle,
    GlassLantern,
    CactusPots,
    PetalDrift,
    WateringCans,
    HangingBasket,
    GlowCaps,
    BrokenArch,
    VineSwag,
    // 성의 심장
    Candelabra,
    BookStacks,
    ElementJars,
    VelvetDrape,
    KnightBust,
    GildedUrn,
    CrackedPillar,
    Rubble,
    Orrery,
    ChainLamp,
    TreasureHeap,
    MirrorFrame,
    RugRolls,
    Reliquary,
    FloatingRocks,
    Relics,
    // 성의 고딕 건축. 원점은 벽의 겉면이고 +z가 앞이다. 자세한 것은 `assets/gothic.py`에 있다.
    Lancet,
    LancetGlass,
    Loops,
    LoopsGlass,
    Rose,
    RoseGlass,
    Buttress,
    ButtressHead,
    Pier,
    Capital,
    Plinth,
    Corbel,
    Crenel,
    Niche,
    Sconce,
    Gargoyle,
    Oriel,
    OrielGlass,
    Pennon,
    Gate,
    Chandelier,
    Flames,
    Ruin,
    Spire,
    Arcade,
    // 함께 쓰는 가구의 나머지. `assets/props.py`가 `Stand`부터의 것과 한 파일에 담는다.
    /// 왼쪽 문짝. 원점이 경첩이고 +x로 뻗는다. 오른쪽은 뒤집어 쓴다.
    DoorLeaf,
    /// `Portal`과 같은 자리에 놓는 잠긴 문의 빗장과 사슬, 문의 색을 입는 글자.
    DoorSeal,
    Runes,
    /// 뒷면이 z=0이고 앞으로 볼록하다.
    Gem,
    Star,
    /// 반지름 2인 바람구멍.
    Vent,
    // 상점의 물건. 원점은 `Stand`와 같다.
    Spyglass,
    Basket,
    Cake,
    Boots,
    // 층마다 함께 쓰는 장치와 발판. 원점과 크기는 `assets/devices.py`에 있다.
    PlateStone,
    PlateTracery,
    PlateGem,
    GateScreen,
    GateEnamel,
    GateStrap,
    LiftEdge,
    LiftCorner,
    LiftWorks,
    Foothold,
    Footmark,
    LeadedPane,
    IceCrest,
    MillDrum,
    BlindDoor,
    PadLeaf,
    VineStem,
    GemRound,
    GemBezel,
    SongBoard,
    SongBell,
    BellEnamel,
    Armillary,
    Debris,
    CageLamp,
    LampGlass,
    WellBucket,
    CordRope,
    CordChain,
    HookRing,
    RailTrack,
    RailStop,
    RailRod,
    ThornClump,
    IronCrate,
    CrateEnamel,
    /// 가운데가 원점인 먹구름 한 덩이. 1.8 x 1.4쯤이다.
    Thunderhead,
    // 정원과 안뜰의 기물. 크기와 원점은 `assets/courtyard.py`에 있다.
    HedgeRow,
    Bower,
    Trail,
    Bark,
    Root,
    Bough,
    Crag,
    Paver,
    Setts,
    GatePost,
    Fountain,
    Roundel,
    TowerDial,
    Pole,
    Streamer,
    Spears,
    YardLamp,
    Shaft,
    Sail,
    MillTower,
    Vane,
    Ribs,
    Sacks,
    Bale,
    Awning,
    Shelf,
    Rug,
    Litter,
    Alcove,
    // 태엽 탑의 건축과 기계. 제 크기로 나누어 담았으므로 쓸 때 곱한다. 크기는 `assets/dressing/clockwork.py`에 있다.
    ClockDial,
    DialMinute,
    DialHour,
    CogArched,
    CogFine,
    LongCase,
    CaseBob,
    RackBar,
    RackHead,
    Wainscot,
    CopperDuct,
    DuctEnd,
    CopperTank,
    CableSag,
    ApronPost,
    ApronArcade,
    ApronWheels,
    JoistEnd,
    BrassNosing,
    InlaidNote,
    InlaidClef,
    Parquet,
    WovenRug,
    DrumShaft,
    DrumBand,
    DrumPin,
    DrumBracket,
    BeltFrame,
    GreatBell,
    BellFrame,
    SlopeRail,
    RailPost,
    SwingRod,
    SwingAxle,
    // 수정 온실의 지도에 놓는 것. 축마다 원점에서 가장 먼 거리가 1이다. 본래 크기는 `crystal.rs`에 있다.
    Drape,
    CurtainRod,
    Tassel,
    SunRelief,
    MoonRelief,
    RoseInlay,
    LilyPads,
    Kerb,
    Jamb,
    LionSpout,
    Foam,
    Geode,
    Shard,
    Climber,
    GreatRose,
    Briar,
    WallTuft,
    Fanlight,
    FanlightGlass,
    Cresting,
    Bracket,
    LookingFrame,
    LookingFoot,
    Wing,
    // 심장과 옥좌의 석물과 쇠붙이. 원점과 크기는 `assets/dressing/ruins.py`에 있다.
    Balustrade,
    GemMount,
    Cornice,
    Isle,
    Claw,
    Turret,
    Medallion,
    Runner,
    Pages,
    Tapestry,
    Candles,
    Brazier,
    FallenChandelier,
    HighChair,
    HighSeat,
    Conduit,
    Cog,
    // `assets/devices.py`에 뒤늦게 더한 것
    FootholdPlain,
    FootholdMoss,
    RailLane,
    SeedBowl,
    WindLeaf,
    // `Drape`부터의 것과 한 파일에 담긴다. 크기도 `crystal.rs`에 있다.
    /// 이무깃돌의 물줄기. 원점은 입이다.
    WaterRibbon,
    /// 잔디밭의 옆면에 늘어진 풀과 드러난 갓돌. 원점은 윗모서리고 +z가 바깥이다.
    TurfFringe,
    Coping,
    // 방 바깥
    Footing,
    FootCorner,
    Broken,
    FarKeep,
    FarTower,
    FarBridge,
    FarWall,
    HedgeThin,
    // 원소 스킬의 장치. `assets/devices.py`에 있고 원점은 바닥이다.
    /// 숯의 윗면이 1.02다.
    FireBowl,
    /// 물이 0.62에서 1.02까지, 반지름 0.78로 찬다.
    WaterBasin,
    /// 바람개비를 1.75 높이의 0.12 앞에 꽂는다.
    VanePost,
    Stake,
    /// 2.2 x 3 x 2.2의 돌기둥. 원점은 가운데다.
    Menhir,
    MenhirRune,
    /// x로 2, 폭 2.4인 덩굴 다리 한 칸. 딛는 면이 0.175다.
    VineDeck,
    /// 2 x 2의 금. 벽의 겉면에 붙인다.
    Crack,
    /// 순서의 성물: 해, 첨탑, 초승달. 뒤의 셋은 같은 차례로 그 홈의 빛이다. 반지름은 0.9쯤이다.
    RelicSun,
    RelicSpire,
    RelicMoon,
    RelicSunGlow,
    RelicSpireGlow,
    RelicMoonGlow,
    /// 장치의 발치를 두른 새김돌과 그 글자. 바깥 반지름은 1.24다.
    SealRing,
    SealRune,
    /// 문에 박은 둥근 돌과 그 홈의 빛. 반지름은 1.1이고 +z를 본다.
    SigilWind,
    SigilWindGlow,
    SigilFire,
    SigilFireGlow,
    HookGlow,
    Nest,
    // 성 안의 벽과 천장. 원점과 크기는 `assets/dressing/hall.py`에 있다.
    /// 1 x 1의 벽. 원점은 가운데고 +z를 본다. `HallGreatFlames`까지는 앞에서만 보인다.
    HallSheet,
    HallLunette,
    HallBase,
    HallShaft,
    HallCapital,
    HallCorbel,
    HallWindow,
    HallGlass,
    HallArcade,
    HallTriforium,
    /// 여기부터 `HallGreatFlames`까지는 천장이라 원점이 꼭대기다.
    HallRibs,
    HallWeb,
    HallBroken,
    HallRing,
    HallPendant,
    HallGreatChandelier,
    HallGreatFlames,
    IronCandelabrum,
    CandelabrumFlames,
    HoodedStatue,
    Bookcase,
    /// `HallLunette`를 뺀 8 x 4.5의 네모. 원점과 앞이 `HallLunette`와 같고, 이것도 앞에서만 보인다.
    HallSpandrel,
    /// 바람 장수 달래와, 그 가게의 봉인을 뗀 단지와 봉인과 마른 우물. 발밑은 `Dallae`만 -1.22고 나머지는 0이다.
    Dallae,
    WindJar,
    JarCap,
    WellHead,
    /// 우물을 두른 바닥의 네 쪽 가운데 하나.
    WellPaving,
    // theatre.glb와 물길의 관
    TierA,
    TierB,
    TierC,
    TierBreak,
    TierPier,
    SeatStair,
    SeatBroken,
    BayHigh,
    BayTorn,
    BayLow,
    PropStump,
    Orchestra,
    WindRing,
    WindWheel,
    StoneBeast,
    ScreenBay,
    ScreenPortal,
    StreamTube,
    // 여기부터는 층마다의 칸이다. 제 칸의 끝에만 더하고, 차례는 제 `works.rs`의 `kits`와 같게 한다.
    // ---- 정원 ----
    // gallery.glb
    GalleryMid,
    GalleryTop,
    GalleryArch,
    GalleryWall,
    GalleryTorn,
    GalleryHigh,
    GalleryBroken,
    GalleryLow,
    GalleryShelf,
    GalleryWay,
    Viaduct,
    GalleryBastion,
    LoneTower,
    // drywell.glb
    WellRockL0,
    WellRockL1,
    WellRockL2,
    WellRockL3,
    WellRockM0,
    WellRockM1,
    WellRockM2,
    WellRockM3,
    WellRockS0,
    WellRockS1,
    WellRockS2,
    WellRockS3,
    WellPipe,
    WellShelfA,
    WellShelfB,
    WellShelfC,
    DrySide,
    WellBrow,
    WellLip,
    // yard.glb
    YardBasin,
    YardFountain,
    YardArm,
    YardArmBroken,
    YardCorner,
    YardTower,
    YardBed,
    YardTerraceE,
    YardTerraceW,
    // tree.glb
    TreeFoot,
    TreeMid,
    TreeTop,
    TreeLimb,
    TreeDeckA,
    TreeDeckB,
    TreeDeckS,
    TreeCrown,
    TreeKnot,
    TreeSocket,
    TreeBench,
    TreeBenchTorn,
    TreeHeave,
    // meadow.glb
    MeadowDownW,
    MeadowDownE,
    MeadowShelf,
    FlightRing,
    FlightShutter,
    FlightYoke,
    FlightRib,
    FlightRibTorn,
    FlightRope,
    // thistle.glb
    ThistleIsle0,
    ThistleIsle1,
    ThistleIsle2,
    ThistleIsle3,
    ThistleIsle4,
    ThistleIsle5,
    ThistleWayA,
    ThistleWayB,
    ThistlePier,
    RuinWallA,
    RuinWallB,
    RuinWallC,
    RuinLowA,
    RuinLowB,
    RuinWindow,
    RuinStub,
    ThistleGateway,
    RuinColumn,
    ThistlePod,
    ThistleSeed,
    ThistleFluff,
    ThistleCup,
    SweepPost,
    SweepArm,
    GiantThistleA,
    GiantThistleB,
    GiantThistleC,
    BriarBedA,
    BriarBedB,
    // mill.glb
    MillBackA,
    MillBackB,
    MillBackC,
    MillFlankA,
    MillFlankB,
    MillGround,
    MillCap,
    MillDeckA,
    MillDeckB,
    MillEnd,
    MillPier,
    MillBin,
    MillStones,
    MillShaft,
    MillSpur,
    MillBrake,
    MillSail,
    MillHub,
    // rampart.glb
    CastleRoofsA,
    CastleRoofsB,
    CastleLightsA,
    CastleLightsB,
    WallWalkA,
    WallWalkB,
    WallRib,
    WallTorn,
    CliffFoot,
    CliffKeep,
    GateFront,
    StarSill,
    GreatDrum,
    GreatCrown,
    EndGate,
    WindHill,
    NaveW,
    NaveE,
    ChoirW,
    ChoirE,
    ChoirDais,
    ChoirApse,
    ChoirPier,
    ChoirStub,
    NaveMound,
    ChoirSteps,
    FallenWall,
    ChoirScreen,
    ShaftWall,
    ShaftMass,
    WestFront,
    Aqueduct,
    ChoirStalls,
    ChoirRosette,
    ApseEnd,
    CourtYard,
    CourtCage,
    MillPostsA,
    MillPostsB,
    // 골짜기의 바퀴와 다리, 반쪽 열쇠, 매단 받침, 문장, 화로 기둥, 언덕의 단. 원점은 `gardenworks.py`에 있다.
    ValleyWheel,
    ValleyPier,
    KeyBow,
    KeyBowGlass,
    KeyBit,
    MillCradle,
    CrestTree,
    CrestRose,
    CrestThistle,
    CrestSails,
    CrestTower,
    FirePerch,
    HillSail,
    HillDeck,
    HillPennon,
    // 앞마당의 활주로. 원점은 `rail.py`에 있다.
    RailSpan,
    RailTorn,
    RailYoke,
    RailLeg,
    RailBeam,
    RailGrille,
    RailGallows,
    RailBeacon,
    // ---- 태엽 탑 ----
    /// 저울 우물의 모래시계. 앞의 여섯 가운데 `WellFoot`과 `WellPorch`만 원점이 바닥이고 나머지는 높이 30이다.
    WellSide,
    WellFoot,
    WellPorch,
    WellBack,
    GlassBowl,
    GlassNeck,
    GlassCrown,
    WellShelf,
    ScalePan,
    ScaleChain,
    ScaleRail,
    KeySeat,
    WellHammer,
    SandPlug,
    SandHeap,
    SandDune,
    /// 굽은 벽의 칸. 원점은 안쪽 면의 바닥이고 앞에서만 보인다.
    ArcWindow,
    ArcNiche,
    FoldTread,
    FoldShaft,
    NaveCog,
    CogFence,
    CogJamb,
    NavePier,
    NaveStub,
    NaveSill,
    FerryHub,
    FerryArms,
    FerryPlate,
    DialGlass,
    DialTrace,
    DialRim,
    DialLong,
    DialShort,
    DialCradle,
    DialPerch,
    DialPorch,
    DialStand,
    SwayArm,
    SwayCar,
    SwayBob,
    SwayGong,
    SwayTruss,
    SwayGauge,
    EscapeWheel,
    EscapeAnchor,
    ChimeBarrel,
    ChimeTread,
    ChimeRest,
    ChimeComb,
    ChimeLid,
    ChimeRim,
    ChimeLedge,
    ChimeCrown,
    ChimeSpring,
    ChimeFly,
    ChimeNote,
    PealBell,
    PealArm,
    PealGreat,
    PealFrame,
    PealYoke,
    PealGate,
    RoofGutter,
    RoofRidge,
    RoofBroad,
    RoofSpine,
    RoofSill,
    RoofParapet,
    RoofEnd,
    RoofBridge,
    RoofArch,
    EchoCat,
    EchoBird,
    EchoPlate,
    EchoPan,
    EchoEdge,
    EchoGate,
    EchoPier,
    EchoLeg,
    EchoBay,
    EchoLift,
    EchoDial,
    EchoHand,
    EchoAltar,
    EchoYoke,
    /// 여러 방과 째깍의 무대가 함께 쓰는 장치. Glass와 Heart와 Core는 흰 유리다.
    KeyIron,
    KeyGlass,
    KeyEars,
    KeyHorns,
    StripIron,
    StripGlass,
    CageIron,
    CageHeart,
    BarbIron,
    BarbGlass,
    SawIron,
    SandVeil,
    BombShell,
    BombCore,
    FaceOuter,
    FaceInner,
    FaceHub,
    FacePost,
    FaceCrown,
    FaceHand,
    // ---- 수정 온실 ----
    // falls.glb: 단과 벽의 원점은 단의 윗면이고, 눈은 +z를 본다.
    FallBasin,
    FallTerrace,
    FallDeck,
    FallLanding,
    FallLedge,
    FallShelf,
    FallStele,
    FallStone,
    FallGateWall,
    FallSluice,
    FallStair,
    FallLily,
    FallIsle,
    FallLid,
    FallIris,
    FallLantern,
    FallMirrorBase,
    FallMirror,
    FallGlass,
    EyeSetting,
    LampMoon,
    RosePetal,
    RosePetalVein,
    JetBasin,
    FallIcicles,
    MoonStone,
    MoonRing,
    Watcher,
    Visage,
    YardStoneA,
    YardStoneB,
    CurtainStoneA,
    CurtainStoneB,
    CurtainStoneC,
    GlassStone,
    RoseStoneA,
    RoseStoneB,
    RoseStoneC,
    UnderStoneA,
    UnderStoneB,
    Whale,
    WhaleTail,
    WhaleFin,
    UnderRim,
    RainStoneA,
    RainStoneB,
    RainStoneC,
    UnderStoneC,
    RainStoneD,
    RainStoneE,
    RainBay,
    RainPier,
    WellPane,
    WellGlass,
    CurtainArch,
    // ---- 성의 심장 ----
    /// 구르는 방. 테와 바늘과 뒷벽과 쇠 활의 원점은 굴대고, 바닥 셋은 윗면의 가운데다. 크기는 `assets/dressing/stump.py`에 있다.
    StumpTower,
    StumpHorns,
    StumpBack,
    StumpFlags,
    StumpPlanks,
    StumpPanels,
    StrikeDisc,
    VineRing,
    ToothRail,
    Causeway,
    BankDeck,
    BankLedge,
    ChapelRing,
    ChapelWhole,
    ChapelApse,
    ChapelFloor,
    ChapelIron,
    ChapelPorch,
    /// 뒤집히는 방과 눈의 다리를 막은 문. 크기는 `assets/dressing/manor.py`에 있다.
    ManorShell,
    ManorCross,
    ManorChapel,
    ManorLibrary,
    ManorKitchen,
    ManorChamber,
    ManorWalk,
    BreachDoor,
    /// 우물을 두른 고리의 난간과 도개교와 종.
    WellRail,
    WellLeaf,
    WellBell,
    /// 세 팔의 홀: 네거리, 통과 격자와 문벽, 쇠우리와 화덕 바닥, 국자 다리.
    ArmsHub,
    ArmsBarrel,
    ArmsGrate,
    ArmsPorch,
    ArmsCage,
    ArmsForge,
    ArmsLadle,
    /// 기운 앞마당: 돌판 둘, 널과 받침 기둥, 문루, 회랑의 홍예, 넘어진 탑.
    CourtPlate,
    CourtShard,
    CourtLeaf,
    CourtPivot,
    CourtGate,
    CourtPier,
    CourtSpire,
    /// 거꾸로 선 성: 궁륭의 밑면과 갈비, 위로 자란 기둥과 샹들리에, 머리 위의 바닥, 서쪽 회랑, 창살 벽, 문루, 첨탑, 굽이의 돌판.
    FlipVault,
    FlipRib,
    FlipColumn,
    FlipTree,
    FlipFloor,
    FlipGallery,
    FlipSluice,
    FlipHouse,
    FlipSpire,
    BendPad,
    /// 모형 성: 서재의 책장 벽과 길과 탁자, 작은 모형, 아홉 배로 커진 세 방, 미끄러지는 가구 넷, 거인의 책과 촛대와 책상.
    StudyBooks,
    StudyPorch,
    StudyTable,
    ModelMini,
    ModelGarden,
    ModelClock,
    ModelGlass,
    SlideRobe,
    SlideClocks,
    SlideBooks,
    SlidePots,
    GiantBooks,
    GiantCandle,
    GiantDesk,
    /// 돌아가는 길: 사슬에 매달린 회랑 바닥, 쓰러진 탑의 토막과 막힌 면과 금빛 문과 끝의 벽과 무거운 탑의 쇠, 본당의 바닥과 창과 유리와 천장과 테, 멎은 둥근 홍예.
    BankSlab,
    RollTower,
    RollPlug,
    RollHole,
    RollPorch,
    RollIron,
    NaveFloor,
    NaveFrame,
    NaveLight,
    NaveVault,
    NaveRib,
    NaveRing,
    /// 저마다 다른 속: 매달린 방의 뒷벽 다섯과 바퀴 창의 유리, 모자이크 탑과 유리 등탑과 그 유리, 구르는 방의 네 면과 그 유리와 핏줄과 모서리의 갈비, 화덕의 숯과 깨진 기름독, 갱의 탑 겉면.
    EyeOrgan,
    EyeCrypt,
    EyeHerbs,
    EyeWheel,
    EyeWheelGlass,
    EyeVault,
    RollMosaic,
    RollLantern,
    RollPane,
    DrumMeadow,
    DrumHouse,
    DrumHousePane,
    DrumDial,
    DrumVein,
    DrumVeinGlow,
    DrumHaunch,
    ForgeCoals,
    ForgeJar,
    ShaftFlank,
    // 원소 도둑의 섬들과 벽에 박은 등. 크기는 `assets/dressing/isles.py`에 있다.
    WindFlag,
    WindVein,
    RingFlag,
    RingVein,
    FireFlag,
    FireWall,
    FirePylon,
    RiverRock,
    StoneCollar,
    CollarVein,
    BridgeRail,
    BridgeVein,
    CagedEmber,
    // ---- 옥좌 ----
    // 긴 만찬장. 원점과 크기는 `assets/dressing/banquet.py`에 있다.
    BanquetTable,
    BanquetBreak,
    BanquetStub,
    BanquetLeg,
    BanquetLinen,
    StoneLeaf,
    SwingChair,
    HangingChain,
    StoneSled,
    GulfRail,
    PrintTile,
    PrintBoot,
    PrintSlipper,
    Trencher,
    FallenGoblet,
    Tapers,
    PhantomLeaf,
    PhantomChair,
    HushHerse,
    // 오르간 계단. 원점과 크기는 `assets/dressing/organ.py`에 있다.
    OrganStep,
    StoneTongue,
    OrganKey,
    HeartSlate,
    HeartBoard,
    OrganCase,
    OrganPipes,
    OrganDoor,
    OrganCrown,
    OrganCrest,
    OrganFoot,
    OrganConsole,
    HeartBellows,
    FallenPipe,
    // 듣는 방. 원점과 크기는 `assets/dressing/listen.py`에 있다.
    HallTier,
    HallWell,
    HallFlight,
    Listener,
    ListenerSlot,
    DroppedVeil,
    HallBay,
    HallGrate,
    SingingBowl,
    HallDrape,
    // ---- 안뜰 ----
    // 원점과 크기는 `assets/dressing/hub.py`에 있다.
    StairWest,
    StairEast,
    StairClock,
    StairCrystal,
    StairHighWest,
    StairHighEast,
    StairPeak,
    Bastion,
    Bartizan,
    BartizanFoot,
    BartizanRoof,
    Tribune,
    ChairGarden,
    ChairClock,
    ChairCrystal,
    ChairHeart,
    ChairThrone,
    ChairPlace,
    // ---- 가게 ----
    // shops.glb. 상의 자리는 `Stand`와 같고, 값표는 판의 가운데가 원점이며 말뚝이 2.05 밑까지 온다.
    CaskStand,
    RootStand,
    GearStand,
    SlateTag,
    FlipTag,
    CellarFloor,
    ClockFloor,
    DicePit,
    HaggleDie,
    CellarPier,
    Tun,
    ShopRib,
    ShopWeb,
    CellarWall,
    CellarNiche,
    PriceDial,
    PriceHand,
    DialLeaf,
    KeyPost,
    KeyRing,
    Bob,
    Hangyeol,
    FrostStand,
    FrostTag,
    RingFloor,
    FrostBay,
    FrostPane,
    FrostRib,
    LyingMirror,
    Shroud,
    OddChest,
    OddLid,
    OddTeeth,
    FrostFork,
    DebtStand,
    DebtTag,
    ProwFloor,
    PactDais,
    PactAltar,
    WaxHand,
    DeedSheet,
    DeedRod,
    VowWall,
    VowNiche,
    Seori,
    Geumeum,
    TrunkStand,
    ClaimTag,
    RobeFloor,
    ApseBay,
    ApseRib,
    RobeWall,
    LostCoat,
    CrestWind,
    CrestGear,
    CrestCrystal,
    CrestFlame,
    CrestCrown,
    LampCrane,
    PullCord,
    TagBunch,
    Maru,
    // arms.glb. 자리와 차례는 `assets/arms.py`에 있고, `arms::KIT`이 이 차례에 기댄다.
    Sword0, SwordGlow0, Sword1, SwordGlow1,
    Sword2, SwordGlow2, Sword3, SwordGlow3,
    Sword4, SwordGlow4, Sword5, SwordGlow5,
    Sword6, SwordGlow6, Sword7, SwordGlow7,
    Staff0, StaffGlow0, Staff1, StaffGlow1,
    Staff2, StaffGlow2, Staff3, StaffGlow3,
    Staff4, StaffGlow4, Staff5, StaffGlow5,
    Staff6, StaffGlow6, Staff7, StaffGlow7,
    // ---- 새 1층 ----
    // 원점과 크기는 `assets/scans/village.py`에 있다. 차례는 사진 모형, 잎(`VilTree`부터), 땅(`VilRidge0`부터)이다.
    VilHouse,
    VilBarn,
    VilCottage,
    VilStable,
    VilChurch,
    VilTower,
    VilWallHouse,
    VilDeck,
    VilRow,
    VilBucket,
    VilSling,
    VilPost,
    VilBrace,
    VilRail,
    VilWell,
    VilBarrel,
    VilTrough,
    VilBench,
    VilHay,
    VilAnvil,
    VilPot,
    VilWoodpile,
    VilGrave,
    VilCross,
    VilFence,
    VilCampfire,
    VilWheel,
    VilStoneEnd,
    VilStoneWall,
    VilStoneWallB,
    VilStoneHeap,
    VilFenceB,
    VilLogs,
    VilShrine,
    VilLamp,
    VilLampGlass,
    VilRocks,
    VilCrank,
    VilArch,
    VilLoad,
    VilGear,
    VilDeadTree,
    VilCastle,
    VilCastleLights,
    VilTree,
    VilTreeB,
    VilSapling,
    VilGrassA,
    VilGrassB,
    VilGrassC,
    VilHydrangea,
    VilLupin,
    VilDaisy,
    VilWeeds,
    VilIvy,
    VilRidge0,
    VilRidge1,
    VilRidge2,
    VilRidge3,
    VilRidge4,
    VilRidge5,
    VilRidge6,
    VilRidge7,
    VilCrag0,
    VilCrag1,
    VilCrag2,
    VilBoulder,
    VilCastleCrag,
    /// 창밖에 멀리 보이는 집과 나무. `assets/scans/village_far.py`가 가까이서 보는 것을 줄였다.
    VilHouseFar,
    VilBarnFar,
    VilCottageFar,
    VilStableFar,
    VilTreeFar,
    VilTreeBFar,
    VilYard,
    // 물계단
    GutShellLow,
    GutShellHigh,
    GutFoot,
    GutDoor,
    GutPlaza,
    GutLaneA,
    GutLaneB,
    GutFlyBend,
    GutHairpin,
    GutYardBend,
    GutWeir,
    GutLedge,
    GutStair,
    GutFlyer,
    GutGargoyle,
    GutGreat,
    GutWheel,
    GutStand,
    GutPost,
    GutBoard,
    GutSlot,
    // 그물 짓는 다락
    LoftNet,
    LoftScreen,
    LoftSides,
    LoftWall0,
    LoftWall1,
    LoftWall2,
    LoftWall3,
    LoftRoof0,
    LoftRoof1,
    LoftFloor,
    LoftArch,
    LoftDoor,
    LoftLanding,
    LoftDeck0,
    LoftDeck1,
    LoftDeck2,
    LoftDeck3,
    LoftDeck4,
    LoftFace,
    LoftFrame,
    LoftSill,
    LoftNetSmall,
    LoftNetHalf,
    LoftBale,
    LoftRoller,
    LoftLoops,
    LoftGloves0,
    LoftGloves1,
    LoftGloves2,
    FlyWay0,
    FlyWay1,
    FlyStub,
    FlyWay2,
    FlyWay3,
    FlyWay4,
    FlyWay5,
    FlyWay6,
    FlyRise,
    FlyApse0,
    FlyApse1,
    FlyApse2,
    FlyTerrace,
    FlyDrum,
    FlyYard,
    FlyTurret,
    FlyPinnacle,
    FlyGate,
    FlyMast,
    FlyGantry,
    FlyStand,
    FlySail,
    FlyGreat,
    RidgeRun0,
    RidgeRun1,
    RidgeRun2,
    RidgeRun3,
    RidgeRun4,
    RidgeRun5,
    RidgeRun6,
    RidgeRun7,
    RidgeRun8,
    RidgeRun9,
    RidgeRun10,
    RidgeRun11,
    RidgeHeapA,
    RidgeHeapB,
    RidgeBeam,
    RidgeGantry,
    RidgeLeaf,
    RidgeStand,
    RidgeYard,
    RidgePorch,
    RidgeKeep,
    RidgePile,
    RidgeSled,
    RidgeEave,
    RidgeKerb,
    RidgeFlue,
    RidgePier,
    RidgeStair,
    RidgeFloor,
    RidgeTable,
    RidgeShaft,
    RidgeLit,
    RidgeTube,
    // 시작 화면
    TitleHill,
    TitleRange,
    TitleCrane,
    TitleGate,
    TitleHook,
    TitlePane,
    // 너새. 저만의 뼈대를 따른다.
    NeosaeHead,
    Neosae,
    NeosaeWings,
    NeosaeNeedle,
    NeosaeReel,
    // 우물 마당.
    WellWall0,
    WellWall1,
    WellWall2,
    WellWall3,
    WellWindow,
    WellFloor,
    WellFlight,
    WellFlightB,
    WellWalk,
    WellWalkB,
    WellBalconyA,
    WellBalconyB,
    WellGallery,
    WellCrown,
    WellCover,
    WellTable,
    WellBowl,
    WellFull,
    WellStall,
    CastleSouth,
    CastleNorth,
    CastleNave,
    CastleCrane,
    CastleLights,
    WellLife0,
    WellLife1,
    WellLife2,
    WellLife3,
    WellPanes,
    WellCoat,
    WellWashA,
    WellWashB,
    WellBunk,
    WellBench,
    WellPool,
    WellWeight,
    WellBar,
    WellClimb,
    WellClimbB,
    WellRests,
    WellRestsB,
    WellBalconyC,
    WellCoverB,
    WellClapper,
    WellBalconyD,
    WellReach,
    WellReachB,
    WellStays,
    WellStaysB,
    WellCoverC,
    WellMendLead,
    WellMendGlass,
    WellTeeth,
    WellGiftLead,
    WellGiftGlass,
    /// 반짝의 발자국. +z가 앞이다.
    WellTread,
    /// 다섯째 계단이 얹힌 벽의 들보. 계단은 `WellClimb`의 것을 두 층 위에 놓는다.
    WellHolds,
    WellHoldsB,
    WellCoverD,
    /// 바닥의 문: 빗장을 지른 것과, 빗장을 들어내고 열어 둔 것.
    WellShut,
    WellAjar,
    /// 마을의 등에 씌우는 덮개. 원점은 불꽃의 자리다.
    WellHood,
    /// 밥상의 밤에 국을 부어 먹는 두 그릇과, 거기서 움직이는 것.
    WellDish,
    WellSoup,
    WellSpoon,
    WellLadle,
    WellCoverE,
    WellGate,
    WellRack,
    WellTag,
    WellLoaf,
    WellCreel,
    WellLift,
    WellWinch,
    WellWrap,
    // 칸은 여기까지다.
    // 여기부터는 `PACKS`에 담아 부를 때만 올린다. 늘 맨 끝이어야 한다.
    SeogiHead,
    Seogi,
    SeogiGear,
    SeogiLedger,
    SeogiMug,
    SeogiChest,
    JangyeoHead,
    Jangyeo,
    JangyeoGear,
    JangyeoBar,
    JangyeoKey,
    DangmokHead,
    Dangmok,
    DangmokGear,
    DangmokHammer,
    DangmokClapper,
    DangmokPlates,
    ByeotnwiHead,
    Byeotnwi,
    ByeotnwiGear,
    ByeotnwiStaff,
    ByeotnwiLamp,
    ByeotnwiRing,
    GrengHead,
    Greng,
    GrengGear,
    GrengSquare,
    GrengLoad,
    GrengLamp,
    GrengLampGlow,
    GrengPulley,
    // 두 사람의 허리등과 그것을 거는 쇠걸이
    LampArm,
    LampRound,
    LampRoundPane,
    LampSquare,
    LampSquarePane,
    // 허리등의 덮개. 같은 묶음의 둘째 파일이다
    CoverRound,
    CoverRoundSeam,
    CoverSquare,
    CoverSquareSeam,
    // 볕뉘가 버팀의 왼손에 새로 매는 부목과, 감다 만 무명
    Splint,
    Linen,
    // 새 2층의 종탑. 방마다 제 칸의 끝에만 더한다. 차례는 `belfry`의 그 방의 `PARTS`와 같아야 한다.
    // 모든 방이 함께 쓰는 것
    BelWall0,
    BelWall1,
    BelWall2,
    BelWall3,
    BelWallGate,
    BelDoor,
    BelOuter,
    BelOuterGate,
    BelParapet,
    BelLane,
    BelDeck,
    BelDeckB,
    BelDeckIn,
    BelDeckMid,
    BelBridge,
    BelTongue,
    BelTongueB,
    BelFlight,
    BelFlightB,
    BelStep,
    BelBeam,
    BelAxle,
    BelBell,
    BelYoke,
    BelWheel,
    BelKey,
    BelCrank,
    // 현관
    PorBankOut,
    PorBankIn,
    PorSill,
    PorFold,
    PorSole,
    PorHead,
    PorHeadB,
    PorShaft,
    PorSheave,
    PorGantry,
    PorElbow,
    PorGrille,
    PorThroat,
    PorCradle,
    PorRack,
    PorWeight,
    PorPost,
    PorBar,
    PorLime,
    PorLimeB,
    PorDado,
    // 저울 우물
    ScaPan,
    ScaRack,
    ScaScreen,
    ScaSill,
    ScaLadle,
    ScaMelt,
    ScaArm,
    ScaArmB,
    ScaFurnace,
    ScaGutter,
    ScaMoulds,
    ScaWindow,
    // 돌 켜는 통
    DruBarrel,
    DruTooth,
    DruToothB,
    DruShelf,
    DruComb,
    DruRail,
    DruWeight,
    DruCloth,
    DruClothB,
    DruSill,
    DruStoneL,
    DruStoneR,
    DruChisel,
    DruMaul,
    DruPost,
    DruShutter,
    DruTrack,
    DruStool,
    DruStoolNew,
    DruChips,
    DruLantern,
    // 당직 숙소
    LodUpper,
    LodLadder,
    LodFoot,
    LodBedUsed,
    LodBedMade,
    LodSplints,
    LodChair,
    LodStove,
    LodLocker,
    LodShelf,
    LodWindow,
    LodCage,
    LodGrate,
    LodGate,
    LodPost,
    LodPad,
    LodRim,
    LodTray,
    LodRopes,
    // 종탑과 내리막
    SloRoof,
    SloRoofB,
    SloHead,
    SloPier,
    PeaSaddle,
    PeaArm,
    PeaBracket,
    PeaRail,
    PeaPale,
    PeaBar,
    PeaGate,
    PeaFrame,
    PeaYoke,
    PeaYokeB,
    PeaShutter,
    PeaJamb,
    PeaHooks,
    PeaLouvre,
    SloSill,
    SloStack,
    SloGlass,
    SloPane,
    SloLeaf,
    SloMast,
    SloPlate,
    SloArch,
    // 당목의 무대
    DiaHub,
    DiaInner,
    DiaOuter,
    DiaOuterB,
    DiaPath,
    DiaKerb,
    DiaSill,
    DiaPier,
    DiaPost,
    DiaBell,
    DiaHand,
    DiaLog,
    DiaWeight,
    DiaTread,
    DiaLamp,
    DiaHour3,
    DiaHour6,
    DiaHour9,
    DiaHour12,
    // 새 3층의 유리홀. 방마다 제 칸의 끝에만 더한다. 차례는 `glass`의 그 방의 `PARTS`와 같아야 한다.
    // 모든 방이 함께 쓰는 것
    GlaWindowA,
    GlaWindowB,
    GlaWindowC,
    GlaPaneA,
    GlaPaneB,
    GlaPaneC,
    GlaLeaf,
    GlaLeafGlass,
    GlaWreck,
    GlaWreckGlass,
    GlaHeapA,
    GlaHeapGlassA,
    GlaHeapB,
    GlaHeapGlassB,
    GlaRose,
    GlaRoseGlass,
    GlaLock,
    GlaLens,
    GlaPlate,
    GlaLatch,
    GlaWeight,
    GlaStand,
    GlaMirror,
    GlaSilver,
    GlaGrille,
    GlaRail,
    GlaGrate,
    GlaLintel,
    GlaBay0,
    GlaBay1,
    GlaBay2,
    GlaTower,
    GlaCap,
    GlaDoor,
    GlaPlank0,
    GlaPlank1,
    GlaTimber,
    GlaBarge,
    // 방0 높은 회랑 (Gal)
    GalArch,
    GalBar,
    GalHooks,
    GalBack0,
    GalBack1,
    GalFoot,
    GalFront,
    GalBase,
    // 방1 조각 맞추는 방 (Puz)
    PuzDais,
    PuzRing,
    PuzLeafA,
    PuzLeafB,
    PuzAnchor,
    PuzShelf,
    PuzShards0,
    PuzShards1,
    PuzShards2,
    PuzShards3,
    PuzBench,
    PuzBenchGlass,
    PuzPicture,
    PuzPictureGlass,
    PuzCrate,
    PuzCrateGlass,
    PuzWheel,
    PuzSlot,
    PuzSpout,
    PuzLime0,
    PuzLime1,
    PuzBoarded,
    PuzDrape,
    // 방2 빗물 물길 (Flu)
    FluTrough,
    FluTroughB,
    FluTrestle,
    FluTie,
    FluStop,
    FluGuide,
    FluLatch,
    FluHook,
    FluWedge,
    FluPaddle,
    FluStake,
    FluLeafA,
    FluLeafB,
    FluHull,
    FluBow,
    FluGate,
    FluWall,
    FluWallB,
    FluJamb,
    FluCistern,
    FluRim,
    // 방3 계단 폭포 (Cas)
    CasTrough,
    CasPier,
    CasMouth,
    CasSluice,
    CasStub,
    CasTub,
    CasShutter,
    CasFrame,
    CasPlinth,
    CasCrown0,
    CasCrown1,
    CasHouse,
    CasPanes,
    CasRim,
    CasHood,
    // 방4 장미창 다리 (Ros)
    RosPier0,
    RosPier1,
    RosHead,
    RosTop,
    RosTread,
    RosPlinth,
    RosSlab,
    RosRoot0,
    RosRoot1,
    RosCreep,
    RosGable,
    RosLedge,
    RosBridge,
    RosLancet,
    RosArcade,
    RosHeap,
    RosPanes0,
    RosPanes1,
    RosPanes2,
    RosPanes3,
    RosPanes4,
    RosLeafL,
    RosLeafR,
    RosRoof,
    RosLantern,
    // 새 4층의 옛 성. 방마다 제 칸의 끝에만 더한다. 차례는 `keep`의 그 방의 `PARTS`와 같아야 한다.
    // 모든 방이 함께 쓰는 것
    KeeWall0,
    KeeWall1,
    KeeWall2,
    KeeWall3,
    KeeGate,
    KeeOuter,
    KeeOuterGate,
    KeePier,
    KeeLining,
    KeeRim,
    KeeFloor,
    KeeFlag0,
    KeeFlag1,
    KeeFlag2,
    KeeCurb0,
    KeeCurb1,
    KeePanel0,
    KeePanel1,
    KeeDoor,
    KeePortal,
    KeeAmber,
    KeeAmberGlass,
    KeeHook,
    KeeGrate,
    KeeVault,
    // 방0 먹줄 마당 (Cou)
    CouCross,
    CouLeaf,
    CouTrip,
    CouWeight,
    CouFace0,
    CouFace1,
    CouBack,
    CouCradle,
    CouRoller,
    CouHall,
    CouFrame,
    CouPawl,
    CouChalk,
    // 방1 천장 위 (Att)
    AttFace,
    AttCrib0,
    AttCrib1,
    AttCrib2,
    AttCrib3,
    AttCrib4,
    AttCrib5,
    AttCrib6,
    AttWest,
    AttEast,
    AttReel,
    AttCoil,
    AttPawl,
    AttCheek,
    AttSheave,
    AttSeat,
    AttTread,
    AttLamp,
    AttLampGlass,
    AttWeb,
    AttRib,
    AttRim0,
    AttRim1,
    // 방2 갈라진 고리 (Rin)
    RinLeaf,
    RinTread,
    RinFrame,
    RinPost0,
    RinPost1,
    RinWinch0,
    RinWinch1,
    RinDrum,
    RinPawl,
    RinChain,
    RinNiche,
    RinPier,
    RinSeat,
    RinPane,
    RinBent,
    RinRoof,
    RinSide0,
    RinSide1,
    RinHouse,
    RinLights,
    // 방3 모형 성 (Mod)
    ModTray,
    ModWalls,
    ModCords,
    ModCentring,
    ModCart,
    ModStack,
    ModTub,
    ModTemplate,
    ModChisel,
    ModOffcut,
    ModDish,
    ModWhet,
    ModCoal,
    ModCurl0,
    ModCurl1,
    ModTower,
    ModRim,
    ModStand,
    ModFloor,
    ModShelf,
    ModDrawing,
    ModTools,
    ModTent,
    ModCurtain,
    ModRuler,
    ModSide,
    // 방4 지하실 (Cel)
    CelMarks,
    CelVeil0,
    CelVeil1,
    CelVeil2,
    CelHeap,
    CelBed,
    CelBedFull,
    CelPeg0,
    CelPeg1,
    CelSplints,
    CelStool,
    CelTier1,
    CelTier2,
    CelTier3,
    CelSled,
    CelRamp,
    CelRail,
    CelFrame,
    CelHatch,
    CelLeafL,
    CelLeafR,
    CelBar,
    CelLime0,
    CelLime1,
    CelLime2,
    CelChunk,
    CelTorch,
    CelStaple,
    CelSprig,
    CelRose,
    CelTub,
    // 방5 밑둥 (Foo)
    FooSpur,
    FooPillar,
    FooBank0,
    FooBank1,
    FooTurn0,
    FooTurn1,
    FooHub,
    FooChar0,
    FooChar1,
    FooChar2,
    FooUnder,
    FooBurnt,
    FooRace0,
    FooRace1,
    FooWeir,
    FooRock,
    FooRing0,
    FooRing1,
    FooColumn,
    FooKeystone,
    FooBucket,
    // 첨탑의 공통 모형(`assets/scans/steeple.py`)
    SteWall0,
    SteWall1,
    SteWall2,
    SteDoor,
    SteSconce,
    SteSheave,
    SteBoard,
    SteRail,
    // 첨탑의 방마다의 모형. 차례가 `steeple::FILES`와 같아야 하니 저마다 제 줄 바로 밑에만 더한다.
    // 밥상: `ste_board.py`
    SteTopA0,
    SteTopA1,
    SteTopA2,
    SteTopB0,
    SteTopB1,
    SteTopB2,
    SteLeg,
    SteLatch,
    SteSack,
    SteCrumbs0,
    SteCrumbs1,
    SteCrumbs2,
    SteServe,
    SteOven,
    SteOvenDead,
    SteTruss,
    SteRoof0,
    SteRoof1,
    SteClere,
    SteGable,
    SteLedge0,
    SteLedge1,
    SteCoats,
    StePatch0,
    StePatch1,
    StePatch2,
    // 계단: `ste_stair.py`
    StePillar0,
    StePillar1,
    StePillar2,
    SteBracket0,
    SteBracket1,
    StePanel0,
    StePanel1,
    SteSlot,
    SteCathead,
    SteCleft,
    SteDrape,
    SteSpares,
    SteHeart,
    SteShaft0,
    SteShaft1,
    SteShaft2,
    // 등의 방: `ste_hush.py`
    SteLampBody,
    SteLampPane,
    SteCover0,
    SteCover1,
    SteCover2,
    SteCover3,
    SteHanger,
    StePlate,
    SteBed,
    SteTreadle,
    SteLever,
    SteFlap,
    SteFloor0,
    SteFloor1,
    SteCone0,
    SteCone1,
    SteQuilt0,
    SteQuilt1,
    SteQuilt2,
    SteCurtain,
    SteVigil,
    SteSpare,
    SteJige,
    SteDawn,
    // 바깥 나선: `ste_wind.py`
    SteSkin0,
    SteSkin1,
    SteSkin2,
    SteSpire,
    SteCap,
    StePost,
    SteVale,
    SteCot0,
    SteCot1,
    SteCot2,
    SteCopse0,
    SteCopse1,
    // 무대: `ste_stage.py`
    SteCourt,
    SteTower0,
    SteTower1,
    SteTower2,
    SteSpire0,
    SteSpire1,
    SteSpire2,
    SteSpire3,
    SteSpireGlass,
    SteRib,
    SteLand0,
    SteLand1,
    SteLand2,
    SteStore0,
    SteStore1,
    SteStore2,
    SteSpan0,
    SteSpan1,
    SteRoof,
    SteWing,
    SteWingHatch,
    SteLid,
    SteSteps,
    SteTurret,
    SteNet,
    // 남탑 꼭대기의 모형. 차례가 `summit::FILES`와 같아야 하니 저마다 제 줄 바로 밑에만 더한다.
    // summit/ramp.rs
    SumWall0,
    SumWall1,
    SumWall2,
    SumWall3,
    SumWall4,
    SumWall5,
    SumWall6,
    SumWall7,
    SumLedge,
    SumBay,
    SumWay0,
    SumWay1,
    SumWay2,
    SumWay3,
    SumWay4,
    SumBroken0,
    SumBroken1,
    SumBroken2,
    SumStub0,
    SumStub1,
    SumStub2,
    SumShed,
    SumCage,
    // summit/vale.rs
    SumNear0,
    SumNear1,
    SumNear2,
    SumNear3,
    SumFar0,
    SumFar1,
    SumFar2,
    SumFar3,
    SumFar4,
    SumFar5,
    SumFar6,
    SumFar7,
    SumWoods,
    SumChurch,
    SumHalls,
    SumShaft,
    // summit/crane.rs
    SumRib,
    SumRing,
    SumCentre,
    SumStrut,
    SumDeck,
    SumHead,
    SumMast,
    SumArm,
    SumWinch,
    SumSpool,
    SumCrank,
    SumReel,
    SumCrab,
    SumTrestle,
    SumCoil,
    SumPawl,
    SumWeight,
    SumStone,
    SumHeart,
    SumBasket,
    SumLeaf,
    // summit/stair.rs
    SumStep0,
    SumStep1,
    SumStep2,
    SumStep3,
    SumBay0,
    SumBay1,
    SumBay2,
    SumBay3,
    SumBay4,
    SumBay5,
    SumBay6,
    SumNook0,
    SumNook1,
    SumPier,
    SumProp,
    SumFloor,
    SumGate,
    SumPort,
    SumSlit,
    SumDome,
    SumDoor,
    SumPack,
    SumKit,
    SumNet,
}

/// 앞에서만 보이는 벽과 천장. `ROOF`는 그 가운데 천장이다.
pub const SHELL: Shell = Shell;
pub struct Shell;

impl Shell {
    pub fn contains(&self, shape: &u32) -> bool {
        (Shape::HallSheet as u32..=Shape::HallGreatFlames as u32).contains(shape) || [Shape::HallSpandrel, Shape::ArcWindow, Shape::ArcNiche].iter().any(|s| *s as u32 == *shape)
    }
}

pub const ROOF: RangeInclusive<u32> = Shape::HallRibs as u32..=Shape::HallGreatFlames as u32;

const ALL: [Shape; 9] = [Shape::Box, Shape::Ball, Shape::Cylinder, Shape::Cone, Shape::Ring, Shape::Rock, Shape::Dab, Shape::Plate, Shape::Globe];
/// `ALL`에 차례로 이어지는 `Shape`와, GLB 안에서 그 부품의 이름.
const HEROES: [(Shape, &str, &[u8]); 4] = [(Shape::One, "One", ONE), (Shape::Cat, "Cat", CAT), (Shape::Two, "Two", TWO), (Shape::Bird, "Bird", BIRD)];
pub const ONE: &[u8] = include_bytes!("../assets/fab/one.glb");
pub const CAT: &[u8] = include_bytes!("../assets/fab/cat.glb");
pub const TWO: &[u8] = include_bytes!("../assets/fab/two.glb");
pub const BIRD: &[u8] = include_bytes!("../assets/fab/bird.glb");
const CAMP: [(Shape, &str); 5] = [
    (Shape::Telescope, "SM_Telescope"),
    (Shape::Backpack, "SM_Backpack"),
    (Shape::Suitcase, "SM_Suitcase_01"),
    (Shape::Armchair, "SM_Armchair"),
    (Shape::Woodlog, "SM_Woodlog_02"),
];
const PROPS: [(Shape, &str); 7] = [
    (Shape::Stand, "Stand"),
    (Shape::Banner, "Banner"),
    (Shape::Coin, "Coin"),
    (Shape::Key, "Key"),
    (Shape::SavePost, "SavePost"),
    (Shape::SaveFlag, "SaveFlag"),
    (Shape::Portal, "Portal"),
];
const FITTINGS: [(Shape, &str); 10] = [
    (Shape::DoorLeaf, "DoorLeaf"),
    (Shape::DoorSeal, "DoorSeal"),
    (Shape::Runes, "Runes"),
    (Shape::Gem, "Gem"),
    (Shape::Star, "Star"),
    (Shape::Vent, "Vent"),
    (Shape::Spyglass, "Spyglass"),
    (Shape::Basket, "Basket"),
    (Shape::Cake, "Cake"),
    (Shape::Boots, "Boots"),
];
const ACTORS: [(Shape, &str, &[u8]); 26] = [
    (Shape::Palang, "Palang", PALANG),
    (Shape::PalangFace, "PalangFace", PALANG),
    (Shape::PalangHair, "PalangHair", PALANG),
    (Shape::PalangArms, "PalangArms", PALANG),
    (Shape::PalangGold, "PalangGold", PALANG),
    (Shape::Jekkak, "Jekkak", JEKKAK),
    (Shape::JekkakFace, "JekkakFace", JEKKAK),
    (Shape::JekkakEyes, "JekkakEyes", JEKKAK),
    (Shape::JekkakEmber, "JekkakEmber", JEKKAK),
    (Shape::JekkakStaff, "JekkakStaff", JEKKAK),
    (Shape::JekkakNib, "JekkakNib", JEKKAK),
    (Shape::Golem, "Golem", GOLEM),
    (Shape::GolemCrystal, "GolemCrystal", GOLEM),
    (Shape::GolemCore, "GolemCore", GOLEM),
    (Shape::GolemCrown, "GolemCrown", GOLEM),
    (Shape::Splinter, "Splinter", GOLEM),
    (Shape::GoldSplinter, "GoldSplinter", GOLEM),
    (Shape::Thief, "Thief", THIEF),
    (Shape::ThiefArmor, "ThiefArmor", THIEF),
    (Shape::ThiefRunes, "ThiefRunes", THIEF),
    (Shape::ThiefEyes, "ThiefEyes", THIEF),
    (Shape::ThiefHood, "ThiefHood", THIEF),
    (Shape::Cloud, "Cloud", CLOUD),
    (Shape::Ari, "Ari", ARI),
    (Shape::AriHead, "AriHead", ARI),
    (Shape::AriArms, "AriArms", ARI),
];
pub const PALANG: &[u8] = include_bytes!("../assets/palang.glb");
pub const JEKKAK: &[u8] = include_bytes!("../assets/jekkak.glb");
pub const GOLEM: &[u8] = include_bytes!("../assets/golem.glb");
pub const THIEF: &[u8] = include_bytes!("../assets/thief.glb");
pub const CLOUD: &[u8] = include_bytes!("../assets/cloud.glb");
pub const ARI: &[u8] = include_bytes!("../assets/ari.glb");
pub const NEOSAE: &[u8] = include_bytes!("../assets/neosae.glb");
/// 부를 때만 따로 올리는 묶음. 앞의 다섯은 `sim::folk::Who`의 차례고, 그다음은 허리등과 층마다의 벌이다. 안에서는 `Shape`의 차례와 같다.
type Files = &'static [(&'static [u8], &'static [(Shape, &'static str)])];
pub static PACKS: [Files; 11] = [
    &[(include_bytes!("../assets/seogi.glb"), &[
        (Shape::SeogiHead, "SeogiHead"),
        (Shape::Seogi, "Seogi"),
        (Shape::SeogiGear, "SeogiGear"),
        (Shape::SeogiLedger, "SeogiLedger"),
        (Shape::SeogiMug, "SeogiMug"),
        (Shape::SeogiChest, "SeogiChest"),
    ])],
    &[(include_bytes!("../assets/jangyeo.glb"), &[
        (Shape::JangyeoHead, "JangyeoHead"),
        (Shape::Jangyeo, "Jangyeo"),
        (Shape::JangyeoGear, "JangyeoGear"),
        (Shape::JangyeoBar, "JangyeoBar"),
        (Shape::JangyeoKey, "JangyeoKey"),
    ])],
    &[(include_bytes!("../assets/dangmok.glb"), &[
        (Shape::DangmokHead, "DangmokHead"),
        (Shape::Dangmok, "Dangmok"),
        (Shape::DangmokGear, "DangmokGear"),
        (Shape::DangmokHammer, "DangmokHammer"),
        (Shape::DangmokClapper, "DangmokClapper"),
        (Shape::DangmokPlates, "DangmokPlates"),
    ])],
    &[(include_bytes!("../assets/byeotnwi.glb"), &[
        (Shape::ByeotnwiHead, "ByeotnwiHead"),
        (Shape::Byeotnwi, "Byeotnwi"),
        (Shape::ByeotnwiGear, "ByeotnwiGear"),
        (Shape::ByeotnwiStaff, "ByeotnwiStaff"),
        (Shape::ByeotnwiLamp, "ByeotnwiLamp"),
        (Shape::ByeotnwiRing, "ByeotnwiRing"),
    ])],
    &[(include_bytes!("../assets/greng.glb"), &[
        (Shape::GrengHead, "GrengHead"),
        (Shape::Greng, "Greng"),
        (Shape::GrengGear, "GrengGear"),
        (Shape::GrengSquare, "GrengSquare"),
        (Shape::GrengLoad, "GrengLoad"),
        (Shape::GrengLamp, "GrengLamp"),
        (Shape::GrengLampGlow, "GrengLampGlow"),
        (Shape::GrengPulley, "GrengPulley"),
    ])],
    &[(include_bytes!("../assets/scans/lamps.glb"), &[
        (Shape::LampArm, "LampArm"),
        (Shape::LampRound, "LampRound"),
        (Shape::LampRoundPane, "LampRoundPane"),
        (Shape::LampSquare, "LampSquare"),
        (Shape::LampSquarePane, "LampSquarePane"),
    ]), (include_bytes!("../assets/scans/covers.glb"), &[
        (Shape::CoverRound, "CoverRound"),
        (Shape::CoverRoundSeam, "CoverRoundSeam"),
        (Shape::CoverSquare, "CoverSquare"),
        (Shape::CoverSquareSeam, "CoverSquareSeam"),
        (Shape::Splint, "Splint"),
        (Shape::Linen, "Linen"),
    ])],
    crate::belfry::FILES,
    crate::glass::FILES,
    crate::keep::FILES,
    crate::steeple::FILES,
    crate::summit::FILES,
];
/// `PACKS`에서 허리등의 자리.
pub const LAMPS: usize = 5;
/// `PACKS`에서 종탑의 자리.
pub const BELFRY: usize = 6;
/// `PACKS`에서 유리홀의 자리.
pub const GLASS: usize = 7;
/// `PACKS`에서 옛 성의 자리.
pub const KEEP: usize = 8;
/// `PACKS`에서 첨탑의 자리.
pub const STEEPLE: usize = 9;
/// `PACKS`에서 남탑 꼭대기의 자리.
pub const SUMMIT: usize = 10;
/// 늘 올려 두는 도형의 수. 뒤의 것은 모두 `PACKS`에 있다.
pub const COMMON: usize = Shape::SeogiHead as usize;

/// 도형이 담긴 묶음과 그 안의 번호. 늘 올려 두는 도형이면 없다.
pub fn packed(shape: u32) -> Option<(usize, usize)> {
    let mut n = (shape as usize).checked_sub(COMMON)?;
    (0..PACKS.len()).position(|p| { let mine = n < size(p); if !mine { n -= size(p); } mine }).map(|pack| (pack, n))
}

/// `n`번째 묶음의 도형 수.
pub fn size(n: usize) -> usize {
    PACKS[n].iter().map(|f| f.1.len()).sum()
}

/// `n`번째 묶음을 읽는다. 오래 걸리므로 렌더러는 따로 떼어 부른다.
pub fn pack(n: usize) -> Meshes {
    // 0번 장은 여기서도 흰색이다. 그림이 없는 면이 읽는다.
    let (mut vertices, mut textures) = (vec![], vec![RgbaImage::from_pixel(TEXTURE_SIZE, TEXTURE_SIZE, image::Rgba([255; 4]))]);
    let mut shared = HashMap::new();
    // 파일이 하나인 묶음은 빌려줄 데가 없다.
    let many = PACKS[n].len() > 1;
    let ranges = PACKS[n].iter().flat_map(|(glb, parts)| borrow(&mut vertices, &mut textures, many.then_some(&mut shared), glb, parts)).collect();
    Meshes { vertices, ranges, textures }
}

/// 기본 적의 모형과 뼈대. 층마다 GLB 하나고, 차례는 `critters::Species`와 같다.
pub const CRITTERS: [(&[u8], [(Shape, &str); 4]); 4] = [
    (include_bytes!("../assets/critters/garden.glb"), [(Shape::Nature, "Nature"), (Shape::FreshWater, "FreshWater"), (Shape::Electricity, "Electricity"), (Shape::Energy, "Energy")]),
    (include_bytes!("../assets/critters/clock.glb"), [(Shape::WarmFire, "WarmFire"), (Shape::Steam, "Steam"), (Shape::WildFire, "WildFire"), (Shape::Magma, "Magma")]),
    (include_bytes!("../assets/critters/crystal.glb"), [(Shape::SeaWater, "SeaWater"), (Shape::Sand, "Sand"), (Shape::Ice, "Ice"), (Shape::Mineral, "Mineral")]),
    (include_bytes!("../assets/critters/heart.glb"), [(Shape::Air, "Air"), (Shape::Earth, "Earth"), (Shape::Storm, "Storm"), (Shape::Fog, "Fog")]),
];
const BOSSES: [(Shape, &str); 13] = [
    (Shape::Pinwheel, "Pinwheel"),
    (Shape::WindKey, "WindKey"),
    (Shape::Petal, "Petal"),
    (Shape::Crown, "Crown"),
    (Shape::HandMirror, "HandMirror"),
    (Shape::ThiefWheel, "ThiefWheel"),
    (Shape::Gear, "Gear"),
    (Shape::Bush, "Bush"),
    (Shape::Flower, "Flower"),
    (Shape::Strawberry, "Strawberry"),
    (Shape::Watermelon, "Watermelon"),
    (Shape::Bloom, "Bloom"),
    (Shape::Mole, "Mole"),
];

// shortcut: 예전 시작 화면의 그림이다, 이제 아무도 그리지 않으므로 옛 게임을 치울 때 셰이더의 밤과 함께 뺀다
/// 예전 시작 화면의 성. 달빛, 횃불, 번개만 켜고 따로 그린 그림이며 `assets/castle.py`로 만든다.
const PLATES: [&[u8]; 3] = [include_bytes!("../assets/title/moon.png"), include_bytes!("../assets/title/torch.jpg"), include_bytes!("../assets/title/bolt.jpg")];
const PLATE_LAYER: u32 = 7;
/// 판의 네 조각. 멀리서 줄여 읽어도 이음매가 없게 이웃과 16픽셀씩 겹친다.
const TILES: [(u32, u32); 4] = [(0, 0), (1, 0), (0, 1), (1, 1)];
const TILE_STEP: u32 = TEXTURE_SIZE - 16;

/// 층 하나의 소품 파일과, 그 안의 모형 열여섯.
type Kit = (&'static [u8], [(Shape, &'static str); 16]);

/// `BOSSES`에 이어지는 소품. 층마다 GLB 하나다.
pub const DRESSING: [Kit; 4] = [
    (include_bytes!("../assets/dressing/garden.glb"), [
        (Shape::OakTree, "OakTree"),
        (Shape::Shrub, "Shrub"),
        (Shape::FernClump, "FernClump"),
        (Shape::GrassTuft, "GrassTuft"),
        (Shape::Wildflowers, "Wildflowers"),
        (Shape::Boulder, "Boulder"),
        (Shape::MossyLog, "MossyLog"),
        (Shape::ClayPots, "ClayPots"),
        (Shape::Barrels, "Barrels"),
        (Shape::HayCart, "HayCart"),
        (Shape::StoneLantern, "StoneLantern"),
        (Shape::BrokenColumn, "BrokenColumn"),
        (Shape::VineCurtain, "VineCurtain"),
        (Shape::ToadstoolRing, "ToadstoolRing"),
        (Shape::IronFence, "IronFence"),
        (Shape::BeeHive, "BeeHive"),
    ]),
    (include_bytes!("../assets/dressing/clock.glb"), [
        (Shape::GearHeap, "GearHeap"),
        (Shape::CrateStack, "CrateStack"),
        (Shape::WorkBench, "WorkBench"),
        (Shape::PipeCluster, "PipeCluster"),
        (Shape::SteamBoiler, "SteamBoiler"),
        (Shape::SpringCoils, "SpringCoils"),
        (Shape::LampPost, "LampPost"),
        (Shape::CableSpool, "CableSpool"),
        (Shape::OilCans, "OilCans"),
        (Shape::HangingChains, "HangingChains"),
        (Shape::ValveWheel, "ValveWheel"),
        (Shape::DrawingEasel, "DrawingEasel"),
        (Shape::PartsShelf, "PartsShelf"),
        (Shape::BrassVases, "BrassVases"),
        (Shape::CoalPile, "CoalPile"),
        (Shape::ClockCase, "ClockCase"),
    ]),
    (include_bytes!("../assets/dressing/crystal.glb"), [
        (Shape::CrystalCluster, "CrystalCluster"),
        (Shape::CrystalSpire, "CrystalSpire"),
        (Shape::GlassCloche, "GlassCloche"),
        (Shape::PlanterBox, "PlanterBox"),
        (Shape::GiantFern, "GiantFern"),
        (Shape::LilyBasin, "LilyBasin"),
        (Shape::RoseTrellis, "RoseTrellis"),
        (Shape::RootTangle, "RootTangle"),
        (Shape::GlassLantern, "GlassLantern"),
        (Shape::CactusPots, "CactusPots"),
        (Shape::PetalDrift, "PetalDrift"),
        (Shape::WateringCans, "WateringCans"),
        (Shape::HangingBasket, "HangingBasket"),
        (Shape::GlowCaps, "GlowCaps"),
        (Shape::BrokenArch, "BrokenArch"),
        (Shape::VineSwag, "VineSwag"),
    ]),
    (include_bytes!("../assets/dressing/heart.glb"), [
        (Shape::Candelabra, "Candelabra"),
        (Shape::BookStacks, "BookStacks"),
        (Shape::ElementJars, "ElementJars"),
        (Shape::VelvetDrape, "VelvetDrape"),
        (Shape::KnightBust, "KnightBust"),
        (Shape::GildedUrn, "GildedUrn"),
        (Shape::CrackedPillar, "CrackedPillar"),
        (Shape::Rubble, "Rubble"),
        (Shape::Orrery, "Orrery"),
        (Shape::ChainLamp, "ChainLamp"),
        (Shape::TreasureHeap, "TreasureHeap"),
        (Shape::MirrorFrame, "MirrorFrame"),
        (Shape::RugRolls, "RugRolls"),
        (Shape::Reliquary, "Reliquary"),
        (Shape::FloatingRocks, "FloatingRocks"),
        (Shape::Relics, "Relics"),
    ]),
];

const GOTHIC: [(Shape, &str); 25] = [
    (Shape::Lancet, "Lancet"),
    (Shape::LancetGlass, "LancetGlass"),
    (Shape::Loops, "Loops"),
    (Shape::LoopsGlass, "LoopsGlass"),
    (Shape::Rose, "Rose"),
    (Shape::RoseGlass, "RoseGlass"),
    (Shape::Buttress, "Buttress"),
    (Shape::ButtressHead, "ButtressHead"),
    (Shape::Pier, "Pier"),
    (Shape::Capital, "Capital"),
    (Shape::Plinth, "Plinth"),
    (Shape::Corbel, "Corbel"),
    (Shape::Crenel, "Crenel"),
    (Shape::Niche, "Niche"),
    (Shape::Sconce, "Sconce"),
    (Shape::Gargoyle, "Gargoyle"),
    (Shape::Oriel, "Oriel"),
    (Shape::OrielGlass, "OrielGlass"),
    (Shape::Pennon, "Pennon"),
    (Shape::Gate, "Gate"),
    (Shape::Chandelier, "Chandelier"),
    (Shape::Flames, "Flames"),
    (Shape::Ruin, "Ruin"),
    (Shape::Spire, "Spire"),
    (Shape::Arcade, "Arcade"),
];
/// 방 바깥의 축대와 먼 성. `outside.rs`가 놓는다.
const OUTSIDE: [(Shape, &str); 7] = [
    (Shape::Footing, "Footing"),
    (Shape::FootCorner, "FootCorner"),
    (Shape::Broken, "Broken"),
    (Shape::FarKeep, "FarKeep"),
    (Shape::FarTower, "FarTower"),
    (Shape::FarBridge, "FarBridge"),
    (Shape::FarWall, "FarWall"),
];

const COURTYARD: [(Shape, &str); 29] = [
    (Shape::HedgeRow, "HedgeRow"),
    (Shape::Bower, "Bower"),
    (Shape::Trail, "Trail"),
    (Shape::Bark, "Bark"),
    (Shape::Root, "Root"),
    (Shape::Bough, "Bough"),
    (Shape::Crag, "Crag"),
    (Shape::Paver, "Paver"),
    (Shape::Setts, "Setts"),
    (Shape::GatePost, "GatePost"),
    (Shape::Fountain, "Fountain"),
    (Shape::Roundel, "Roundel"),
    (Shape::TowerDial, "TowerDial"),
    (Shape::Pole, "Pole"),
    (Shape::Streamer, "Streamer"),
    (Shape::Spears, "Spears"),
    (Shape::YardLamp, "YardLamp"),
    (Shape::Shaft, "Shaft"),
    (Shape::Sail, "Sail"),
    (Shape::MillTower, "MillTower"),
    (Shape::Vane, "Vane"),
    (Shape::Ribs, "Ribs"),
    (Shape::Sacks, "Sacks"),
    (Shape::Bale, "Bale"),
    (Shape::Awning, "Awning"),
    (Shape::Shelf, "Shelf"),
    (Shape::Rug, "Rug"),
    (Shape::Litter, "Litter"),
    (Shape::Alcove, "Alcove"),
];

const DEVICES: [(Shape, &str); 37] = [
    (Shape::PlateStone, "PlateStone"),
    (Shape::PlateTracery, "PlateTracery"),
    (Shape::PlateGem, "PlateGem"),
    (Shape::GateScreen, "GateScreen"),
    (Shape::GateEnamel, "GateEnamel"),
    (Shape::GateStrap, "GateStrap"),
    (Shape::LiftEdge, "LiftEdge"),
    (Shape::LiftCorner, "LiftCorner"),
    (Shape::LiftWorks, "LiftWorks"),
    (Shape::Foothold, "Foothold"),
    (Shape::Footmark, "Footmark"),
    (Shape::LeadedPane, "LeadedPane"),
    (Shape::IceCrest, "IceCrest"),
    (Shape::MillDrum, "MillDrum"),
    (Shape::BlindDoor, "BlindDoor"),
    (Shape::PadLeaf, "PadLeaf"),
    (Shape::VineStem, "VineStem"),
    (Shape::GemRound, "GemRound"),
    (Shape::GemBezel, "GemBezel"),
    (Shape::SongBoard, "SongBoard"),
    (Shape::SongBell, "SongBell"),
    (Shape::BellEnamel, "BellEnamel"),
    (Shape::Armillary, "Armillary"),
    (Shape::Debris, "Debris"),
    (Shape::CageLamp, "CageLamp"),
    (Shape::LampGlass, "LampGlass"),
    (Shape::WellBucket, "WellBucket"),
    (Shape::CordRope, "CordRope"),
    (Shape::CordChain, "CordChain"),
    (Shape::HookRing, "HookRing"),
    (Shape::RailTrack, "RailTrack"),
    (Shape::RailStop, "RailStop"),
    (Shape::RailRod, "RailRod"),
    (Shape::ThornClump, "ThornClump"),
    (Shape::IronCrate, "IronCrate"),
    (Shape::CrateEnamel, "CrateEnamel"),
    (Shape::Thunderhead, "Thunderhead"),
];

const CLOCKWORK: [(Shape, &str); 34] = [
    (Shape::ClockDial, "ClockDial"),
    (Shape::DialMinute, "DialMinute"),
    (Shape::DialHour, "DialHour"),
    (Shape::CogArched, "CogArched"),
    (Shape::CogFine, "CogFine"),
    (Shape::LongCase, "LongCase"),
    (Shape::CaseBob, "CaseBob"),
    (Shape::RackBar, "RackBar"),
    (Shape::RackHead, "RackHead"),
    (Shape::Wainscot, "Wainscot"),
    (Shape::CopperDuct, "CopperDuct"),
    (Shape::DuctEnd, "DuctEnd"),
    (Shape::CopperTank, "CopperTank"),
    (Shape::CableSag, "CableSag"),
    (Shape::ApronPost, "ApronPost"),
    (Shape::ApronArcade, "ApronArcade"),
    (Shape::ApronWheels, "ApronWheels"),
    (Shape::JoistEnd, "JoistEnd"),
    (Shape::BrassNosing, "BrassNosing"),
    (Shape::InlaidNote, "InlaidNote"),
    (Shape::InlaidClef, "InlaidClef"),
    (Shape::Parquet, "Parquet"),
    (Shape::WovenRug, "WovenRug"),
    (Shape::DrumShaft, "DrumShaft"),
    (Shape::DrumBand, "DrumBand"),
    (Shape::DrumPin, "DrumPin"),
    (Shape::DrumBracket, "DrumBracket"),
    (Shape::BeltFrame, "BeltFrame"),
    (Shape::GreatBell, "GreatBell"),
    (Shape::BellFrame, "BellFrame"),
    (Shape::SlopeRail, "SlopeRail"),
    (Shape::RailPost, "RailPost"),
    (Shape::SwingRod, "SwingRod"),
    (Shape::SwingAxle, "SwingAxle"),
];

pub const CONSERVATORY: [(Shape, &str); 24] = [
    (Shape::Drape, "Drape"),
    (Shape::CurtainRod, "CurtainRod"),
    (Shape::Tassel, "Tassel"),
    (Shape::SunRelief, "SunRelief"),
    (Shape::MoonRelief, "MoonRelief"),
    (Shape::RoseInlay, "RoseInlay"),
    (Shape::LilyPads, "LilyPads"),
    (Shape::Kerb, "Kerb"),
    (Shape::Jamb, "Jamb"),
    (Shape::LionSpout, "LionSpout"),
    (Shape::Foam, "Foam"),
    (Shape::Geode, "Geode"),
    (Shape::Shard, "Shard"),
    (Shape::Climber, "Climber"),
    (Shape::GreatRose, "GreatRose"),
    (Shape::Briar, "Briar"),
    (Shape::WallTuft, "WallTuft"),
    (Shape::Fanlight, "Fanlight"),
    (Shape::FanlightGlass, "FanlightGlass"),
    (Shape::Cresting, "Cresting"),
    (Shape::Bracket, "Bracket"),
    (Shape::LookingFrame, "LookingFrame"),
    (Shape::LookingFoot, "LookingFoot"),
    (Shape::Wing, "Wing"),
];

const RUINS: [(Shape, &str); 17] = [
    (Shape::Balustrade, "Balustrade"),
    (Shape::GemMount, "GemMount"),
    (Shape::Cornice, "Cornice"),
    (Shape::Isle, "Isle"),
    (Shape::Claw, "Claw"),
    (Shape::Turret, "Turret"),
    (Shape::Medallion, "Medallion"),
    (Shape::Runner, "Runner"),
    (Shape::Pages, "Pages"),
    (Shape::Tapestry, "Tapestry"),
    (Shape::Candles, "Candles"),
    (Shape::Brazier, "Brazier"),
    (Shape::FallenChandelier, "FallenChandelier"),
    (Shape::HighChair, "HighChair"),
    (Shape::HighSeat, "HighSeat"),
    (Shape::Conduit, "Conduit"),
    (Shape::Cog, "Cog"),
];

const LATER: [(Shape, &str); 5] = [
    (Shape::FootholdPlain, "FootholdPlain"),
    (Shape::FootholdMoss, "FootholdMoss"),
    (Shape::RailLane, "RailLane"),
    (Shape::SeedBowl, "SeedBowl"),
    (Shape::WindLeaf, "WindLeaf"),
];

const ARTS: [(Shape, &str); 22] = [
    (Shape::FireBowl, "FireBowl"),
    (Shape::WaterBasin, "WaterBasin"),
    (Shape::VanePost, "VanePost"),
    (Shape::Stake, "Stake"),
    (Shape::Menhir, "Menhir"),
    (Shape::MenhirRune, "MenhirRune"),
    (Shape::VineDeck, "VineDeck"),
    (Shape::Crack, "Crack"),
    (Shape::RelicSun, "RelicSun"),
    (Shape::RelicSpire, "RelicSpire"),
    (Shape::RelicMoon, "RelicMoon"),
    (Shape::RelicSunGlow, "RelicSunGlow"),
    (Shape::RelicSpireGlow, "RelicSpireGlow"),
    (Shape::RelicMoonGlow, "RelicMoonGlow"),
    (Shape::SealRing, "SealRing"),
    (Shape::SealRune, "SealRune"),
    (Shape::SigilWind, "SigilWind"),
    (Shape::SigilWindGlow, "SigilWindGlow"),
    (Shape::SigilFire, "SigilFire"),
    (Shape::SigilFireGlow, "SigilFireGlow"),
    (Shape::HookGlow, "HookGlow"),
    (Shape::Nest, "Nest"),
];

const PEDDLERS: [(Shape, &str); 5] = [(Shape::Dallae, "Dallae"), (Shape::WindJar, "WindJar"), (Shape::JarCap, "JarCap"), (Shape::WellHead, "WellHead"), (Shape::WellPaving, "WellPaving")];
const HALL: [(Shape, &str); 22] = [
    (Shape::HallSheet, "HallSheet"),
    (Shape::HallLunette, "HallLunette"),
    (Shape::HallBase, "HallBase"),
    (Shape::HallShaft, "HallShaft"),
    (Shape::HallCapital, "HallCapital"),
    (Shape::HallCorbel, "HallCorbel"),
    (Shape::HallWindow, "HallWindow"),
    (Shape::HallGlass, "HallGlass"),
    (Shape::HallArcade, "HallArcade"),
    (Shape::HallTriforium, "HallTriforium"),
    (Shape::HallRibs, "HallRibs"),
    (Shape::HallWeb, "HallWeb"),
    (Shape::HallBroken, "HallBroken"),
    (Shape::HallRing, "HallRing"),
    (Shape::HallPendant, "HallPendant"),
    (Shape::HallGreatChandelier, "HallGreatChandelier"),
    (Shape::HallGreatFlames, "HallGreatFlames"),
    (Shape::IronCandelabrum, "IronCandelabrum"),
    (Shape::CandelabrumFlames, "CandelabrumFlames"),
    (Shape::HoodedStatue, "HoodedStatue"),
    (Shape::Bookcase, "Bookcase"),
    (Shape::HallSpandrel, "HallSpandrel"),
];
/// 무너진 극장. `theatre.rs`가 놓는다.
const THEATRE: [(Shape, &str); 18] = [
    (Shape::TierA, "TierA"),
    (Shape::TierB, "TierB"),
    (Shape::TierC, "TierC"),
    (Shape::TierBreak, "TierBreak"),
    (Shape::TierPier, "TierPier"),
    (Shape::SeatStair, "SeatStair"),
    (Shape::SeatBroken, "SeatBroken"),
    (Shape::BayHigh, "BayHigh"),
    (Shape::BayTorn, "BayTorn"),
    (Shape::BayLow, "BayLow"),
    (Shape::PropStump, "PropStump"),
    (Shape::Orchestra, "Orchestra"),
    (Shape::WindRing, "WindRing"),
    (Shape::WindWheel, "WindWheel"),
    (Shape::StoneBeast, "StoneBeast"),
    (Shape::ScreenBay, "ScreenBay"),
    (Shape::ScreenPortal, "ScreenPortal"),
    (Shape::StreamTube, "StreamTube"),
];

pub const TURF: [(Shape, &str); 3] = [(Shape::WaterRibbon, "WaterRibbon"), (Shape::TurfFringe, "TurfFringe"), (Shape::Coping, "Coping")];
pub const CONSERVATORY_GLB: &[u8] = include_bytes!("../assets/dressing/conservatory.glb");

pub fn build() -> Meshes {
    let mut vertices = vec![];
    let mut ranges: Vec<_> = ALL
        .iter()
        .map(|shape| {
            let start = vertices.len() as u32;
            match shape {
                Shape::Box => cuboid(&mut vertices),
                Shape::Ball => lathe(&mut vertices, &arc(Vec2::ZERO, 0.5, 10, true), 18, false),
                Shape::Globe => lathe(&mut vertices, &arc(Vec2::ZERO, 0.5, 20, true), 40, false),
                Shape::Dab => lathe(&mut vertices, &arc(Vec2::ZERO, 0.5, 6, true), 8, false),
                Shape::Cylinder => lathe(&mut vertices, &straight(&[(0.0, 0.5), (0.5, 0.5), (0.5, -0.5), (0.0, -0.5)]), 18, false),
                Shape::Cone => lathe(&mut vertices, &straight(&[(0.0, 0.5), (0.5, -0.5), (0.0, -0.5)]), 14, false),
                Shape::Ring => lathe(&mut vertices, &arc(Vec2::new(0.42, 0.0), 0.08, 8, false), 24, false),
                Shape::Rock => {
                    let outline = [(0.0, 0.5), (0.32, 0.38), (0.5, 0.02), (0.36, -0.34), (0.0, -0.5)];
                    lathe(&mut vertices, &straight(&outline), 7, true);
                }
                Shape::Plate => plate(&mut vertices),
                _ => unreachable!("GLB 부품"),
            }
            start..vertices.len() as u32
        })
        .collect();
    // 실행 파일에 넣으므로 따로 배포할 파일이 없다.
    // 앞의 일곱 장은 셰이더의 텍스처 번호와, 그다음의 판은 `PLATE_LAYER`와 순서가 같아야 한다.
    let mut textures = vec![RgbaImage::from_pixel(TEXTURE_SIZE, TEXTURE_SIZE, image::Rgba([255; 4]))];
    textures.extend(
        [
            &include_bytes!("../assets/textures/grass.jpg")[..],
            include_bytes!("../assets/textures/cliff.jpg"),
            include_bytes!("../assets/textures/stone.jpg"),
            include_bytes!("../assets/textures/wood.jpg"),
            include_bytes!("../assets/textures/brick.jpg"),
            include_bytes!("../assets/textures/paint.jpg"),
        ]
        .map(decode),
    );
    for bytes in PLATES {
        let picture = image::load_from_memory(bytes).expect("텍스처를 읽을 수 없습니다").into_rgba8();
        assert_eq!(picture.dimensions(), (2 * TEXTURE_SIZE, 2 * TEXTURE_SIZE), "텍스처 크기가 다릅니다");
        textures.extend(TILES.map(|(x, y)| image::imageops::crop_imm(&picture, x * TILE_STEP, y * TILE_STEP, TEXTURE_SIZE, TEXTURE_SIZE).to_image()));
    }
    for (shape, name, glb) in HEROES {
        ranges.extend(load(&mut vertices, &mut textures, glb, &[(shape, name)]));
    }
    ranges.extend(abed(&mut vertices, [Shape::One, Shape::Two].map(|s| ranges[s as usize].clone())));
    ranges.extend(load(&mut vertices, &mut textures, include_bytes!("../assets/fab/camp.glb"), &CAMP));
    // 한 번에 읽어야 텍스처를 한 장만 담는다. 뒤의 것은 `Shape`의 끝에 온다.
    let mut props = load(&mut vertices, &mut textures, include_bytes!("../assets/props.glb"), &[&PROPS[..], &FITTINGS].concat());
    let fittings = props.split_off(PROPS.len());
    ranges.extend(props);
    for (shape, name, glb) in ACTORS {
        ranges.extend(load(&mut vertices, &mut textures, glb, &[(shape, name)]));
    }
    for (glb, parts) in &CRITTERS {
        ranges.extend(load(&mut vertices, &mut textures, glb, parts));
    }
    ranges.extend(load(&mut vertices, &mut textures, include_bytes!("../assets/bosses.glb"), &BOSSES));
    for (glb, parts) in &DRESSING {
        ranges.extend(load(&mut vertices, &mut textures, glb, parts));
    }
    ranges.extend(load(&mut vertices, &mut textures, include_bytes!("../assets/gothic.glb"), &GOTHIC));
    ranges.extend(fittings);
    ranges.extend(load(&mut vertices, &mut textures, include_bytes!("../assets/devices.glb"), &DEVICES));
    ranges.extend(load(&mut vertices, &mut textures, include_bytes!("../assets/courtyard.glb"), &COURTYARD));
    ranges.extend(load(&mut vertices, &mut textures, include_bytes!("../assets/dressing/clockwork.glb"), &CLOCKWORK));
    ranges.extend(load(&mut vertices, &mut textures, CONSERVATORY_GLB, &CONSERVATORY));
    ranges.extend(load(&mut vertices, &mut textures, include_bytes!("../assets/dressing/ruins.glb"), &RUINS));
    ranges.extend(load(&mut vertices, &mut textures, include_bytes!("../assets/devices.glb"), &LATER));
    // 텍스처가 없는 파일이라 다시 읽어도 늘어나는 것이 없다.
    ranges.extend(load(&mut vertices, &mut textures, CONSERVATORY_GLB, &TURF));
    ranges.extend(load(&mut vertices, &mut textures, include_bytes!("../assets/outside.glb"), &OUTSIDE));
    ranges.extend(load(&mut vertices, &mut textures, include_bytes!("../assets/hedge.glb"), &[(Shape::HedgeThin, "HedgeThin")]));
    ranges.extend(load(&mut vertices, &mut textures, include_bytes!("../assets/devices.glb"), &ARTS));
    ranges.extend(load(&mut vertices, &mut textures, include_bytes!("../assets/dressing/hall.glb"), &HALL));
    ranges.extend(load(&mut vertices, &mut textures, include_bytes!("../assets/peddlers.glb"), &PEDDLERS));
    ranges.extend(load(&mut vertices, &mut textures, include_bytes!("../assets/dressing/theatre.glb"), &THEATRE));
    // `village_far.glb`는 그림 없이 바로 앞의 `village.glb`의 것을 쓴다.
    let mut shared = HashMap::new();
    for (glb, parts) in crate::works::LANES.iter().flat_map(|w| w.kits) {
        ranges.extend(borrow(&mut vertices, &mut textures, Some(&mut shared), glb, parts));
    }
    textures.extend(film(include_bytes!("../assets/fire.jpg")));
    textures.extend(film(include_bytes!("../assets/dust.jpg")));
    Meshes { vertices, ranges, textures }
}

/// 시뮬레이션해 찍은 불과 먼지의 장면을 한 장에 열여섯씩 담는다. 셰이더의 `film`이 푼다. 무엇을 태웠는지는 `assets/fire.py`와 `assets/dust.py`에 있다.
fn film(bytes: &[u8]) -> Vec<RgbaImage> {
    let sheet = image::load_from_memory(bytes).expect("필름을 읽을 수 없습니다").into_luma8();
    let side = TEXTURE_SIZE / 2;
    let across = sheet.width() / side;
    (0..across * sheet.height() / side / 16)
        .map(|layer| {
            RgbaImage::from_fn(TEXTURE_SIZE, TEXTURE_SIZE, |x, y| {
                let tile = layer * 16 + (y / side * 2 + x / side) * 4;
                image::Rgba(std::array::from_fn(|channel| {
                    let n = tile + channel as u32;
                    sheet.get_pixel(n % across * side + x % side, n / across * side + y % side)[0]
                }))
            })
        })
        .collect()
}

fn decode(bytes: &[u8]) -> RgbaImage {
    let picture = image::load_from_memory(bytes).expect("텍스처를 읽을 수 없습니다").into_rgba8();
    assert_eq!(picture.dimensions(), (TEXTURE_SIZE, TEXTURE_SIZE), "텍스처 크기가 다릅니다");
    picture
}

/// 모형의 정점마다 자리와 따르는 뼈와 그 몫만 읽는다.
pub fn skin(glb: &[u8]) -> Vec<(Vec3, [u8; 4], [f32; 4])> {
    let file = gltf::Gltf::from_slice(glb).expect("GLB를 읽을 수 없습니다");
    let mut out = vec![];
    for primitive in file.meshes().flat_map(|m| m.primitives()) {
        let reader = primitive.reader(|_| file.blob.as_deref());
        let (Some(at), Some(joints), Some(weights)) = (reader.read_positions(), reader.read_joints(0), reader.read_weights(0)) else { continue };
        out.extend(at.zip(joints.into_u16()).zip(weights.into_f32()).map(|((p, j), w)| (p.into(), j.map(|j| j as u8), w)));
    }
    out
}

/// 뼈를 따르는 비율을 합이 꼭 255인 바이트로 바꾼다. 하나라도 모자라면 정점이 원점 쪽으로 끌려가 표면이 갈라진다.
fn whole(weights: [f32; 4]) -> [u8; 4] {
    let mut out = weights.map(|w| (w * 255.0).round() as i32);
    let most = (0..4).max_by_key(|&i| out[i]).unwrap_or(0);
    out[most] += 255 - out.iter().sum::<i32>();
    out.map(|w| w as u8)
}

/// GLB에서 이름이 맞는 부품을 차례로 읽는다. 재질은 기본 색과 기본 색 텍스처, 그리고 `SCAN`과 `LEAF`가 읽는 법선 텍스처만 쓴다.
/// 법선 텍스처는 바탕의 바로 다음 층에 담긴다. 묶음이 sRGB이므로 그림을 굽는 쪽이 R,G=법선, B=거칠기를 미리 sRGB로 부호화해 둔다.
// shortcut: 노드 변환을 읽지 않는다, 그런 모형을 들여올 때 추가한다
fn load(out: &mut Vec<Vertex>, textures: &mut Vec<RgbaImage>, glb: &[u8], parts: &[(Shape, &str)]) -> Vec<Range<u32>> {
    borrow(out, textures, None, glb, parts)
}

/// 이불을 턱까지 덮고 누운 두 사람의 머리와 깃, 그리고 벗어 둔 모자. 옷자락은 이불을 뚫으므로 어깨 밑은 담지 않는다.
/// 2P의 장식은 재질의 이름이 `Sign`으로 시작하고 몸 뒤에 이어진다. 그 가운데 머리를 따라가는 것이 모자다.
fn abed(out: &mut Vec<Vertex>, [one, two]: [Range<u32>; 2]) -> [Range<u32>; 3] {
    let file = gltf::Gltf::from_slice(TWO).expect("GLB를 읽을 수 없습니다");
    let mesh = file.meshes().find(|m| m.name() == Some("Two")).expect("2P의 몸");
    let sign = |p: &gltf::Primitive| p.material().name().is_some_and(|n| n.starts_with("Sign"));
    assert!(mesh.primitives().skip_while(|p| !sign(p)).all(|p| sign(&p)), "장식은 몸 뒤에 이어져야 합니다");
    let bare = two.start + mesh.primitives().filter(|p| !sign(p)).map(|p| p.indices().expect("인덱스가 없습니다").count() as u32).sum::<u32>();
    let head = file.skins().next().and_then(|s| s.joints().position(|j| j.name() == Some("Head"))).expect("머리의 뼈") as u8;
    let on_head = |v: &Vertex| (0..4).filter(|&k| v.joints[k] == head).map(|k| u32::from(v.weights[k])).sum::<u32>() > 127;
    let above = |v: &Vertex| v.position.y > 0.58 && v.position.x.abs() < 0.15;
    let mut pick = |from: Range<u32>, keep: &dyn Fn(&Vertex) -> bool| {
        let some: Vec<Vertex> = out[from.start as usize..from.end as usize].chunks(3).filter(|t| t.iter().all(keep)).flatten().copied().collect();
        let first = out.len() as u32;
        out.extend(some);
        first..out.len() as u32
    };
    [pick(one, &above), pick(two.start..bare, &above), pick(bare..two.end, &on_head)]
}

/// `load`와 같되 그림 없이 이름만 적힌 재질은 앞서 읽은 GLB의 같은 이름의 그림을 쓴다(`shared`).
fn borrow(out: &mut Vec<Vertex>, textures: &mut Vec<RgbaImage>, mut shared: Option<&mut HashMap<String, u32>>, glb: &[u8], parts: &[(Shape, &str)]) -> Vec<Range<u32>> {
    let file = gltf::Gltf::from_slice(glb).expect("GLB를 읽을 수 없습니다");
    let blob = file.blob.as_deref();
    // 여러 부품이 함께 쓰는 텍스처는 한 번만 담는다.
    let mut layers = HashMap::new();
    let mut picture = |material: &gltf::Material, textures: &mut Vec<RgbaImage>| {
        let relief = material.normal_texture().map(|info| info.texture().source());
        material.pbr_metallic_roughness().base_color_texture().map(|info| {
            let picture = info.texture().source();
            *layers.entry((picture.index(), relief.as_ref().map(|r| r.index()))).or_insert_with(|| {
                let layer = textures.len() as u32;
                for picture in std::iter::once(&picture).chain(&relief) {
                    let gltf::image::Source::View { view, .. } = picture.source() else { panic!("GLB 밖의 텍스처") };
                    textures.push(decode(&blob.expect("GLB에 데이터가 없습니다")[view.offset()..][..view.length()]));
                }
                layer
            })
        })
    };
    // 이 GLB는 쓰지 않아도 뒤의 GLB가 빌려 갈 수 있다.
    if let Some(shared) = &mut shared {
        for material in file.materials() {
            if let Some(layer) = picture(&material, textures) {
                shared.insert(material.name().unwrap_or_default().to_owned(), layer);
            }
        }
    }
    parts
        .iter()
        .map(|(_, name)| {
            let start = out.len() as u32;
            let mesh = file.meshes().find(|m| m.name() == Some(name)).unwrap_or_else(|| panic!("GLB에 {name}이 없습니다"));
            for primitive in mesh.primitives() {
                let material = primitive.material();
                let [r, g, b, _] = material.pbr_metallic_roughness().base_color_factor();
                let layer = picture(&material, textures).or_else(|| shared.as_ref()?.get(material.name()?).copied()).unwrap_or(0);
                let reader = primitive.reader(|_| blob);
                let positions: Vec<_> = reader.read_positions().expect("위치가 없습니다").collect();
                let normals: Vec<_> = reader.read_normals().expect("법선이 없습니다").collect();
                let uvs: Vec<_> = reader.read_tex_coords(0).map(|t| t.into_f32().collect()).unwrap_or_default();
                let colors: Vec<_> = reader.read_colors(0).map(|c| c.into_rgb_f32().collect()).unwrap_or_default();
                let joints: Vec<_> = reader.read_joints(0).map(|j| j.into_u16().collect()).unwrap_or_default();
                let weights: Vec<_> = reader.read_weights(0).map(|w| w.into_f32().map(whole).collect()).unwrap_or_default();
                out.extend(reader.read_indices().expect("인덱스가 없습니다").into_u32().map(|i| Vertex {
                    position: positions[i as usize].into(),
                    normal: normals[i as usize].into(),
                    color: Vec3::new(r, g, b) * colors.get(i as usize).map_or(Vec3::ONE, |&c| Vec3::from(c)),
                    uv: uvs.get(i as usize).copied().unwrap_or_default().into(),
                    layer,
                    joints: joints.get(i as usize).copied().unwrap_or_default().map(|j: u16| j as u8),
                    // 뼈대가 없는 모형을 뼈 하나에 매달아 그리면 통째로 따라간다.
                    weights: weights.get(i as usize).copied().unwrap_or([255, 0, 0, 0]),
                }));
            }
            start..out.len() as u32
        })
        .collect()
}

/// 회전시킬 단면의 한 토막. x는 반지름, y는 높이.
struct Edge {
    from: (Vec2, Vec2),
    to: (Vec2, Vec2),
}

fn straight(points: &[(f32, f32)]) -> Vec<Edge> {
    points
        .windows(2)
        .map(|w| {
            let (a, b) = (Vec2::from(w[0]), Vec2::from(w[1]));
            let normal = (b - a).perp().normalize();
            Edge { from: (a, normal), to: (b, normal) }
        })
        .collect()
}

/// `half`면 위에서 아래까지의 반원, 아니면 온 원.
fn arc(center: Vec2, radius: f32, steps: u32, half: bool) -> Vec<Edge> {
    let point = |i: u32| {
        let turn = if half { TAU / 2.0 } else { TAU };
        let (x, y) = (turn * i as f32 / steps as f32).sin_cos();
        let normal = Vec2::new(x, y);
        (center + normal * radius, normal)
    };
    (0..steps).map(|i| Edge { from: point(i), to: point(i + 1) }).collect()
}

fn lathe(out: &mut Vec<Vertex>, edges: &[Edge], segments: u32, flat: bool) {
    for i in 0..segments {
        let spin = |v: Vec2, i: u32| {
            let (sin, cos) = (TAU * i as f32 / segments as f32).sin_cos();
            Vec3::new(v.x * cos, v.y, v.x * sin)
        };
        for edge in edges {
            let corner = |(p, n): (Vec2, Vec2), i| Vertex { position: spin(p, i), normal: spin(n, i), color: Vec3::ONE, uv: Vec2::ZERO, layer: 0, joints: [0; 4], weights: [0; 4] };
            let quad = [corner(edge.from, i), corner(edge.from, i + 1), corner(edge.to, i + 1), corner(edge.to, i)];
            // 각진 도형은 한 면의 법선을 모두 같게 한다.
            let face = quad.iter().map(|v| v.normal).sum::<Vec3>().normalize();
            for k in [0, 1, 2, 0, 2, 3] {
                let v = quad[k];
                out.push(Vertex { normal: if flat { face } else { v.normal }, ..v });
            }
        }
    }
}

/// 그림 한 장을 네 조각으로 이어 붙인 판.
fn plate(out: &mut Vec<Vertex>) {
    let whole = (TEXTURE_SIZE + TILE_STEP) as f32;
    for (i, (x, y)) in TILES.into_iter().enumerate() {
        for (u, v) in [(0, 1), (1, 1), (1, 0), (0, 1), (1, 0), (0, 0)] {
            // 이웃과 만나는 곳은 겹친 띠의 가운데다.
            let pixel = Vec2::new((x + u) as f32, (y + v) as f32) * whole / 2.0;
            let uv = (pixel - Vec2::new(x as f32, y as f32) * TILE_STEP as f32) / TEXTURE_SIZE as f32;
            let at = pixel / whole;
            out.push(Vertex { position: Vec3::new(at.x - 0.5, 0.5 - at.y, 0.0), normal: Vec3::Z, color: Vec3::ONE, uv, layer: PLATE_LAYER + i as u32, joints: [0; 4], weights: [0; 4] });
        }
    }
}

fn cuboid(out: &mut Vec<Vertex>) {
    for (normal, u) in [(Vec3::X, Vec3::Y), (Vec3::Y, Vec3::Z), (Vec3::Z, Vec3::X)] {
        for normal in [normal, -normal] {
            let v = normal.cross(u);
            for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                out.push(Vertex { position: (normal + u * a + v * b) / 2.0, normal, color: Vec3::ONE, uv: Vec2::ZERO, layer: 0, joints: [0; 4], weights: [0; 4] });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 법선 그림은 늘 제 바탕의 바로 다음 층에 담기고, 같은 짝은 한 번만 담긴다.
    #[test]
    fn a_relief_follows_its_picture() {
        let png = |color| {
            let mut out = std::io::Cursor::new(vec![]);
            RgbaImage::from_pixel(TEXTURE_SIZE, TEXTURE_SIZE, image::Rgba(color)).write_to(&mut out, image::ImageFormat::Png).unwrap();
            out.into_inner()
        };
        let corners: [[f32; 3]; 6] = [[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [0.0, 0.0, 1.0], [0.0, 0.0, 1.0]];
        let parts = [bytemuck::cast_slice(&corners).to_vec(), bytemuck::cast_slice(&[0u32, 1, 2]).to_vec(), png([200, 0, 0, 90]), png([0, 200, 0, 255])];
        let (mut blob, mut views) = (vec![], vec![]);
        for part in parts {
            views.push(format!(r#"{{"buffer":0,"byteOffset":{},"byteLength":{}}}"#, blob.len(), part.len()));
            blob.extend(part);
            blob.resize(blob.len().next_multiple_of(4), 0);
        }
        let primitive = r#"{"attributes":{"POSITION":0,"NORMAL":1},"indices":2,"material":0}"#;
        let mut json = format!(r#"{{"asset":{{"version":"2.0"}},"buffers":[{{"byteLength":{}}}],"bufferViews":[{}],"accessors":[
            {{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3","min":[0,0,0],"max":[1,1,0]}},
            {{"bufferView":0,"byteOffset":36,"componentType":5126,"count":3,"type":"VEC3"}},
            {{"bufferView":1,"componentType":5125,"count":3,"type":"SCALAR"}}],
            "images":[{{"bufferView":2,"mimeType":"image/png"}},{{"bufferView":3,"mimeType":"image/png"}}],"textures":[{{"source":0}},{{"source":1}}],
            "materials":[{{"pbrMetallicRoughness":{{"baseColorTexture":{{"index":0}}}},"normalTexture":{{"index":1}}}}],
            "meshes":[{{"name":"A","primitives":[{primitive}]}},{{"name":"B","primitives":[{primitive}]}}]}}"#, blob.len(), views.join(",")).into_bytes();
        json.resize(json.len().next_multiple_of(4), b' ');
        let mut glb = [b"glTF".as_slice(), &2u32.to_le_bytes(), &((28 + json.len() + blob.len()) as u32).to_le_bytes()].concat();
        for (kind, chunk) in [(b"JSON", &json), (b"BIN\0", &blob)] {
            glb.extend([&(chunk.len() as u32).to_le_bytes(), kind.as_slice(), chunk].concat());
        }
        let (mut vertices, mut textures) = (vec![], vec![RgbaImage::new(1, 1)]);
        load(&mut vertices, &mut textures, &glb, &[(Shape::Box, "A"), (Shape::Ball, "B")]);
        assert!(vertices.len() == 6 && vertices.iter().all(|v| v.layer == 1));
        assert_eq!(textures[1..].iter().map(|t| t.get_pixel(5, 5).0).collect::<Vec<_>>(), [[200, 0, 0, 90], [0, 200, 0, 255]]);
    }

    /// 묶음의 도형은 `COMMON`부터 끝까지 차례대로 하나씩이고, 담긴 것이 있다.
    #[test]
    fn packs_hold_the_rest_of_the_shapes() {
        let all: Vec<_> = PACKS.iter().enumerate().flat_map(|(n, p)| p.iter().flat_map(|f| f.1).enumerate().map(move |(k, s)| (n, k, s.0))).collect();
        for (i, &(n, k, shape)) in all.iter().enumerate() {
            assert_eq!((shape as usize, packed(shape as u32)), (COMMON + i, Some((n, k))));
        }
        assert_eq!([packed(Shape::NeosaeReel as u32), packed((COMMON + all.len()) as u32)], [None; 2]);
        for n in 0..PACKS.len() {
            let Meshes { vertices, ranges, textures } = pack(n);
            assert_eq!(ranges.len(), size(n));
            assert!(ranges.iter().all(|r| !r.is_empty() && r.len() % 3 == 0));
            // 구름은 렌더러가 맨 끝에 더한다.
            assert!(!textures.is_empty() && vertices.iter().all(|v| (v.layer as usize) < textures.len()));
            // 종탑의 방들은 함께 쓰는 GLB의 그림을 이름으로 빌린다. 못 찾은 이름은 흰 그림이 된다.
            // 유리홀의 유리는 일부러 그림이 없다.
            assert!(n != BELFRY || vertices.iter().all(|v| v.layer > 0));
        }
    }

    #[test]
    fn shapes_fit_the_unit_box_and_face_outward() {
        let Meshes { vertices, ranges, textures } = build();
        assert_eq!(ranges.len(), Shape::StreamTube as usize + 1 + crate::works::LANES.iter().flat_map(|w| w.kits).map(|k| k.1.len()).sum::<usize>());
        assert!(vertices.iter().all(|v| (v.layer as usize) < textures.len()));
        for (i, (shape, _)) in HEROES.iter().map(|(shape, name, _)| (*shape, *name)).chain([(Shape::OneHead, "OneHead"), (Shape::TwoHead, "TwoHead"), (Shape::TwoHat, "TwoHat")]).chain(CAMP).chain(PROPS).chain(ACTORS.map(|(shape, name, _)| (shape, name))).chain(CRITTERS.iter().flat_map(|c| c.1)).chain(BOSSES).chain(DRESSING.iter().flat_map(|d| d.1)).chain(GOTHIC).chain(FITTINGS).chain(DEVICES).chain(COURTYARD).chain(CLOCKWORK).chain(CONSERVATORY).chain(RUINS).chain(LATER).chain(TURF).chain(OUTSIDE).chain([(Shape::HedgeThin, "HedgeThin")]).chain(ARTS).chain(HALL).chain(PEDDLERS).chain(THEATRE).chain(crate::works::LANES.iter().flat_map(|w| w.kits).flat_map(|k| k.1).copied()).enumerate() {
            assert_eq!(shape as usize, ALL.len() + i);
            let part = &vertices[ranges[shape as usize].start as usize..ranges[shape as usize].end as usize];
            assert!(!part.is_empty() && part.len() % 3 == 0);
            // 단위나 축이 틀리면 크기를 벗어난다. 극장의 조각은 극장의 축에서 잰 자리째 짜여 있고, 마을의 땅은 한 장이다. 부벽 위의 뜰은 골짜기까지 내려간 두 기둥이 함께 든 모형이고, 용마루의 첫 토막과 두 뜰과 탑은 골짜기의 바닥까지 내려간 벽을 함께 들었다.
            let reach = if matches!(shape, Shape::VilYard | Shape::TitleHill | Shape::TitleRange | Shape::RidgeRun0 | Shape::RidgeYard | Shape::RidgePorch | Shape::RidgeKeep) { 44.1 } else if shape == Shape::FlyYard { 48.1 } else if shape >= Shape::TierA { 33.0 } else if matches!(shape, Shape::HighSeat | Shape::HallWindow | Shape::HallGlass) { 10.0 } else if shape >= Shape::OakTree { 7.0 } else if matches!(shape, Shape::Banner | Shape::SavePost | Shape::Portal | Shape::Thief | Shape::ThiefRunes | Shape::GolemCrystal | Shape::GolemCrown) { 3.6 } else if matches!(shape, Shape::Palang | Shape::Jekkak) { 3.0 } else { 2.5 };
            assert!(part.iter().all(|v| v.position.abs().max_element() < reach && (v.normal.length() - 1.0).abs() < 1e-2));
            // 보스와 적은 재질 색만 쓴다. 1P의 칼과 2P의 깃은 단색이다. 째깍과 도둑의 옷에는 원단이, 팔랑의 옷과 머리카락에는 무늬가, 반짝의 돌에는 구운 결이 있고, 아리 공주와 팔랑의 얼굴은 텍스처에 눈꺼풀과 입속을 색으로 덧댄 것이다.
            assert!(matches!(shape, Shape::One | Shape::Two | Shape::OneHead | Shape::TwoHead | Shape::TwoHat | Shape::Jekkak | Shape::Thief | Shape::ThiefHood | Shape::Ari | Shape::AriHead | Shape::Palang | Shape::PalangFace | Shape::PalangHair | Shape::PalangArms | Shape::Golem) || shape >= Shape::OakTree || part.iter().all(|v| (v.layer > 0) == (shape < Shape::Palang)), "{shape:?} 텍스처");
        }
        for (shape, range) in ALL.iter().zip(ranges) {
            assert!(!range.is_empty() && range.len() % 3 == 0);
            for v in &vertices[range.start as usize..range.end as usize] {
                assert!(v.position.abs().max_element() <= 0.501, "{shape:?} {:?}", v.position);
                assert!((v.normal.length() - 1.0).abs() < 1e-3, "{shape:?} {:?}", v.normal);
                if *shape != Shape::Ring {
                    assert!(v.normal.dot(v.position) >= -1e-3, "{shape:?} 법선이 안쪽을 본다");
                }
            }
        }
    }
}
