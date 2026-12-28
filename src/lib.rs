//! Tweakeroo (Rust port) - NCLR wasm sandbox, 2da1c007 generation build
//! (with the launcher's WASM precise-placement input hook).
//!
//! Stage 2: Chinese two-level menu.
//!   * Floating "Tweakeroo  n/6  >" button at the right middle opens the menu
//!     (the same toggle is bound to the "toggle" key, default C).
//!   * Main level lists six categories: 放置 / 物品 / 视角 / 破坏 / 渲染 /
//!     禁用原版. Tapping one opens its second level with a "< 返回" button.
//!   * Closing: the "关闭" button in the header, tapping anywhere outside the
//!     panel, or the C key again.
//!   * Each category lists Tweakeroo feature names: implemented ones have a
//!     [开]/[  ] toggle (or cycle), the rest are name-only grey rows.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard};

use mod_api::{
    BlockEntityRenderFilterEvent, BlockEntityRenderPart, BlockPart, BlockRenderVisibilityEvent,
    BlockRim, BlockScreenEffect, BlockUpdateFlags, RemoveCreativeModeTabContentsEvent,
    CameraDetachedEvent, CameraOverlayFilterEvent, CameraOverlayKind, CameraPoseEvent,
    ChatBackgroundColorEvent, ChatHistoryPersistenceEvent, ChunkRenderFilterEvent,
    ClientAttackTargetEvent, ClientBlockEntityTickFilterEvent, ClientEntityTickFilterEvent,
    ClientHost, ConfigPath, EntityRenderAction, EntityRenderFilterEvent, EntityShadowsEvent,
    FlatLayer, FlatWorldPreset, RegisterFlatPresetsEvent, ScreenRenderInventoryMobEffectsEvent,
    TabListVisibilityEvent, ViewBobbingEvent, WorldBorderRenderEvent,
    CustomizeBossEventProgressEvent, FinalizeSpawnEvent, FrictionEvent, GameMode, GuiLayerPreEvent, HostBlockStates, LevelHost,
    MouseScrollingEvent, MovementInputEvent, NeighborNotifyEvent, PlayerAirRightClickEvent,
    PlayerTurnEvent,
    PlayerDestroyedBlockEvent, RenderHandEvent, RenderLivingPreEvent, RenderWeatherEvent,
    ShouldCauseReequipAnimationInSlotEvent, SculkPulseLengthEvent, StructureBlockSizeLimitEvent,
    CommandBlockModificationLimitEvent, BlockToolModificationEvent, ToolAbility,
    TickWeatherEffectsEvent, PlaySoundEvent,
    ClientTickPostEvent, ClientTickPreEvent, ColoredLight, Corner, CrosshairTarget,
    EntityOutlineEvent, ExtractBlockScreenEffectEvent, Flow, GuiRenderPostEvent, Hand, Hooks,
    Heightmap, HostTransaction, IPayloadContext, IPayloadHandler, Identifier, ItemPart, ItemStack,
    LightLayer,
    AttributeModifier, AttributeOperation, InteractionAttempt, InteractionKey,
    ModifierLifetime,
    InteractionKeyMappingTriggeredEvent, ItemTooltipEvent, KeyMappingPreEvent,
    KeyRegistration, LoopContext, Minimap, MinimapEvent,
    MouseButtonPreEvent, PayloadBytes, PayloadHandleError, PayloadId,
    PlayerBreakSpeedEvent, PlayerRef, RenderFogEvent, RenderLevelStage, RenderLevelStageEvent,
    PlayerStaysOnGroundSurfaceEvent, Registrar, RegistrationContext, RightClickBlockEvent,
    RenderTooltipGatherComponentsEvent, ScreenOpening, ScreenOpeningEvent, ScreenRenderPostEvent,
    ServerHost, ServerTickEvent, ServerTickPhase, ServerboundPlayPacket, SettingSpec,
    Tag, Text, TouchInputEvent, TooltipComponentDrawEvent, TooltipComponentEvent,
    TooltipElement, TooltipImageSource, TriState, VisualsEvent, WorldDepth, WorldLine, WorldQuad, Zoom, ZoomEvent,
};

const N: usize = 102;
const N_CATS: usize = 8;
const FAST_PLACE: usize = 4;
const FAKE_SNEAK: usize = 5;
const INV_PREVIEW: usize = 6;
const HAND_RESTOCK: usize = 7;
const SHULKER_PREVIEW: usize = 8;
const ITEM_GUARD: usize = 9;
const HOTBAR_SWITCH: usize = 10;
const ANGLE_SNAP: usize = 11;
const FREE_CAM: usize = 12;
const ZOOM: usize = 13;
const SENSITIVITY: usize = 14;
const INVERT_VIEW: usize = 15;
const SMOOTH_VIEW: usize = 16;
const PRECISE: usize = 17;
const FLEX_PLACE: usize = 18;
const PERIOD_PLACE: usize = 19;
const PERIOD_ATTACK: usize = 20;
const MINE_GUARD: usize = 21;
const FAST_BREAK: usize = 22;
const BRIGHT: usize = 23;
const NO_PUMPKIN: usize = 24;
const ENTITY_HITBOX: usize = 25;
const MINIMAP_FEAT: usize = 26;
const NO_WEATHER: usize = 27;
const NO_PARTICLES: usize = 28;
const NO_BREAK_PART: usize = 29;
const NO_DEATH: usize = 30;
const AUTO_TOOL: usize = 31;
const CHUNK_SHOW: usize = 32;
const NO_OVERWORLD_FOG: usize = 33;
const NO_NETHER_FOG: usize = 34;
const AUTO_ELYTRA: usize = 35;
const REACH_OVERRIDE: usize = 36;
// ---- Batch: all features implementable with existing SDK hooks ----
const BREAK_REPLACE: usize = 3;
const ANGEL_BLOCK: usize = 37;
const BREAK_RESTRICT: usize = 38;
const BREAK_GRID: usize = 39;
const NO_AXE_STRIP: usize = 40;
const NO_SHOVEL_PATH: usize = 41;
const NO_OBSERVER: usize = 42;
const NO_BAT: usize = 43;
const SCULK_PULSE_LONG: usize = 44;
const STRUCT_LIMIT_LARGE: usize = 45;
const FILL_LIMIT_LARGE: usize = 46;
const BREAK_TYPE: usize = 47;
const AUTO_ROCKET: usize = 48;
const NO_FIRE_OVERLAY: usize = 49;
const NO_OFFHAND: usize = 50;
const NO_SWITCH_ANIM: usize = 51;
const NO_NETHER_PORTAL_SOUND: usize = 52;
const NO_RAIN: usize = 53;
const NO_ARMOR_STAND: usize = 54;
const NO_DEAD_RENDER: usize = 55;
const NO_DEAD_TARGET: usize = 56;
const NO_BOSS_BAR: usize = 57;
const NO_SCOREBOARD: usize = 58;
const NO_EFFECT_HUD: usize = 59;
const NO_SCAFFOLD_RENDER: usize = 60;
const NO_SHULKER_TOOLTIP: usize = 61;
const NO_SIGN_GUI: usize = 62;
const NO_PORTAL_GUI: usize = 63;
const AUTO_WEAPON: usize = 64;
const FLY_BRAKE: usize = 65;
const ALL_TERRAIN_FOG: usize = 66;
const RENDER_DIST_FOG: usize = 67;
const WATER_VIS: usize = 68;
const LAVA_VIS: usize = 69;
const HOTBAR_SCROLL: usize = 70;
const FAST_LEFT_CLICK: usize = 71;
const HOLD_ATTACK: usize = 72;
const HOLD_USE: usize = 73;
const PERMA_SNEAK: usize = 74;
const PERMA_SPRINT: usize = 75;
const PERMA_SWIM: usize = 76;
const FLY_SPEED: usize = 77;
const AIM_LOCK: usize = 78;
const SNAP_AIM: usize = 79;
const SNAP_AIM_LOCK: usize = 80;
const DEATH_COORDS: usize = 81;
const POTION_WARNING: usize = 82;
const NO_SLIME_SLOW: usize = 83;
const SNEAK_1152: usize = 84;
// ---- NCLR V2.2.0 新接口补齐：相机/渲染过滤、客户端 tick、聊天/列表/创造栏 ----
const NO_VIGNETTE: usize = 85;
const NO_PORTAL_OVERLAY: usize = 86;
const NO_NAUSEA_OVERLAY: usize = 87;
const NO_VIEW_BOB: usize = 88;
const NO_ENTITY_SHADOW: usize = 89;
const RENDER_INVISIBLE: usize = 90;
const NO_ENTITY_RENDER: usize = 91;
const NO_SPAWNER_MOB: usize = 92;
const NO_BEACON_BEAM: usize = 93;
const NO_BLOCK_ENTITY: usize = 94;
const NO_CHUNK_RENDER: usize = 95;
const NO_WORLD_BORDER: usize = 96;
const NO_CLIENT_ENTITY_TICK: usize = 97;
const NO_CLIENT_BE_TICK: usize = 98;
const NO_INV_EFFECTS: usize = 99;
const NO_INFESTED_TAB: usize = 100;
const TAB_LIST_ALWAYS: usize = 101;
/// 聊天背景预设：默认 / 黑色 75% / 深蓝 75% / 暗紫 70% / 半透明 35%。
const CHAT_BG_NAMES: [&str; 5] = ["默认", "黑 75%", "深蓝 75%", "暗紫 70%", "半透明 35%"];
const CHAT_BG_DEFAULT: usize = 0;
/// Most rows any level of the menu shows.
const MAX_ROWS: usize = 12;

/// Implemented features (toggles), indexed by the `feat` index.
const FEAT_ZH: [&str; N] = [
    "脚手架",
    "放置网格",
    "放置限制",
    "破坏替换",
    "快速放置",
    "伪潜行",
    "物品栏预览",
    "快捷补货",
    "潜影盒预览",
    "物品防误用",
    "快捷栏切换",
    "角度吸附",
    "自由视角",
    "视角缩放",
    "灵敏度覆盖",
    "反转视角",
    "平滑视角",
    "精准方块放置",
    "灵活放置",
    "周期放置",
    "周期攻击",
    "挖掘限制",
    "快速破坏",
    "亮度覆盖",
    "禁用南瓜头遮挡",
    "实体碰撞箱",
    "地图预览",
    "禁用天气粒子",
    "禁用粒子效果",
    "禁用方块破坏粒子",
    "禁用死亡屏幕",
    "自动替换工具",
    "区块显示",
    "禁用主世界迷雾",
    "禁用下界迷雾",
    "自动切换鞘翅",
    "自定义交互距离",
    "浮空放置方块",
    "破坏限制 - 范围",
    "破坏限制 - 网格化",
    "禁用 - 斧头去皮",
    "禁用 - 铲子铺路",
    "禁用 - 侦测器触发",
    "禁用 - 蝙蝠生成",
    "幽匿脉冲时长",
    "结构方块限制",
    "fill/clone 指令限制",
    "破坏限制 - 与手持同种",
    "自动切换烟花火箭",
    "禁用 - 着火显示",
    "禁用 - 副手物品渲染",
    "禁用 - 物品切换动画",
    "禁用 - 下界传送门音效",
    "禁用 - 降雨效果",
    "禁用 - 盔甲架渲染",
    "禁用 - 死亡生物渲染",
    "禁用 - 死亡生物目标选择",
    "禁用 - Boss血条",
    "禁用 - 计分板显示",
    "禁用 - 状态效果HUD",
    "禁用 - 脚手架渲染",
    "禁用 - 潜影盒原版提示",
    "禁用 - 告示牌界面",
    "禁用 - 传送门关闭界面",
    "自动切换武器",
    "飞行减速",
    "禁用 - 所有地形雾",
    "禁用 - 渲染距离雾",
    "水中能见度提高",
    "熔岩视野优化",
    "快捷栏滚动",
    "快速左键连点",
    "持续攻击",
    "持续使用",
    "永久潜行",
    "永久疾跑",
    "永久游泳",
    "飞行速度调节",
    "视线锁定",
    "对齐视线",
    "对齐视线并锁定",
    "死亡坐标打印",
    "药水效果预警",
    "禁用 - 粘液块减速",
    "1.15.2潜行机制",
    "禁用暗角",
    "禁用传送门遮罩",
    "禁用反胃效果",
    "禁用视角摇晃",
    "禁用实体阴影",
    "渲染隐身实体",
    "禁用 - 实体渲染",
    "禁用 - 刷怪笼展示生物",
    "禁用 - 信标光束",
    "禁用 - 方块实体渲染",
    "禁用 - 区块地形渲染",
    "禁用 - 世界边界渲染",
    "禁用 - 客户端实体刻",
    "禁用 - 方块实体刻",
    "禁用 - 背包药水效果",
    "禁用 - 创造栏虫蚀方块",
    "玩家列表常显",
];

/// 自定义交互距离预设（方块交互距离, 实体交互距离）。
const REACH_PRESETS: [(f64, f64); 6] = [
    (4.5, 3.0),
    (5.0, 3.5),
    (6.0, 4.0),
    (8.0, 5.0),
    (12.0, 8.0),
    (20.0, 12.0),
];
const REACH_NAMES: [&str; 6] = [
    "4.5 / 3.0",
    "5.0 / 3.5",
    "6.0 / 4.0",
    "8.0 / 5.0",
    "12.0 / 8.0",
    "20.0 / 12.0",
];

/// Zoom factors for View Zoom (视角缩放) as multiples of the normal view.
const ZOOM_FACTORS: [f32; 3] = [2.0, 4.0, 8.0];
const ZOOM_NAMES: [&str; 3] = ["2×", "4×", "8×"];
const DEFAULT_ZOOM: usize = 1;
/// Look-speed factors for Sensitivity Override (灵敏度覆盖).
const SENS_FACTORS: [f32; 5] = [0.25, 0.5, 0.75, 1.5, 2.0];
const SENS_NAMES: [&str; 5] = ["0.25×", "0.5×", "0.75×", "1.5×", "2.0×"];
const DEFAULT_SENS: usize = 1;
/// Precise Placement target facing (indexes `PRECISE_DIRS`).
const PRECISE_DIRS: [&str; 6] = ["north", "east", "south", "west", "up", "down"];
const PRECISE_DIR_NAMES: [&str; 6] = ["北", "东", "南", "西", "上", "下"];
const DEFAULT_PRECISE_DIR: usize = 0;
/// Angle Snap (角度吸附) step in degrees.
const SNAP_STEP: f32 = 15.0;

/// Shulker Box Preview (潜影盒预览) grid: 9 columns x 3 rows, 18 GUI pixels a cell.
const SHULKER_COLS: usize = 9;
const SHULKER_ROWS: usize = 3;
const SHULKER_CELL: f32 = 18.0;
const SHULKER_W: f32 = SHULKER_CELL * SHULKER_COLS as f32;
const SHULKER_H: f32 = SHULKER_CELL * SHULKER_ROWS as f32;
/// Every shulker box item a shulker preview part is attached to.
const SHULKER_IDS: [&str; 17] = [
    "minecraft:shulker_box",
    "minecraft:white_shulker_box",
    "minecraft:orange_shulker_box",
    "minecraft:magenta_shulker_box",
    "minecraft:light_blue_shulker_box",
    "minecraft:yellow_shulker_box",
    "minecraft:lime_shulker_box",
    "minecraft:pink_shulker_box",
    "minecraft:gray_shulker_box",
    "minecraft:light_gray_shulker_box",
    "minecraft:cyan_shulker_box",
    "minecraft:purple_shulker_box",
    "minecraft:blue_shulker_box",
    "minecraft:brown_shulker_box",
    "minecraft:green_shulker_box",
    "minecraft:red_shulker_box",
    "minecraft:black_shulker_box",
];

/// Main-level categories.
const CATS: [&str; N_CATS] = [
    "1. 放置",
    "2. 物品",
    "3. 视角",
    "4. 破坏",
    "5. 渲染",
    "6. 禁用原版",
    "7. 杂项工具",
    "8. 习惯设置",
];
const RANGE_OPTIONS: [f64; 4] = [4.0, 8.0, 16.0, 32.0];
const RANGE_NAMES: [&str; 4] = ["4 格", "8 格", "16 格", "32 格"];
const DEFAULT_RANGE_IDX: usize = 1;
const GRID_OPTIONS: [i32; 4] = [2, 4, 8, 16];
const GRID_NAMES: [&str; 4] = ["2", "4", "8", "16"];
const DEFAULT_GRID_IDX: usize = 1;
const FLY_FACTORS: [f32; 4] = [1.5, 2.0, 3.0, 4.0];
const FLY_NAMES: [&str; 4] = ["1.5×", "2×", "3×", "4×"];
const DEFAULT_FLY_IDX: usize = 1;

/// Saved-settings file, in the mod's own config directory.
const STATE_FILE: &str = "state.txt";

/// Ticks between two Fast Place placements (1 tick = 1/20 s), slowest last.
const SPEEDS: [u32; 6] = [1, 2, 4, 5, 10, 20];
const SPEED_NAMES: [&str; 6] = ["20 次/秒", "10 次/秒", "5 次/秒", "4 次/秒", "2 次/秒", "1 次/秒"];
const DEFAULT_SPEED: usize = 1;

/// Ticks between two Periodic Attack clicks (1 tick = 1/20 s), fastest first.
/// The original fixed interval was 10 ticks (2 次/秒), kept as the default.
const ATK_SPEEDS: [u32; 7] = [1, 2, 4, 5, 10, 20, 40];
const ATK_SPEED_NAMES: [&str; 7] = [
    "20 次/秒",
    "10 次/秒",
    "5 次/秒",
    "4 次/秒",
    "2 次/秒",
    "1 次/秒",
    "0.5 次/秒",
];
const DEFAULT_ATK_SPEED: usize = 4;

/// `ServerboundPlayerInputPacket` flag bits (same order the client packs them).
const SHIFT_BIT: u8 = 1 << 5;

const BTN_H: f32 = 22.0;
const BTN_MIN_W: f32 = 76.0;
const BTN_PAD_X: f32 = 20.0;
const BTN_MARGIN: f32 = 6.0;

/// Floating button geometry.
const FLOAT_R: f32 = 18.0;
const FLOAT_D: f32 = FLOAT_R * 2.0;
/// Scheme 5: after the menu closes the button waits this long, fades for
/// `AUTO_FADE_MS`, then hides until its old spot is tapped or the right side
/// of the screen is double-tapped.
const AUTO_HIDE_MS: u64 = 3000;
const AUTO_FADE_MS: u64 = 400;
const DOUBLE_TAP_MS: u64 = 350;
const DOUBLE_TAP_DIST: f32 = 72.0;
const RIGHT_ZONE: f32 = 0.72;
/// Auto Switch Elytra: two jump-key presses within this window count as a
/// double tap.
const JUMP_DOUBLE_TAP_MS: u64 = 350;

const ROW_H: f32 = 23.0;
const ROW_GAP: f32 = 3.0;
const PANEL_PAD: f32 = 8.0;
const PANEL_HEAD: f32 = 32.0;
const PANEL_MIN_W: f32 = 196.0;
const HEAD_BTN_W: f32 = 46.0;
const HEAD_BTN_H: f32 = 20.0;
const BACK_W: f32 = 52.0;

/// Menu transitions: panel fade/slide in and out, category switch slide.
const ANIM_OPEN_S: f32 = 0.18;
const ANIM_CAT_S: f32 = 0.16;
const OPEN_SLIDE: f32 = 26.0;
const CAT_SLIDE: f32 = 24.0;

// Menu palette (ARGB).
const C_BORDER: u32 = 0xFF_39_40_4E;
const C_BG: u32 = 0xEE_13_16_1D;
const C_HEADER: u32 = 0xFF_1C_21_2C;
const C_DIVIDER: u32 = 0xFF_2A_30_3C;
const C_TEXT: u32 = 0xFF_F2_F4_F8;
const C_MUTED: u32 = 0xFF_8B_92_A3;
const C_ACCENT: u32 = 0xFF_5F_D3_A0;
const C_ROW: u32 = 0x26_FF_FF_FF;
const C_ROW_HOVER: u32 = 0x40_FF_FF_FF;
const C_ROW_ON: u32 = 0x33_5F_D3_A0;
const C_ROW_CYCLE: u32 = 0x24_8E_C7_FF;
const C_ROW_ACT: u32 = 0x26_FF_D1_66;
const C_ON_TXT: u32 = 0xFF_7E_E3_B0;
const C_CYCLE_TXT: u32 = 0xFF_9E_CF_FF;
const C_ACT_TXT: u32 = 0xFF_FF_D1_66;

const FRESH_MS: u64 = 250;
const SCREEN_MS: u64 = 250;
const TOUCH_PAD: f32 = 4.0;
const DRAG_THRESH: f32 = 8.0;

const PANEL_BG: u32 = 0xC0_10_10_10;
const HEAD_FG: u32 = 0xFF_FF_FF_FF;

/// One row of a second-level menu.
#[derive(Clone, Copy)]
enum Row {
    /// Toggles feature `feat[i]` listed in `FEAT_ZH`.
    Feat(usize),
    /// Cycles the Fast Place speed.
    Speed,
    /// Cycles the Periodic Attack speed.
    AttackSpeed,
    /// A Tweakeroo feature listed by name only (greyed, not clickable).
    Name(&'static str),
    /// Cycles the Precise Placement target facing.
    PreciseDir,
    /// Cycles the View Zoom factor.
    ZoomScale,
    /// Cycles the Sensitivity Override factor.
    Sensitivity,
    /// Cycles the custom interaction-distance preset pair.
    ReachPreset,
    /// MiniHUD feature toggle `mh[i]`.
    MhFeat(usize),
    /// Cycles MiniHUD font scale.
    MhScale,
    /// Cycles MiniHUD HUD position (top-left / top-right).
    MhPlace,
    /// Cycles MiniHUD color group `g` (text/background/light/chunk/biome/shape).
    MhColor(usize),
    /// MiniHUD feature not available from client-only APIs.
    Note(&'static str),
    /// Cycles the shared placement/breaking range limit.
    RangeCycle,
    /// Cycles the placement/breaking grid step.
    GridCycle,
    /// Cycles the custom flight speed factor.
    FlyCycle,
    /// One-shot: move to the next non-empty hotbar slot.
    HotbarNext,
    /// One-shot: move to a random non-empty hotbar slot.
    HotbarRandom,
    /// Habit Settings: write every switch and cycle choice to the cache.
    Save,
    /// Cycles the chat background preset.
    ChatBg,
}

use Row::{AttackSpeed, ChatBg, Feat, FlyCycle, GridCycle, HotbarNext, HotbarRandom, MhColor, MhFeat, MhPlace, MhScale, Name, Note, PreciseDir, RangeCycle, ReachPreset, Save, Sensitivity, Speed, ZoomScale};

/// MiniHUD 六大分类（与原版配置界面一致的分类顺序）。
const MH_CATS: [&str; 6] = [
    "1. 通用",
    "2. 颜色",
    "3. 信息行",
    "4. 结构",
    "5. 渲染器",
    "6. 形状",
];

/// MiniHUD 可开关功能，索引见 `MH_*` 常量。
const N_MH: usize = 37;
const MH_ON: usize = 0;
const MH_BG: usize = 1;
const MH_SHADOW: usize = 2;
const MH_INFO_POS: usize = 3;
const MH_INFO_BIOME: usize = 4;
const MH_INFO_TIME: usize = 5;
const MH_INFO_PERF: usize = 6;
const MH_INFO_PING: usize = 7;
const MH_INFO_ENTITIES: usize = 8;
const MH_INFO_BLOCK: usize = 9;
const MH_INFO_ENTITY: usize = 10;
const MH_INFO_LIGHT: usize = 11;
const MH_INFO_PLAYER: usize = 12;
const MH_INFO_SERVER: usize = 22;
const MH_RENDER_LIGHT: usize = 13;
const MH_RENDER_BIOME: usize = 14;
const MH_RENDER_CHUNK: usize = 15;
const MH_RENDER_SLIME: usize = 23;
const MH_RENDER_SPAWN: usize = 24;
const MH_RENDER_RANDOM: usize = 25;
const MH_RENDER_REGION: usize = 26;
const MH_STRUCT_MAIN: usize = 27;
const MH_STRUCT_FIRST: usize = 28;
const MH_STRUCT_IDS: [&[&str]; 9] = [
    &["minecraft:stronghold"],
    &["minecraft:monument"],
    &["minecraft:pillager_outpost"],
    &["minecraft:mineshaft", "minecraft:mineshaft_mesa"],
    &[
        "minecraft:village_plains",
        "minecraft:village_desert",
        "minecraft:village_savanna",
        "minecraft:village_snowy",
        "minecraft:village_taiga",
    ],
    &["minecraft:fortress"],
    &["minecraft:bastion_remnant"],
    &["minecraft:ancient_city"],
    &["minecraft:trial_chambers"],
];
const MH_STRUCT_NAMES: [&str; 9] = [
    "要塞",
    "海底神殿",
    "前哨站",
    "矿井",
    "村庄",
    "下界堡垒",
    "堡垒遗迹",
    "远古城市",
    "试炼密室",
];
const MH_SHAPE_SPAWN: usize = 16;
const MH_SHAPE_DESPAWN: usize = 17;
const MH_SHAPE_CYLINDER: usize = 18;
const MH_SHAPE_BOX: usize = 19;
const MH_SHAPE_CIRCLE: usize = 20;
const MH_SHAPE_TARGET: usize = 21;

const MH_ZH: [&str; N_MH] = [
    "MiniHUD 总开关",
    "信息行背景",
    "文字阴影",
    "坐标与朝向",
    "生物群系",
    "时间与天气",
    "FPS 与帧时间",
    "延迟",
    "玩家与实体",
    "目标方块",
    "目标实体",
    "光照等级",
    "玩家状态",
    "光照等级覆盖",
    "生物群系边界",
    "区块边界",
    "刷怪球",
    "消失球",
    "圆柱",
    "方框",
    "水平圆",
    "目标方块框",
    "世界种子与 TPS",
    "史莱姆区块",
    "出生点区块",
    "随机刻区块",
    "区域文件边界",
    "结构边界总开关",
    "要塞",
    "海底神殿",
    "前哨站",
    "矿井",
    "村庄",
    "下界堡垒",
    "堡垒遗迹",
    "远古城市",
    "试炼密室",
];

const MH_DEFAULT: [bool; N_MH] = [
    false, true, true,
    true, true, true, true, true, true, true, true, true, true,
    false, false, false,
    false, false, false, false, false, false,
    true,
    false, false, false, false,
    false,
    false, false, false, false, false, false, false, false, false,
];

const MH_SCALES: [f32; 4] = [0.75, 1.0, 1.25, 1.5];
const MH_SCALE_NAMES: [&str; 4] = ["0.75×", "1.0×", "1.25×", "1.5×"];
const MH_PLACES: [&str; 2] = ["左上", "右上"];
const MH_COLOR_ZH: [&str; 6] = [
    "文字颜色",
    "背景颜色",
    "光照覆盖色",
    "区块边框色",
    "生物群系边界色",
    "形状颜色",
];
const MH_TEXT_COLORS: [(&str, u32); 5] = [
    ("白", 0xFFFF_FFFF),
    ("绿", 0xFF_7E_E3_B0),
    ("黄", 0xFFFF_E0_66),
    ("青", 0xFF_7F_E7_F2),
    ("粉", 0xFFFF_9C_CF),
];
const MH_BG_COLORS: [(&str, u32); 5] = [
    ("黑", 0x80_00_00_00),
    ("深灰", 0x90_14_18_22),
    ("藏蓝", 0x90_10_20_38),
    ("棕", 0x90_30_20_18),
    ("墨绿", 0x90_10_30_28),
];
const MH_LINE_COLORS: [(&str, u32); 6] = [
    ("黄", 0xFFFF_E000),
    ("绿", 0xFF_5F_D3_A0),
    ("青", 0xFF_55_D7_FF),
    ("红", 0xFFFF_55_55),
    ("紫", 0xFF_B5_85_FF),
    ("白", 0xFFFF_FFFF),
];

const MH_LIGHT_SIDE: i32 = 21; // 半径 10 的地表光照数字网格
const MH_BIOME_RANGE: i32 = 4; // 原版 BIOME_OVERLAY_RANGE：左右各 4 区块
const MH_BIOME_SIDE: i32 = (MH_BIOME_RANGE * 2 + 1) * 16;
const MH_BIOME_CHUNK: i32 = MH_BIOME_RANGE * 2 + 1;

/// One page of the menu tree: 一级菜单 -> Tweakeroo 分类 -> Tweakeroo 功能；
/// MiniHUD 目前只有一级占位界面。
#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Root,
    Tweak,
    MiniHud,
    Cat(usize),
    MiniHudCat(usize),
}

fn page_depth(page: Page) -> i32 {
    match page {
        Page::Root => 0,
        Page::Tweak | Page::MiniHud => 1,
        Page::Cat(_) | Page::MiniHudCat(_) => 2,
    }
}

fn mh_color_value(group: usize, sel: usize) -> u32 {
    match group {
        0 => MH_TEXT_COLORS[sel % MH_TEXT_COLORS.len()].1,
        1 => MH_BG_COLORS[sel % MH_BG_COLORS.len()].1,
        _ => MH_LINE_COLORS[sel % MH_LINE_COLORS.len()].1,
    }
}

fn mh_color_name(group: usize, sel: usize) -> &'static str {
    match group {
        0 => MH_TEXT_COLORS[sel % MH_TEXT_COLORS.len()].0,
        1 => MH_BG_COLORS[sel % MH_BG_COLORS.len()].0,
        _ => MH_LINE_COLORS[sel % MH_LINE_COLORS.len()].0,
    }
}

fn mh_color_len(group: usize) -> usize {
    match group {
        0 => MH_TEXT_COLORS.len(),
        1 => MH_BG_COLORS.len(),
        _ => MH_LINE_COLORS.len(),
    }
}

/// MiniHUD 分类详情行。
fn rows_of_mh(cat: usize) -> &'static [Row] {
    match cat {
        0 => &[
            MhFeat(MH_ON),
            MhFeat(MH_BG),
            MhFeat(MH_SHADOW),
            MhScale,
            MhPlace,
            Save,
        ],
        1 => &[
            MhColor(0),
            MhColor(1),
            MhColor(2),
            MhColor(3),
            MhColor(4),
            MhColor(5),
        ],
        2 => &[
            MhFeat(MH_INFO_POS),
            MhFeat(MH_INFO_BIOME),
            MhFeat(MH_INFO_TIME),
            MhFeat(MH_INFO_PERF),
            MhFeat(MH_INFO_PING),
            MhFeat(MH_INFO_ENTITIES),
            MhFeat(MH_INFO_BLOCK),
            MhFeat(MH_INFO_ENTITY),
            MhFeat(MH_INFO_LIGHT),
            MhFeat(MH_INFO_PLAYER),
            MhFeat(MH_INFO_SERVER),
        ],
        3 => &[
            MhFeat(MH_STRUCT_MAIN),
            MhFeat(MH_STRUCT_FIRST),
            MhFeat(MH_STRUCT_FIRST + 1),
            MhFeat(MH_STRUCT_FIRST + 2),
            MhFeat(MH_STRUCT_FIRST + 3),
            MhFeat(MH_STRUCT_FIRST + 4),
            MhFeat(MH_STRUCT_FIRST + 5),
            MhFeat(MH_STRUCT_FIRST + 6),
            MhFeat(MH_STRUCT_FIRST + 7),
            MhFeat(MH_STRUCT_FIRST + 8),
        ],
        4 => &[
            MhFeat(MH_RENDER_LIGHT),
            MhFeat(MH_RENDER_BIOME),
            MhFeat(MH_RENDER_CHUNK),
            MhFeat(MH_RENDER_SLIME),
            MhFeat(MH_RENDER_SPAWN),
            MhFeat(MH_RENDER_RANDOM),
            MhFeat(MH_RENDER_REGION),
        ],
        5 => &[
            MhFeat(MH_SHAPE_SPAWN),
            MhFeat(MH_SHAPE_DESPAWN),
            MhFeat(MH_SHAPE_CYLINDER),
            MhFeat(MH_SHAPE_BOX),
            MhFeat(MH_SHAPE_CIRCLE),
            MhFeat(MH_SHAPE_TARGET),
            MhColor(5),
        ],
        _ => &[],
    }
}

/// Second-level rows of category `cat` (index into `CATS`).
fn rows_of(cat: usize) -> &'static [Row] {
    match cat {
        // 1. 放置
        0 => &[
            Feat(PRECISE),
            PreciseDir,
            Feat(0),
            Feat(1),
            GridCycle,
            Feat(2),
            RangeCycle,
            Feat(FLEX_PLACE),
            Feat(FAST_PLACE),
            Speed,
            Feat(FAKE_SNEAK),
            Feat(PERIOD_PLACE),
            Feat(ANGEL_BLOCK),
            Feat(REACH_OVERRIDE),
            ReachPreset,
        ],
        // 2. 物品
        1 => &[
            Feat(INV_PREVIEW),
            Feat(HAND_RESTOCK),
            Feat(SHULKER_PREVIEW),
            Feat(ITEM_GUARD),
            Feat(HOTBAR_SWITCH),
            Feat(AUTO_ELYTRA),
            Feat(AUTO_ROCKET),
            Feat(AUTO_WEAPON),
            Feat(HOTBAR_SCROLL),
            HotbarNext,
            HotbarRandom,
        ],
        // 3. 视角
        2 => &[
            Feat(ANGLE_SNAP),
            Feat(FREE_CAM),
            Feat(ZOOM),
            ZoomScale,
            Feat(SENSITIVITY),
            Sensitivity,
            Feat(INVERT_VIEW),
            Feat(SMOOTH_VIEW),
            Feat(AIM_LOCK),
            Feat(SNAP_AIM),
            Feat(SNAP_AIM_LOCK),
            Feat(PERMA_SNEAK),
            Feat(PERMA_SPRINT),
            Feat(PERMA_SWIM),
            Feat(SNEAK_1152),
            Feat(FLY_SPEED),
            FlyCycle,
            Feat(FLY_BRAKE),
        ],
        // 4. 破坏
        3 => &[
            Feat(BREAK_REPLACE),
            Feat(PERIOD_ATTACK),
            AttackSpeed,
            Feat(FAST_LEFT_CLICK),
            Feat(HOLD_ATTACK),
            Feat(MINE_GUARD),
            Feat(FAST_BREAK),
            Feat(AUTO_TOOL),
            Feat(BREAK_RESTRICT),
            Feat(BREAK_GRID),
            Feat(BREAK_TYPE),
            RangeCycle,
            GridCycle,
        ],
        // 5. 渲染
        4 => &[
            Feat(BRIGHT),
            Feat(NO_VIGNETTE),
            Feat(NO_PUMPKIN),
            Feat(NO_PORTAL_OVERLAY),
            Feat(NO_NAUSEA_OVERLAY),
            Feat(ENTITY_HITBOX),
            Feat(MINIMAP_FEAT),
            Feat(CHUNK_SHOW),
            Feat(NO_ARMOR_STAND),
            Feat(NO_DEAD_RENDER),
            Feat(NO_SCAFFOLD_RENDER),
            Feat(NO_OFFHAND),
            Feat(NO_VIEW_BOB),
            Feat(NO_ENTITY_SHADOW),
            Feat(RENDER_INVISIBLE),
            Feat(NO_ENTITY_RENDER),
            Feat(NO_SPAWNER_MOB),
            Feat(NO_BEACON_BEAM),
            Feat(NO_BLOCK_ENTITY),
            Feat(NO_CHUNK_RENDER),
            Feat(NO_WORLD_BORDER),
        ],
        // 6. 禁用原版
        5 => &[
            Feat(NO_WEATHER),
            Feat(NO_RAIN),
            Feat(NO_PARTICLES),
            Feat(NO_BREAK_PART),
            Feat(NO_DEATH),
            Feat(NO_OVERWORLD_FOG),
            Feat(NO_NETHER_FOG),
            Feat(ALL_TERRAIN_FOG),
            Feat(RENDER_DIST_FOG),
            Feat(WATER_VIS),
            Feat(LAVA_VIS),
            Feat(NO_FIRE_OVERLAY),
            Feat(NO_NETHER_PORTAL_SOUND),
            Feat(NO_SIGN_GUI),
            Feat(NO_PORTAL_GUI),
            Feat(NO_SHULKER_TOOLTIP),
            Feat(NO_SWITCH_ANIM),
            Feat(NO_AXE_STRIP),
            Feat(NO_SHOVEL_PATH),
            Feat(NO_SLIME_SLOW),
            Feat(NO_OBSERVER),
            Feat(NO_BAT),
            Feat(NO_DEAD_TARGET),
            Feat(NO_BOSS_BAR),
            Feat(NO_SCOREBOARD),
            Feat(NO_EFFECT_HUD),
            Feat(NO_INV_EFFECTS),
            Feat(NO_INFESTED_TAB),
            Feat(TAB_LIST_ALWAYS),
            Feat(NO_CLIENT_ENTITY_TICK),
            Feat(NO_CLIENT_BE_TICK),
            ChatBg,
        ],
        // 7. 杂项工具
        6 => &[
            Feat(SCULK_PULSE_LONG),
            Feat(STRUCT_LIMIT_LARGE),
            Feat(FILL_LIMIT_LARGE),
            Feat(DEATH_COORDS),
            Feat(POTION_WARNING),
            Feat(HOLD_USE),
        ],
        // 8. 习惯设置
        7 => &[Save],
        _ => &[],
    }
}

struct Ui {
    open: bool,
    /// 当前页面：一级菜单 / Tweakeroo 分类 / MiniHUD 占位页 / Tweakeroo 分类详情。
    page: Page,
    /// The saved settings were loaded into `feat`/cycle choices this world.
    loaded: bool,
    /// Until this millisecond the 保存设置 row shows the saved mark.
    saved_until: u64,
    /// 保存设置 was tapped: the next tick writes the cache.
    pending_save: bool,
    /// Panel visibility 0 (closed) .. 1 (open): animated toward `open`.
    vis: f32,
    /// 当前屏幕上显示的页面、正在滑出的页面，以及切换进度 0..1。
    page_cur: Page,
    page_prev: Option<Page>,
    page_t: f32,
    /// Millisecond timestamp of the previous drawn frame (for the animations).
    last_ms: u64,
    feat: [bool; N],
    speed: usize,
    /// Periodic Attack speed preset index into `ATK_SPEEDS`.
    atk_speed: usize,
    zoom: usize,
    sens: usize,
    /// Shared placement/breaking range and grid step, plus flight speed factor.
    range_idx: usize,
    grid_idx: usize,
    fly_idx: usize,
    /// Precise Placement target facing preset index into `PRECISE_DIRS`.
    pdir: usize,
    /// View runtime: the rotation last written by `view_adjust`.
    prev_ok: bool,
    prev_yaw: f32,
    prev_pitch: f32,
    /// Free Camera runtime: detached camera position and look angles, and whether
    /// the camera is currently detached (initialized at the player's eye).
    fc_active: bool,
    fc_pos: [f64; 3],
    fc_yaw: f32,
    fc_pitch: f32,
    /// Smooth View residual look delta in degrees, flushed after the tick.
    smooth_yaw: f32,
    smooth_pitch: f32,
    /// Fast Place runtime: ticks counted since the last placement, and whether
    /// `key.use` was already held on the previous tick.
    fp_acc: u32,
    fp_hold: bool,
    /// Fake Sneak runtime: a packet with the shift bit is outstanding.
    fs_sent: bool,
    /// Auto Tool warning throttle: the low-durability tool already announced.
    auto_fail_item: Option<mod_api::ItemKey>,
    /// Bitmask of feature toggles last sent to the server, and ticks since the last sync.
    sync_mask: u128,
    sync_acc: u32,
    /// Ticks since the last Periodic Place / Periodic Attack / Scaffold click.
    pp_acc: u32,
    pa_acc: u32,
    sc_acc: u32,
    rp_ticks: u32,
    /// Millisecond timestamp until which "替换失败" stays on screen.
    toast_until: u64,
    btn: [f32; 4],
    /// HUD button of Hotbar Switch (快捷栏切换).
    hs_btn: [f32; 4],
    panel: [f32; 4],
    close: [f32; 4],
    back: [f32; 4],
    rows: [[f32; 4]; MAX_ROWS],
    row_count: usize,
    held: bool,
    /// Where the floating button was dragged to (top-left, GUI pixels); None = default spot.
    btn_pos: Option<[f32; 2]>,
    /// Pointer is down on the floating button: a tap opens, a drag moves it.
    drag: bool,
    drag_off: [f32; 2],
    drag_from: [f32; 2],
    drag_moved: bool,
    drag_touch: bool,
    /// Scheme 5: when to auto-hide the button after the menu closed.
    hide_at: Option<u64>,
    /// The floating button is currently hidden (still tappable at `btn`).
    hidden: bool,
    /// Last frame's menu state, to notice a close and start the hide timer.
    was_open: bool,
    /// Last tap in the right-side zone, for double-tap reveal while hidden.
    tap_ms: u64,
    tap_pos: [f32; 2],
    /// Auto Switch Elytra: fall-flying state seen on the previous client tick.
    prev_glide: bool,
    /// Auto Switch Elytra: the player was airborne under this feature, so
    /// landing should put the best chestplate back on.
    elytra_air: bool,
    /// Auto Switch Elytra: whether the jump key was down on the previous tick.
    prev_jump: bool,
    /// Auto Switch Elytra: timestamp of the previous jump-key press.
    jump_tap_ms: u64,
    /// Batch runtime state: aim lock, one-shot snap, death/potion notices.
    aim_locked: bool,
    aim_yaw: f32,
    aim_pitch: f32,
    snap_done: bool,
    death_reported: bool,
    potion_warned: Vec<String>,
    fast_left_acc: u32,
    hold_atk_prev: bool,
    hold_use_prev: bool,
    sprint_owned: bool,
    sneak_owned: bool,
    scaffold_hidden: bool,
    prev_attack_down: bool,
    /// MiniHUD feature toggles and cycle choices.
    mh: [bool; N_MH],
    mh_scale: usize,
    mh_place: usize,
    mh_colors: [usize; 6],
    reach_idx: usize,
    chat_bg: usize,
    mh_sync_ms: u64,
    // Menu list scrolling (swipe/drag): visible offset and active drag state.
    scroll: usize,
    row_base: usize,
    scroll_max: usize,
    scroll_active: bool,
    scroll_moved: bool,
    scroll_from: [f32; 2],
    scroll_start: usize,
    pending_tap: Option<(Page, usize)>,
}

impl Ui {
    const fn new() -> Self {
        Ui {
            open: false,
            page: Page::Root,
            loaded: false,
            saved_until: 0,
            pending_save: false,
            vis: 0.0,
            page_cur: Page::Root,
            page_prev: None,
            page_t: 1.0,
            last_ms: 0,
            feat: [false; N],
            speed: DEFAULT_SPEED,
            atk_speed: DEFAULT_ATK_SPEED,
            zoom: DEFAULT_ZOOM,
            sens: DEFAULT_SENS,
            range_idx: DEFAULT_RANGE_IDX,
            grid_idx: DEFAULT_GRID_IDX,
            fly_idx: DEFAULT_FLY_IDX,
            pdir: DEFAULT_PRECISE_DIR,
            prev_ok: false,
            prev_yaw: 0.0,
            prev_pitch: 0.0,
            fc_active: false,
            fc_pos: [0.0; 3],
            fc_yaw: 0.0,
            fc_pitch: 0.0,
            smooth_yaw: 0.0,
            smooth_pitch: 0.0,
            fp_acc: 0,
            fp_hold: false,
            fs_sent: false,
            auto_fail_item: None,
            sync_mask: u128::MAX,
            sync_acc: 0,
            pp_acc: 0,
            pa_acc: 0,
            sc_acc: 0,
            rp_ticks: 0,
            toast_until: 0,
            btn: [0.0; 4],
            hs_btn: [0.0; 4],
            panel: [0.0; 4],
            close: [0.0; 4],
            back: [0.0; 4],
            rows: [[0.0; 4]; MAX_ROWS],
            row_count: 0,
            held: false,
            btn_pos: None,
            drag: false,
            drag_off: [0.0; 2],
            drag_from: [0.0; 2],
            drag_moved: false,
            drag_touch: false,
            hide_at: None,
            hidden: false,
            was_open: false,
            tap_ms: 0,
            tap_pos: [0.0; 2],
            prev_glide: false,
            elytra_air: false,
            prev_jump: false,
            jump_tap_ms: 0,
            aim_locked: false,
            aim_yaw: 0.0,
            aim_pitch: 0.0,
            snap_done: false,
            death_reported: false,
            potion_warned: Vec::new(),
            fast_left_acc: 0,
            hold_atk_prev: false,
            hold_use_prev: false,
            sprint_owned: false,
            sneak_owned: false,
            scaffold_hidden: false,
            prev_attack_down: false,
            mh: MH_DEFAULT,
            mh_scale: 1,
            mh_place: 0,
            mh_colors: [0, 0, 0, 0, 1, 2],
            reach_idx: 0,
            chat_bg: CHAT_BG_DEFAULT,
            mh_sync_ms: 0,
            scroll: 0,
            row_base: 0,
            scroll_max: 0,
            scroll_active: false,
            scroll_moved: false,
            scroll_from: [0.0; 2],
            scroll_start: 0,
            pending_tap: None,
        }
    }
}

static UI: Mutex<Ui> = Mutex::new(Ui::new());
/// GUI-pixel size of the HUD, saved every frame by `draw`: `touch_input` reports
/// the finger as 0..1 of the render surface, so it is scaled by this (not by
/// `event.surface`, which is in physical pixels and off by the GUI scale).
static HUD_SIZE: Mutex<[f32; 2]> = Mutex::new([0.0, 0.0]);
static DRAWN: AtomicU64 = AtomicU64::new(0);
static SCREEN_SEEN: AtomicU64 = AtomicU64::new(0);

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

fn fresh(host: &dyn ClientHost) -> bool {
    host.millis()
        .saturating_sub(DRAWN.load(Ordering::Relaxed))
        < FRESH_MS
}

fn screen_up(host: &dyn ClientHost) -> bool {
    host.millis()
        .saturating_sub(SCREEN_SEEN.load(Ordering::Relaxed))
        < SCREEN_MS
}

fn hit(rect: [f32; 4], point: [f32; 2], pad: f32) -> bool {
    rect[2] > 0.0
        && rect[3] > 0.0
        && point[0] >= rect[0] - pad
        && point[0] <= rect[0] + rect[2] + pad
        && point[1] >= rect[1] - pad
        && point[1] <= rect[1] + rect[3] + pad
}

/// Whether the vanilla gameplay mapping `name` is currently held down.
fn key_down(host: &dyn ClientHost, name: &str) -> bool {
    host.mapping(name)
        .ok()
        .flatten()
        .is_some_and(|m| m.down)
}

/// Physical key/mouse state behind a vanilla mapping (ignores toggles and our writes).
fn mapping_physical(host: &dyn ClientHost, name: &str) -> bool {
    host.mapping_physical_down(name)
        .ok()
        .flatten()
        .unwrap_or(false)
}

/// Keep a vanilla toggle-capable mapping (sneak/sprint) in the wanted state
/// without ever leaving it stuck:
///   * Vanilla "Toggle Sneak/Sprint" makes `set_mapping_down(key, false)` a
///     no-op and `set_mapping_down(key, true)` flip the state. So releasing
///     tries `false` first and, if the mapping is still down, flips it with `true`.
///   * `owned` records that our mod is the one holding the mapping; a mapping the
///     player already holds (toggle or physical key) is not claimed or released.
fn sync_owned_mapping(
    host: &mut dyn ClientHost,
    key: &str,
    owned: bool,
    want: bool,
    can_act: bool,
) -> bool {
    if !want {
        if owned && !mapping_physical(host, key) {
            let _ = host.set_mapping_down(key, false);
            if key_down(host, key) {
                // Toggle option on: set_down(false) did nothing, set_down(true) flips it up.
                let _ = host.set_mapping_down(key, true);
            }
        }
        return false;
    }
    if owned && key_down(host, key) {
        return true;
    }
    if !can_act || key_down(host, key) {
        return false;
    }
    let _ = host.set_mapping_down(key, true);
    key_down(host, key)
}

/// The flags byte the game itself would pack from the held movement keys.
fn real_flags(host: &dyn ClientHost) -> u8 {
    u8::from(key_down(host, "key.forward"))
        | u8::from(key_down(host, "key.back")) << 1
        | u8::from(key_down(host, "key.left")) << 2
        | u8::from(key_down(host, "key.right")) << 3
        | u8::from(key_down(host, "key.jump")) << 4
        | u8::from(key_down(host, "key.sneak")) << 5
        | u8::from(key_down(host, "key.sprint")) << 6
}


/// Submit a raw `minecraft:player_input` with `flags` as its whole body.
fn send_input(host: &mut dyn ClientHost, flags: u8) -> bool {
    let Ok(id) = Identifier::parse("minecraft:player_input") else {
        return false;
    };
    host.send_packet(ServerboundPlayPacket::new(id, vec![flags]))
        .is_ok()
}

fn fade(c: u32, a: f32) -> u32 {
    let a = a.clamp(0.0, 1.0);
    let base = (c >> 24) & 0xFF;
    let na = ((base as f32) * a).round() as u32;
    (c & 0x00FF_FFFF) | (na.min(0xFF) << 24)
}

fn ease_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t) * (1.0 - t) * (1.0 - t)
}

#[derive(Clone, Copy)]
struct MenuSnap {
    feat: [bool; N],
    speed: usize,
    atk_speed: usize,
    zoom: usize,
    sens: usize,
    range_idx: usize,
    grid_idx: usize,
    fly_idx: usize,
    pdir: usize,
    saved_until: u64,
    mh: [bool; N_MH],
    mh_scale: usize,
    mh_place: usize,
    mh_colors: [usize; 6],
    reach_idx: usize,
    chat_bg: usize,
    scroll: usize,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Cat,
    On,
    Off,
    Cycle,
    Action,
    Saved,
    Disabled,
}

struct Item {
    label: String,
    right: String,
    kind: Kind,
    clickable: bool,
}

fn menu_items(page: Page, snap: &MenuSnap, now: u64) -> Vec<Item> {
    let speed = snap.speed % SPEEDS.len();
    let atk_speed = snap.atk_speed % ATK_SPEEDS.len();
    let zoom = snap.zoom % ZOOM_FACTORS.len();
    let sens = snap.sens % SENS_FACTORS.len();
    let range_i = snap.range_idx % RANGE_OPTIONS.len();
    let grid_i = snap.grid_idx % GRID_OPTIONS.len();
    let fly_i = snap.fly_idx % FLY_FACTORS.len();
    let pdir = snap.pdir % PRECISE_DIRS.len();
    let just_saved = now < snap.saved_until;
    let mut items = Vec::new();
    match page {
        Page::Root => {
            for (i, name) in ["Tweakeroo", "MiniHUD"].iter().enumerate() {
                items.push(Item {
                    label: format!("{}. {}", i + 1, name),
                    right: "›".to_owned(),
                    kind: Kind::Cat,
                    clickable: true,
                });
            }
        }
        Page::Tweak => {
            for (i, c) in CATS.iter().enumerate() {
                let name = c.split_once('.').map_or(*c, |(_, n)| n.trim());
                items.push(Item {
                    label: format!("{}. {}", i + 1, name),
                    right: "›".to_owned(),
                    kind: Kind::Cat,
                    clickable: true,
                });
            }
        }
        Page::MiniHud => {
            for (i, c) in MH_CATS.iter().enumerate() {
                let name = c.split_once('.').map_or(*c, |(_, n)| n.trim());
                items.push(Item {
                    label: format!("{}. {}", i + 1, name),
                    right: "›".to_owned(),
                    kind: Kind::Cat,
                    clickable: true,
                });
            }
        }
        Page::MiniHudCat(c) => {
            for r in rows_of_mh(c) {
                match *r {
                    Row::MhFeat(i) => items.push(Item {
                        label: MH_ZH[i].to_owned(),
                        right: if snap.mh[i] { "开".into() } else { "关".into() },
                        kind: if snap.mh[i] { Kind::On } else { Kind::Off },
                        clickable: true,
                    }),
                    Row::MhScale => items.push(Item {
                        label: "字体缩放".to_owned(),
                        right: format!("{} ›", MH_SCALE_NAMES[snap.mh_scale % MH_SCALES.len()]),
                        kind: Kind::Cycle,
                        clickable: true,
                    }),
                    Row::MhPlace => items.push(Item {
                        label: "HUD 位置".to_owned(),
                        right: format!("{} ›", MH_PLACES[snap.mh_place % MH_PLACES.len()]),
                        kind: Kind::Cycle,
                        clickable: true,
                    }),
                    Row::MhColor(g) => items.push(Item {
                        label: MH_COLOR_ZH[g.min(5)].to_owned(),
                        right: format!("{} ›", mh_color_name(g, snap.mh_colors[g.min(5)])),
                        kind: Kind::Cycle,
                        clickable: true,
                    }),
                    Row::Note(n) => items.push(Item {
                        label: n.to_owned(),
                        right: "需服务端".to_owned(),
                        kind: Kind::Disabled,
                        clickable: false,
                    }),
                    Row::Save => items.push(Item {
                        label: "保存设置".to_owned(),
                        right: if just_saved { "已保存 ✓".into() } else { "写入缓存".into() },
                        kind: if just_saved { Kind::Saved } else { Kind::Action },
                        clickable: true,
                    }),
                    _ => {}
                }
            }
        }
        Page::Cat(c) => {
            let rs = rows_of(c);
            if rs.is_empty() {
                items.push(Item {
                    label: "（暂无功能）".to_owned(),
                    right: String::new(),
                    kind: Kind::Disabled,
                    clickable: false,
                });
            }
            for r in rs {
                match *r {
                    Row::Feat(i) => items.push(Item {
                        label: FEAT_ZH[i].to_owned(),
                        right: if snap.feat[i] { "开".into() } else { "关".into() },
                        kind: if snap.feat[i] { Kind::On } else { Kind::Off },
                        clickable: true,
                    }),
                    Row::Speed => items.push(Item {
                        label: "放置速度".to_owned(),
                        right: format!("{} ›", SPEED_NAMES[speed]),
                        kind: Kind::Cycle,
                        clickable: true,
                    }),
                    Row::AttackSpeed => items.push(Item {
                        label: "攻击速度".to_owned(),
                        right: format!("{} ›", ATK_SPEED_NAMES[atk_speed]),
                        kind: Kind::Cycle,
                        clickable: true,
                    }),
                    Row::PreciseDir => items.push(Item {
                        label: "精准朝向".to_owned(),
                        right: format!("{} ›", PRECISE_DIR_NAMES[pdir]),
                        kind: Kind::Cycle,
                        clickable: true,
                    }),
                    Row::ZoomScale => items.push(Item {
                        label: "缩放倍率".to_owned(),
                        right: format!("{} ›", ZOOM_NAMES[zoom]),
                        kind: Kind::Cycle,
                        clickable: true,
                    }),
                    Row::Sensitivity => items.push(Item {
                        label: "灵敏度".to_owned(),
                        right: format!("{} ›", SENS_NAMES[sens]),
                        kind: Kind::Cycle,
                        clickable: true,
                    }),
                    Row::ReachPreset => items.push(Item {
                        label: "交互距离 方/实".to_owned(),
                        right: format!("{} ›", REACH_NAMES[snap.reach_idx % REACH_NAMES.len()]),
                        kind: Kind::Cycle,
                        clickable: true,
                    }),
                    Row::RangeCycle => items.push(Item {
                        label: "范围限制 格".to_owned(),
                        right: format!("{} ›", RANGE_NAMES[range_i]),
                        kind: Kind::Cycle,
                        clickable: true,
                    }),
                    Row::GridCycle => items.push(Item {
                        label: "网格步长".to_owned(),
                        right: format!("{} 格 ›", GRID_NAMES[grid_i]),
                        kind: Kind::Cycle,
                        clickable: true,
                    }),
                    Row::FlyCycle => items.push(Item {
                        label: "飞行倍率".to_owned(),
                        right: format!("{} ›", FLY_NAMES[fly_i]),
                        kind: Kind::Cycle,
                        clickable: true,
                    }),
                    Row::HotbarNext => items.push(Item {
                        label: "快捷栏循环切换".to_owned(),
                        right: "点击切换".to_owned(),
                        kind: Kind::Action,
                        clickable: true,
                    }),
                    Row::HotbarRandom => items.push(Item {
                        label: "快捷栏随机切换".to_owned(),
                        right: "点击随机".to_owned(),
                        kind: Kind::Action,
                        clickable: true,
                    }),
                    Row::Name(n) => items.push(Item {
                        label: n.to_owned(),
                        right: "需接口".to_owned(),
                        kind: Kind::Disabled,
                        clickable: false,
                    }),
                    Row::ChatBg => items.push(Item {
                        label: "聊天背景".to_owned(),
                        right: format!("{} ›", CHAT_BG_NAMES[snap.chat_bg % CHAT_BG_NAMES.len()]),
                        kind: Kind::Cycle,
                        clickable: true,
                    }),
                    Row::Save => items.push(Item {
                        label: "保存设置".to_owned(),
                        right: if just_saved { "已保存 ✓".into() } else { "写入缓存".into() },
                        kind: if just_saved { Kind::Saved } else { Kind::Action },
                        clickable: true,
                    }),
                    _ => {}
                }
            }
        }
    }
    items
}

#[derive(Clone, Copy)]
struct Layer {
    panel: [f32; 4],
    close: [f32; 4],
    back: [f32; 4],
    rows: [[f32; 4]; MAX_ROWS],
    count: usize,
    base: usize,
    max_scroll: usize,
}

/// Draws one menu page (`page`) shifted by `off_x` and faded by `alpha`.
/// Returns the rects it drew for hit testing.
fn draw_layer(
    host: &dyn ClientHost,
    event: &mut GuiRenderPostEvent<'_>,
    size: [f32; 2],
    snap: &MenuSnap,
    page: Page,
    off_x: f32,
    alpha: f32,
    now: u64,
) -> Layer {
    let cursor = host.cursor();
    let items = menu_items(page, snap, now);
    let title_text = match page {
        Page::Root | Page::Tweak => "Tweakeroo 菜单".to_owned(),
        Page::MiniHud => "MiniHUD 菜单".to_owned(),
        Page::MiniHudCat(c) => format!("MiniHUD  ·  {}", MH_CATS[c.min(MH_CATS.len() - 1)]),
        Page::Cat(c) => format!("Tweakeroo  ·  {}", CATS[c.min(N_CATS - 1)]),
    };
    let has_back = page != Page::Root;
    let chrome = if has_back {
        BACK_W + 8.0 + HEAD_BTN_W + 18.0
    } else {
        HEAD_BTN_W + 18.0
    };
    let mut want_w = event.batch.text_width(&title_text) + chrome + PANEL_PAD * 2.0;
    for it in &items {
        let tw = event.batch.text_width(&it.label)
            + if it.right.is_empty() {
                0.0
            } else {
                event.batch.text_width(&it.right) + 16.0
            };
        want_w = want_w.max(tw + 28.0 + PANEL_PAD * 2.0);
    }
    let row_w = want_w
        .max(PANEL_MIN_W)
        .min((size[0] - BTN_MARGIN * 2.0).max(PANEL_MIN_W));
    // 只显示屏幕放得下的行数，其余用上下滑动查看。
    let row_step = ROW_H + ROW_GAP;
    let fixed_h = PANEL_PAD * 2.0 + PANEL_HEAD;
    let avail_h = (size[1] - BTN_MARGIN * 2.0 - fixed_h).max(row_step);
    let max_vis = ((avail_h / row_step).floor() as usize).clamp(1, MAX_ROWS);
    let vis_count = items.len().min(max_vis);
    let scroll_max = items.len().saturating_sub(vis_count);
    let scroll = snap.scroll.min(scroll_max);
    let body = vis_count as f32 * row_step;
    let h = fixed_h + body;
    let mut x = size[0] - row_w - BTN_MARGIN;
    if x < BTN_MARGIN {
        x = BTN_MARGIN;
    }
    let mut y = ((size[1] - h) * 0.5).round();
    if y + h > size[1] - BTN_MARGIN {
        y = size[1] - h - BTN_MARGIN;
    }
    if y < BTN_MARGIN {
        y = BTN_MARGIN;
    }
    let x = x + off_x;
    let panel = [x, y, row_w, h];
    let a = alpha;
    // Panel: 1px border, body, header band and divider.
    event.batch.fill(panel, fade(C_BORDER, a));
    event.batch.fill(
        [x + 1.0, y + 1.0, row_w - 2.0, h - 2.0],
        fade(C_BG, a),
    );
    event.batch.fill(
        [x + 1.0, y + 1.0, row_w - 2.0, PANEL_HEAD - 1.0],
        fade(C_HEADER, a),
    );
    event.batch.fill(
        [x + 1.0, y + PANEL_HEAD, row_w - 2.0, 1.0],
        fade(C_DIVIDER, a),
    );
    // Left accent bar on the header.
    event
        .batch
        .fill([x + 1.0, y + 1.0, 3.0, PANEL_HEAD - 1.0], fade(C_ACCENT, a));

    // Header buttons: [‹ 返回]  title .... [关闭]
    let close = [
        x + row_w - PANEL_PAD - HEAD_BTN_W,
        y + (PANEL_HEAD - HEAD_BTN_H) * 0.5,
        HEAD_BTN_W,
        HEAD_BTN_H,
    ];
    let mut back = [0.0; 4];
    let hy = y + (PANEL_HEAD - HEAD_BTN_H) * 0.5;
    if has_back {
        back = [x + PANEL_PAD + 2.0, hy, BACK_W, HEAD_BTN_H];
        let hov = cursor[0] >= back[0]
            && cursor[0] <= back[0] + back[2]
            && cursor[1] >= back[1]
            && cursor[1] <= back[1] + back[3];
        event
            .batch
            .fill(back, fade(if hov { 0x66_FF_FF_FF } else { 0x2E_FF_FF_FF }, a));
        event.batch.fill(
            [back[0], back[1], back[2], 1.0],
            fade(if hov { 0x99_FF_FF_FF } else { 0x40_FF_FF_FF }, a),
        );
        let bw = event.batch.text_width("返回");
        event.batch.text(
            "返回",
            [back[0] + (BACK_W - bw) * 0.5, back[1] + 5.0],
            fade(C_TEXT, a),
            false,
        );
    }
    let hov = cursor[0] >= close[0]
        && cursor[0] <= close[0] + close[2]
        && cursor[1] >= close[1]
        && cursor[1] <= close[1] + close[3];
    event
        .batch
        .fill(close, fade(if hov { 0x77_E0_6C_6C } else { 0x33_FF_FF_FF }, a));
    event
        .batch
        .fill([close[0], close[1], close[2], 1.0], fade(0x55_FF_FF_FF, a));
    let cw = event.batch.text_width("关闭");
    event.batch.text(
        "关闭",
        [close[0] + (HEAD_BTN_W - cw) * 0.5, close[1] + 5.0],
        fade(C_TEXT, a),
        false,
    );

    let tx = if has_back {
        back[0] + back[2] + 8.0
    } else {
        x + PANEL_PAD + 6.0
    };
    event.batch.text(
        &title_text,
        [tx, y + (PANEL_HEAD - 8.0) * 0.5 - 1.0],
        fade(C_TEXT, a),
        false,
    );

    let mut rows = [[0.0; 4]; MAX_ROWS];
    let mut count = 0usize;
    let mut ry = y + PANEL_HEAD + 6.0 + PANEL_PAD * 0.5;
    for (k, (_, it)) in items.iter().enumerate().skip(scroll).take(vis_count).enumerate() {
        if k >= MAX_ROWS {
            break;
        }
        let rect = [x + PANEL_PAD, ry, row_w - PANEL_PAD * 2.0, ROW_H];
        rows[k] = rect;
        count += 1;
        let hov = it.clickable
            && cursor[0] >= rect[0]
            && cursor[0] <= rect[0] + rect[2]
            && cursor[1] >= rect[1]
            && cursor[1] <= rect[1] + rect[3];
        let bg = match it.kind {
            Kind::On => C_ROW_ON,
            Kind::Off | Kind::Cat => C_ROW,
            Kind::Cycle => C_ROW_CYCLE,
            Kind::Action | Kind::Saved => C_ROW_ACT,
            Kind::Disabled => 0,
        };
        if bg != 0 {
            event.batch.fill(rect, fade(bg, a));
        }
        if hov {
            event.batch.fill(rect, fade(C_ROW_HOVER, a));
        }
        let bar = match it.kind {
            Kind::On => Some(C_ACCENT),
            Kind::Cycle => Some(0xFF_8E_C7_FF),
            Kind::Action | Kind::Saved => Some(C_ACT_TXT),
            Kind::Cat if hov => Some(C_ACCENT),
            _ => None,
        };
        if let Some(c) = bar {
            event
                .batch
                .fill([rect[0], rect[1], 2.5, rect[3]], fade(c, a));
        }
        let tc = match it.kind {
            Kind::Disabled => C_MUTED,
            Kind::On | Kind::Saved => C_ON_TXT,
            Kind::Cat | Kind::Off | Kind::Cycle | Kind::Action => C_TEXT,
        };
        event
            .batch
            .text(&it.label, [rect[0] + 10.0, rect[1] + 8.0], fade(tc, a), false);
        if !it.right.is_empty() {
            let rc = match it.kind {
                Kind::Disabled | Kind::Cat | Kind::Off => C_MUTED,
                Kind::On | Kind::Saved => C_ON_TXT,
                Kind::Cycle => C_CYCLE_TXT,
                Kind::Action => C_ACT_TXT,
            };
            let rw = event.batch.text_width(&it.right);
            event.batch.text(
                &it.right,
                [rect[0] + rect[2] - rw - 9.0, rect[1] + 8.0],
                fade(rc, a),
                false,
            );
        }
        ry += ROW_H + ROW_GAP;
    }
    if scroll_max > 0 {
        let track_x = x + row_w - 5.0;
        let track_y = y + PANEL_HEAD + 8.0;
        let track_h = (h - PANEL_HEAD - PANEL_PAD * 2.0).max(8.0);
        event.batch.fill([track_x, track_y, 2.5, track_h], fade(0x33_FF_FF_FF, a));
        let total = items.len().max(1) as f32;
        let thumb_h = (track_h * vis_count as f32 / total).max(14.0);
        let thumb_y = track_y
            + (track_h - thumb_h) * scroll as f32 / scroll_max.max(1) as f32;
        event.batch.fill([track_x, thumb_y, 2.5, thumb_h], fade(C_ACCENT, a));
    }
    Layer {
        panel,
        close,
        back,
        rows,
        count,
        base: scroll,
        max_scroll: scroll_max,
    }
}

/// Default / dragged position of the floating round button.
fn float_btn_rect(size: [f32; 2], pos: Option<[f32; 2]>) -> [f32; 4] {
    let d = FLOAT_D;
    let mut bx = size[0] - d - BTN_MARGIN;
    let mut by = (size[1] * 0.42).round();
    if let Some(p) = pos {
        bx = p[0].clamp(BTN_MARGIN, (size[0] - d - BTN_MARGIN).max(BTN_MARGIN));
        by = p[1].clamp(BTN_MARGIN, (size[1] - d - BTN_MARGIN).max(BTN_MARGIN));
    }
    [bx, by, d, d]
}


struct MhCache {
    built_ms: u64,
    biome_built_ms: u64,
    center: [i32; 2],
    biome_center: [i32; 2],
    light_on: bool,
    biome_on: bool,
    light: Vec<Option<(i32, i32, i32, u8, u8)>>,
    biome: Vec<Option<String>>,
    biome_origin: [i32; 2],
    struct_gen: u64,
    struct_h: Vec<i32>,
}

impl MhCache {
    const fn new() -> Self {
        Self {
            built_ms: 0,
            biome_built_ms: 0,
            center: [i32::MAX, i32::MAX],
            biome_center: [i32::MAX, i32::MAX],
            light_on: false,
            biome_on: false,
            light: Vec::new(),
            biome: Vec::new(),
            biome_origin: [0, 0],
            struct_gen: u64::MAX,
            struct_h: Vec::new(),
        }
    }
}

static MH_CACHE: Mutex<MhCache> = Mutex::new(MhCache::new());

/// 单个已加载结构的同步信息：起点位置与结构起点整体包容盒。
#[derive(Clone)]
struct MhStructInfo {
    kind: u8,
    at: [i32; 3],
    bounds: Option<[i32; 6]>,
}

/// 客户端缓存的服务端 MiniHUD 快照（种子、TPS、出生点、已加载结构边界）。
#[derive(Clone)]
struct MhServerSync {
    recv_ms: u64,
    seed: Option<i64>,
    tps: f32,
    mspt: f64,
    spawn: Option<[i32; 3]>,
    spawn_radius: i32,
    structs: Vec<MhStructInfo>,
    serial: u64,
}

impl MhServerSync {
    const fn new() -> Self {
        Self {
            recv_ms: 0,
            seed: None,
            tps: 0.0,
            mspt: 0.0,
            spawn: None,
            spawn_radius: 2,
            structs: Vec::new(),
            serial: 0,
        }
    }
}

static MH_SDATA: Mutex<MhServerSync> = Mutex::new(MhServerSync::new());
const MH_CHANNEL: &str = "tweakeroo:mh";

fn mh_put_i32(b: &mut Vec<u8>, v: i32) {
    b.extend_from_slice(&v.to_le_bytes());
}
fn mh_put_u16(b: &mut Vec<u8>, v: u16) {
    b.extend_from_slice(&v.to_le_bytes());
}
fn mh_put_f32(b: &mut Vec<u8>, v: f32) {
    b.extend_from_slice(&v.to_le_bytes());
}
fn mh_put_f64(b: &mut Vec<u8>, v: f64) {
    b.extend_from_slice(&v.to_le_bytes());
}
fn mh_put_i64(b: &mut Vec<u8>, v: i64) {
    b.extend_from_slice(&v.to_le_bytes());
}
fn mh_put_box(b: &mut Vec<u8>, bx: [i32; 6]) {
    for v in bx {
        mh_put_i32(b, v);
    }
}

struct MhReader<'a> {
    b: &'a [u8],
    at: usize,
}
impl<'a> MhReader<'a> {
    fn new(b: &'a [u8]) -> Self {
        Self { b, at: 0 }
    }
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let end = self.at.checked_add(n)?;
        if end > self.b.len() {
            return None;
        }
        let out = &self.b[self.at..end];
        self.at = end;
        Some(out)
    }
    fn u8(&mut self) -> Option<u8> {
        Some(self.take(1)?[0])
    }
    fn u16(&mut self) -> Option<u16> {
        Some(u16::from_le_bytes(self.take(2)?.try_into().ok()?))
    }
    fn i32(&mut self) -> Option<i32> {
        Some(i32::from_le_bytes(self.take(4)?.try_into().ok()?))
    }
    fn i64(&mut self) -> Option<i64> {
        Some(i64::from_le_bytes(self.take(8)?.try_into().ok()?))
    }
    fn f32(&mut self) -> Option<f32> {
        Some(f32::from_le_bytes(self.take(4)?.try_into().ok()?))
    }
    fn f64(&mut self) -> Option<f64> {
        Some(f64::from_le_bytes(self.take(8)?.try_into().ok()?))
    }
    fn bx(&mut self) -> Option<[i32; 6]> {
        Some([
            self.i32()?, self.i32()?, self.i32()?,
            self.i32()?, self.i32()?, self.i32()?,
        ])
    }
}

/// 服务端构建 MiniHUD 同步快照 v4：世界种子、TPS/MSPT、出生点区块范围、
/// 当前维度已加载结构的整体边界（最多 48 个，384 格内；不发送 piece 盒）。
fn build_mh_snapshot(host: &mut dyn ServerHost, p: PlayerRef) -> Vec<u8> {
    let mut b = Vec::with_capacity(256);
    b.push(4u8);
    let ow = host.level("minecraft:overworld");
    let seed = ow.and_then(|l| l.seed(host));
    match seed {
        Some(v) => {
            b.push(1);
            mh_put_i64(&mut b, v);
        }
        None => b.push(0),
    }
    let (tps, mspt) = host.tick_stats();
    mh_put_f32(&mut b, tps);
    mh_put_f64(&mut b, mspt);
    let direct_range = ow.and_then(|l| l.spawn_chunk_range(host));
    let (spawn, radius) = if let Some(r) = direct_range {
        (Some(r.spawn), r.radius.max(0))
    } else {
        let spawn = ow.and_then(|l| l.respawn_data(host).map(|r| r.pos));
        let mut radius = 2i32;
        if let Some(l) = ow {
            for name in ["spawn_chunk_radius", "minecraft:spawn_chunk_radius"] {
                if let Ok(Some(mod_api::GameRuleValue::Int(v))) = l.game_rule(host, name) {
                    radius = v;
                    break;
                }
            }
        }
        (spawn, radius)
    };
    match spawn {
        Some(v) => {
            b.push(1);
            mh_put_i32(&mut b, v[0]);
            mh_put_i32(&mut b, v[1]);
            mh_put_i32(&mut b, v[2]);
        }
        None => b.push(0),
    }
    mh_put_i32(&mut b, radius.max(0));
    let lv = p.level(host);
    let ppos = p.entity().position(host).unwrap_or([0.0, 0.0, 0.0]);
    let mut structs: Vec<MhStructInfo> = Vec::new();
    if let Some(lv) = lv {
        for (kind, ids) in MH_STRUCT_IDS.iter().enumerate() {
            let mut found: Vec<MhStructInfo> = Vec::new();
            for id in ids.iter() {
                if let Some(list) = lv.loaded_structure_bounds(host, id) {
                    for sb in list {
                        let at = [sb.chunk[0] * 16, 0, sb.chunk[1] * 16];
                        let dx = (at[0] as f64 + 8.0 - ppos[0]).abs();
                        let dz = (at[2] as f64 + 8.0 - ppos[2]).abs();
                        if dx <= 384.0
                            && dz <= 384.0
                            && !found.iter().any(|s| s.at == at)
                        {
                            found.push(MhStructInfo {
                                kind: kind as u8,
                                at,
                                bounds: Some(sb.bounds),
                            });
                        }
                    }
                } else if let Some(list) = lv.loaded_structure_starts(host, id) {
                    for at in list {
                        let dx = (at[0] as f64 - ppos[0]).abs();
                        let dz = (at[2] as f64 - ppos[2]).abs();
                        if dx <= 384.0
                            && dz <= 384.0
                            && !found.iter().any(|s| s.at == at)
                        {
                            found.push(MhStructInfo {
                                kind: kind as u8,
                                at,
                                bounds: None,
                            });
                        }
                    }
                }
            }
            found.truncate(12);
            for st in found {
                if structs.len() >= 48 {
                    break;
                }
                structs.push(st);
            }
        }
    }
    mh_put_u16(&mut b, structs.len() as u16);
    for st in &structs {
        b.push(st.kind);
        for v in st.at {
            mh_put_i32(&mut b, v);
        }
        match st.bounds {
            Some(bx) => {
                b.push(1);
                mh_put_box(&mut b, bx);
            }
            None => b.push(0),
        }
        // v4 保留 piece 计数字段（固定 0）：只绘制结构起点整体盒，避免 piece 盒把
        // 世界线批次推过 4096 上限导致整批被拒收。
        b.push(0u8);
    }
    b
}

fn parse_mh_snapshot(version: u8, b: &[u8]) -> Option<MhServerSync> {
    let mut r = MhReader::new(b);
    let seed = if r.u8()? != 0 { Some(r.i64()?) } else { None };
    let tps = r.f32()?;
    let mspt = r.f64()?;
    let spawn = if r.u8()? != 0 {
        Some([r.i32()?, r.i32()?, r.i32()?])
    } else {
        None
    };
    let spawn_radius = r.i32()?;
    let n = r.u16()? as usize;
    if n > 128 {
        return None;
    }
    let mut structs = Vec::with_capacity(n);
    for _ in 0..n {
        let kind = r.u8()?;
        let at = [r.i32()?, r.i32()?, r.i32()?];
        if version >= 4 {
            let bounds = if r.u8()? != 0 { Some(r.bx()?) } else { None };
            let pc = r.u8()? as usize;
            if pc > 64 {
                return None;
            }
            for _ in 0..pc {
                if r.bx().is_none() {
                    return None;
                }
            }
            structs.push(MhStructInfo { kind, at, bounds });
        } else {
            structs.push(MhStructInfo {
                kind,
                at,
                bounds: None,
            });
        }
    }
    Some(MhServerSync {
        recv_ms: 0,
        seed,
        tps,
        mspt,
        spawn,
        spawn_radius,
        structs,
        serial: 0,
    })
}

struct MhClientHandler;
impl IPayloadHandler for MhClientHandler {
    fn handle(
        &self,
        payload: PayloadBytes,
        context: &mut dyn IPayloadContext,
    ) -> Result<(), PayloadHandleError> {
        let b = payload.0;
        let version = match b.first().copied() {
            Some(v @ (3 | 4)) => v,
            _ => 0,
        };
        if version != 0
            && let Some(mut snap) = parse_mh_snapshot(version, &b[1..])
        {
            let now = context.client_host().map(|h| h.millis()).unwrap_or(0);
            snap.recv_ms = now;
            let mut sd = lock(&MH_SDATA);
            snap.serial = sd.serial.wrapping_add(1);
            *sd = snap;
        }
        Ok(())
    }
}

/// 客户端每 20 tick 请求一次 MiniHUD 服务端快照（仅当有 MiniHUD 功能开启时）。
fn sync_mh_request(host: &mut dyn ClientHost) {
    let mh_on = {
        let ui = lock(&UI);
        ui.mh[MH_ON]
            || ui.mh[MH_RENDER_SLIME]
            || ui.mh[MH_RENDER_SPAWN]
            || ui.mh[MH_STRUCT_MAIN]
    };
    if !mh_on {
        return;
    }
    let (now, due) = {
        let mut ui = lock(&UI);
        let now = host.millis();
        if now.saturating_sub(ui.mh_sync_ms) < 950 {
            (now, false)
        } else {
            ui.mh_sync_ms = now;
            (now, true)
        }
    };
    let _ = now;
    if due {
        let _ = host.send_payload_to_server(
            &PayloadId(PAYLOAD_CHANNEL.to_owned()),
            PayloadBytes(vec![2u8]),
        );
    }
}

/// Refresh MiniHUD's surface cache (light numbers + 3D biome borders) and
/// per-structure surface heights. Light updates at most every 200 ms and when
/// the player moved 4 blocks; biome borders rebuild when the player crosses a
/// chunk edge (原版 range=4 区块; moved > 16 格也重算), at most every 800 ms.
fn update_mh_cache(host: &dyn ClientHost) {
    let (light_on, biome_on, struct_on) = {
        let ui = lock(&UI);
        (
            ui.mh[MH_RENDER_LIGHT],
            ui.mh[MH_RENDER_BIOME],
            ui.mh[MH_STRUCT_MAIN],
        )
    };
    if !light_on && !biome_on && !struct_on {
        let mut c = lock(&MH_CACHE);
        if c.light_on || c.biome_on || !c.light.is_empty() || !c.biome.is_empty() {
            c.light_on = false;
            c.biome_on = false;
            c.center = [i32::MAX, i32::MAX];
            c.biome_center = [i32::MAX, i32::MAX];
            c.light.clear();
            c.biome.clear();
        }
        return;
    }
    let Some(p) = host.local_player() else {
        return;
    };
    let Some(pos) = p.entity().position(host) else {
        return;
    };
    let cx = pos[0].floor() as i32;
    let cz = pos[2].floor() as i32;
    let now = host.millis();

    // Light grid: 21x21 surface columns around the player, refreshed at 5 Hz.
    let need_light = {
        let c = lock(&MH_CACHE);
        let moved = c.center == [i32::MAX, i32::MAX]
            || (c.center[0] - cx).abs() > 4
            || (c.center[1] - cz).abs() > 4;
        light_on
            && (c.light_on != light_on
                || moved
                || now.saturating_sub(c.built_ms) >= 200
                || c.light.is_empty())
    };
    if need_light {
        let ox = cx - MH_LIGHT_SIDE / 2;
        let oz = cz - MH_LIGHT_SIDE / 2;
        let mut cols = Vec::with_capacity((MH_LIGHT_SIDE * MH_LIGHT_SIDE) as usize);
        for iz in 0..MH_LIGHT_SIDE {
            for ix in 0..MH_LIGHT_SIDE {
                cols.push((ox + ix, oz + iz));
            }
        }
        let mut light = Vec::new();
        if let Ok(vals) = host.client_surface_columns(&cols, Heightmap::MotionBlocking) {
            light.reserve(cols.len());
            for (at, v) in cols.iter().zip(vals.into_iter()) {
                light.push(v.map(|s| (at.0, at.1, s.height, s.block_light, s.sky_light)));
            }
        }
        let mut c = lock(&MH_CACHE);
        c.built_ms = now;
        c.center = [cx, cz];
        c.light_on = light_on;
        c.light = light;
    } else if !light_on {
        let mut c = lock(&MH_CACHE);
        c.light_on = false;
        c.light.clear();
    }

    // Biome voxel grid: 9x9 chunks (144x144 blocks) at full block resolution.
    let pcx = cx >> 4;
    let pcz = cz >> 4;
    let need_biome = {
        let c = lock(&MH_CACHE);
        let moved = c.biome_center == [i32::MAX, i32::MAX]
            || c.biome_center[0] != pcx
            || c.biome_center[1] != pcz;
        biome_on
            && (c.biome_on != biome_on
                || moved
                || c.biome.len() != (MH_BIOME_SIDE * MH_BIOME_SIDE) as usize)
    };
    if need_biome {
        let origin_x = (pcx - MH_BIOME_RANGE) * 16;
        let origin_z = (pcz - MH_BIOME_RANGE) * 16;
        let mut cols = Vec::with_capacity((MH_BIOME_SIDE * MH_BIOME_SIDE) as usize);
        for iz in 0..MH_BIOME_SIDE {
            for ix in 0..MH_BIOME_SIDE {
                cols.push((origin_x + ix, origin_z + iz));
            }
        }
        let mut biome: Vec<Option<String>> = vec![None; cols.len()];
        if let Ok(vals) = host.client_surface_columns(&cols, Heightmap::MotionBlocking) {
            for (i, v) in vals.into_iter().enumerate() {
                if let Some(s) = v {
                    biome[i] = Some(s.biome);
                }
            }
        }
        let mut c = lock(&MH_CACHE);
        c.biome_built_ms = now;
        c.biome_center = [pcx, pcz];
        c.biome_on = biome_on;
        c.biome_origin = [origin_x, origin_z];
        c.biome = biome;
    } else if !biome_on {
        let mut c = lock(&MH_CACHE);
        c.biome_on = false;
        c.biome.clear();
    }

    // Structure start surface heights: fetch once per new server snapshot.
    if struct_on {
        let snap = lock(&MH_SDATA).clone();
        let need = {
            let c = lock(&MH_CACHE);
            c.struct_gen != snap.serial || c.struct_h.len() != snap.structs.len()
        };
        if need {
            let mut heights = vec![pos[1].floor() as i32; snap.structs.len()];
            if !snap.structs.is_empty() {
                let cols: Vec<(i32, i32)> = snap
                    .structs
                    .iter()
                    .map(|st| (st.at[0] + 8, st.at[2] + 8))
                    .collect();
                if let Ok(vals) = host.client_surface_columns(&cols, Heightmap::MotionBlocking) {
                    for (i, v) in vals.into_iter().enumerate() {
                        if let Some(s) = v {
                            heights[i] = s.height;
                        }
                    }
                }
            }
            let mut c = lock(&MH_CACHE);
            c.struct_gen = snap.serial;
            c.struct_h = heights;
        }
    }
}

fn mh_short(s: &str) -> String {
    s.strip_prefix("minecraft:").unwrap_or(s).to_string()
}

fn mh_trunc(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        return s.to_string();
    }
    let mut t: String = s.chars().take(max_chars.saturating_sub(1)).collect();
    t.push('…');
    t
}

fn mh_cardinal(yaw: f32) -> &'static str {
    match horizontal_from_yaw(yaw) {
        "north" => "北",
        "east" => "东",
        "south" => "南",
        _ => "西",
    }
}

/// Collect MiniHUD's enabled info lines from client-only read APIs.
fn mh_info_lines(host: &dyn ClientHost) -> Vec<String> {
    let flags = {
        let ui = lock(&UI);
        if !ui.mh[MH_ON] {
            return Vec::new();
        }
        ui.mh
    };
    let mut lines = Vec::new();
    let dim = host.dimension();
    let level = host.level(dim);
    let player = host.local_player();
    let ppos = player.and_then(|p| p.entity().position(host));
    let block_pos = ppos.map(|p| [p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32]);

    if flags[MH_INFO_POS]
        && let Some(pos) = ppos
    {
        let (yaw, pitch) = host
            .camera()
            .map(|c| (c.yaw, c.pitch))
            .unwrap_or((0.0, 0.0));
        let face = if pitch <= -45.0 {
            "上"
        } else if pitch >= 45.0 {
            "下"
        } else {
            mh_cardinal(yaw)
        };
        lines.push(format!(
            "坐标: X {:.1}  Y {:.1}  Z {:.1}  朝向: {} ({:.0}° / {:.0}°)",
            pos[0], pos[1], pos[2], face, yaw, pitch
        ));
    }

    if flags[MH_INFO_BIOME]
        && let (Some(lv), Some(bp)) = (level, block_pos)
        && let Some(b) = lv.client_biome(host, bp)
    {
        lines.push(format!("生物群系: {}", mh_short(&b)));
    }

    if flags[MH_INFO_TIME]
        && let Some(lv) = level
    {
        let mut parts = Vec::new();
        if let Some(t) = lv.day_time(host) {
            let day = t.div_euclid(24000) + 1;
            let tod = t.rem_euclid(24000);
            let hour = (tod / 1000 + 6) % 24;
            let minute = (tod % 1000) * 60 / 1000;
            parts.push(format!("时间: 第{}天 {:02}:{:02}", day, hour, minute));
        }
        if let Some((rain, thunder)) = lv.weather(host) {
            let w = if thunder > 0.2 {
                "雷雨"
            } else if rain > 0.05 || thunder > 0.05 {
                "雨"
            } else {
                "晴"
            };
            parts.push(format!("天气: {}", w));
        }
        if !parts.is_empty() {
            lines.push(parts.join("  "));
        }
    }

    if flags[MH_INFO_PERF]
        && let Some(st) = host.client_session().client_frame_stats()
    {
        let ms = st
            .frame_time_ns
            .map(|n| n as f64 / 1_000_000.0)
            .unwrap_or(0.0);
        lines.push(format!("FPS: {:.0}  帧时间: {:.1} ms", st.fps, ms));
    }

    if flags[MH_INFO_PING]
        && let Some(ms) = host.client_session().client_latency()
    {
        lines.push(format!("延迟: {} ms", ms));
    }

    if flags[MH_INFO_ENTITIES]
        && let Some(lv) = level
        && let Some(es) = lv.all_entities(host)
    {
        let mut players = 0usize;
        let mut enemies = 0usize;
        let mut animals = 0usize;
        let total = es.len();
        for e in &es {
            let kid = e
                .kind(host)
                .map(|k| k.id(host))
                .unwrap_or_default();
            if kid == "minecraft:player" {
                players += 1;
            } else if host.entity_type_is_enemy(&kid) {
                enemies += 1;
            } else if host.entity_type_is_animal(&kid) {
                animals += 1;
            }
        }
        lines.push(format!(
            "实体: {}  敌对 {}  被动 {}  玩家 {}",
            total, enemies, animals, players
        ));
    }

    if flags[MH_INFO_BLOCK]
        && let Some(CrosshairTarget::Block { pos, state, .. }) = host.crosshair_target()
    {
        let desc = host
            .block_state_string(state)
            .unwrap_or_else(|| "未知".to_string());
        let mut line = format!(
            "目标方块: {} ({}, {}, {})",
            mh_trunc(&desc, 28),
            pos.x,
            pos.y,
            pos.z
        );
        if let Some(lv) = level {
            let held = host.local_held_stack(Hand::Main);
            if let Some(sp) = lv.block_break_speed(host, [pos.x, pos.y, pos.z], held.as_ref()) {
                line.push_str(&format!("  速度 {:.1}", sp));
            }
        }
        lines.push(line);
    }

    if flags[MH_INFO_ENTITY]
        && let Some(CrosshairTarget::Entity { entity, .. }) = host.crosshair_target()
    {
        let kid = entity
            .kind(host)
            .map(|k| k.id(host))
            .unwrap_or_default();
        let name = entity.name(host).unwrap_or_default();
        let hp = host
            .living(entity)
            .and_then(|l| l.health(host))
            .unwrap_or(0.0);
        let dist = entity
            .position(host)
            .zip(ppos)
            .map(|(a, b)| {
                ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2))
                    .sqrt()
            })
            .unwrap_or(0.0);
        lines.push(format!(
            "目标实体: {} [{}] 生命 {:.1} 距离 {:.1}m",
            mh_trunc(&name, 16),
            mh_short(&kid),
            hp,
            dist
        ));
    }

    if flags[MH_INFO_LIGHT]
        && let (Some(lv), Some(bp)) = (level, block_pos)
    {
        let bl = lv.brightness(host, LightLayer::Block, bp).unwrap_or(0);
        let sl = lv.brightness(host, LightLayer::Sky, bp).unwrap_or(0);
        lines.push(format!(
            "光照: 方块 {}  天空 {}  总 {}",
            bl,
            sl,
            bl.max(sl)
        ));
    }

    if flags[MH_INFO_PLAYER]
        && let Some(p) = player
    {
        let living = host.living(p.entity());
        let hp = living.as_ref().and_then(|l| l.health(host)).unwrap_or(0.0);
        let max_hp = living
            .as_ref()
            .and_then(|l| l.max_health(host))
            .unwrap_or(20.0);
        let food = p.food(host);
        let vel = p.entity().velocity(host).unwrap_or([0.0; 3]);
        let speed = (vel[0] * vel[0] + vel[2] * vel[2]).sqrt() * 20.0;
        let mut parts = vec![format!("生命 {:.0}/{:.0}", hp, max_hp)];
        if let Some(f) = food {
            parts.push(format!("饥饿 {}", f.level));
            parts.push(format!("饱和 {:.1}", f.saturation));
        }
        if let Some(off) = host.local_offhand() {
            let off_id = off.item().id(host).to_string();
            parts.push(format!("副手 {}×{}", mh_short(&off_id), off.count()));
        }
        parts.push(format!("速度 {:.1} m/s", speed));
        lines.push(format!("玩家: {}", parts.join("  ")));
    }

    if flags[MH_INFO_SERVER] {
        let live_seed = host
            .level(host.dimension())
            .and_then(|l| l.seed(host));
        let sd = lock(&MH_SDATA);
        if sd.recv_ms > 0 || live_seed.is_some() {
            let mut parts = Vec::new();
            if let Some(seed) = live_seed.or(sd.seed) {
                parts.push(format!("种子: {}", seed));
            }
            if sd.recv_ms > 0 && sd.tps > 0.0 {
                parts.push(format!("TPS: {:.1}  MSPT: {:.1} ms", sd.tps, sd.mspt));
            }
            if !parts.is_empty() {
                lines.push(parts.join("  "));
            }
        }
    }

    lines
}

/// Draw MiniHUD's info-line HUD at the configured corner.
fn draw_minihud(host: &dyn ClientHost, event: &mut GuiRenderPostEvent<'_>) {
    let (on, bg, shadow, scale_i, place, colors) = {
        let ui = lock(&UI);
        (
            ui.mh[MH_ON],
            ui.mh[MH_BG],
            ui.mh[MH_SHADOW],
            ui.mh_scale,
            ui.mh_place,
            ui.mh_colors,
        )
    };
    if !on {
        return;
    }
    let lines = mh_info_lines(host);
    if lines.is_empty() {
        return;
    }
    let size = event.batch.size();
    let scale = MH_SCALES[scale_i % MH_SCALES.len()];
    let text_c = mh_color_value(0, colors[0]);
    let bg_c = mh_color_value(1, colors[1]);
    let lh = 9.0 * scale + 2.5;
    let maxw = lines
        .iter()
        .map(|l| event.batch.text_width(l) * scale)
        .fold(0.0f32, f32::max);
    let w = maxw + 8.0;
    let h = lines.len() as f32 * lh + 5.0;
    let x = if place % MH_PLACES.len() == 1 {
        (size[0] - w - 6.0).max(4.0)
    } else {
        6.0
    };
    let y = 6.0;
    if bg {
        event.batch.fill([x, y, w, h], bg_c);
    }
    for (i, line) in lines.iter().enumerate() {
        event.batch.text_scaled(
            line,
            [x + 4.0, y + 3.0 + i as f32 * lh],
            text_c,
            shadow,
            scale,
        );
    }
}

fn mh_push_circle(
    lines: &mut Vec<WorldLine>,
    cx: f64,
    cy: f64,
    cz: f64,
    r: f64,
    segs: usize,
    color: u32,
    width: f32,
    xy_plane: u8,
) {
    let segs = segs.max(8);
    for i in 0..segs {
        let a0 = i as f64 / segs as f64 * std::f64::consts::TAU;
        let a1 = (i + 1) as f64 / segs as f64 * std::f64::consts::TAU;
        let p0 = match xy_plane {
            0 => [cx + r * a0.cos(), cy, cz + r * a0.sin()],
            1 => [cx + r * a0.cos(), cy + r * a0.sin(), cz],
            _ => [cx, cy + r * a0.sin(), cz + r * a0.cos()],
        };
        let p1 = match xy_plane {
            0 => [cx + r * a1.cos(), cy, cz + r * a1.sin()],
            1 => [cx + r * a1.cos(), cy + r * a1.sin(), cz],
            _ => [cx, cy + r * a1.sin(), cz + r * a1.cos()],
        };
        lines.push(WorldLine::new(p0, p1, color, width, WorldDepth::ThroughWalls));
    }
}

fn mh_push_sphere(
    lines: &mut Vec<WorldLine>,
    c: [f64; 3],
    r: f64,
    segs: usize,
    color: u32,
    width: f32,
) {
    mh_push_circle(lines, c[0], c[1], c[2], r, segs, color, width, 0);
    mh_push_circle(lines, c[0], c[1], c[2], r, segs, color, width, 1);
    mh_push_circle(lines, c[0], c[1], c[2], r, segs, color, width, 2);
}

fn mh_push_box(
    lines: &mut Vec<WorldLine>,
    min: [f64; 3],
    max: [f64; 3],
    color: u32,
    width: f32,
) {
    let c = |i: usize| {
        [
            if i & 1 == 0 { min[0] } else { max[0] },
            if i & 2 == 0 { min[1] } else { max[1] },
            if i & 4 == 0 { min[2] } else { max[2] },
        ]
    };
    for i in 0..8usize {
        for bit in [1usize, 2, 4] {
            if i & bit == 0 {
                lines.push(WorldLine::new(
                    c(i),
                    c(i | bit),
                    color,
                    width,
                    WorldDepth::ThroughWalls,
                ));
            }
        }
    }
}

fn mh_light_color(base: u32, light: i32) -> u32 {
    let t = (light.clamp(0, 15) as f32) / 15.0;
    let a = (0x40 as f32 + 0x80 as f32 * t) as u32;
    let f = 0.35 + 0.65 * t;
    let r = (((base >> 16) & 0xFF) as f32 * f) as u32;
    let g = (((base >> 8) & 0xFF) as f32 * f) as u32;
    let b = ((base & 0xFF) as f32 * f) as u32;
    (a.min(0xFF) << 24) | (r.min(0xFF) << 16) | (g.min(0xFF) << 8) | b.min(0xFF)
}

/// 原版 F3+G 区块边界（与 horizon-client `Gizmos::chunk_borders` 一致）：
/// 3x3 区块外圈粗柱 + 2 格网格 + 每 2 格高度环 + 每 16 格粗环 + 相机所在 section 置顶框。
fn mh_push_chunk_border(lines: &mut Vec<WorldLine>, cam: [i32; 3], min_y: i32, max_y: i32) {
    const OUTER: u32 = 0x7FFF_0000;
    const CELL: u32 = 0xFF00_9B9B;
    const YELLOW: u32 = 0xFFFF_FF00;
    const MAJOR: u32 = 0xFF3F_3FFF;
    let x0 = (cam[0] & !15) as f64;
    let z0 = (cam[2] & !15) as f64;
    let section_y = (cam[1] & !15) as f64;
    let ymin = min_y as f64;
    let ymax = (max_y + 1) as f64;
    let mut col = |lines: &mut Vec<WorldLine>, x: f64, z: f64, c: u32, w: f32| {
        lines.push(WorldLine::new([x, ymin, z], [x, ymax, z], c, w, WorldDepth::ThroughWalls));
    };
    for x in (-16..=32).step_by(16) {
        for z in (-16..=32).step_by(16) {
            col(lines, x0 + x as f64, z0 + z as f64, OUTER, 4.0);
        }
    }
    for x in (2..16).step_by(2) {
        let c = if x % 4 == 0 { CELL } else { YELLOW };
        col(lines, x0 + x as f64, z0, c, 1.0);
        col(lines, x0 + x as f64, z0 + 16.0, c, 1.0);
    }
    for z in (2..16).step_by(2) {
        let c = if z % 4 == 0 { CELL } else { YELLOW };
        col(lines, x0, z0 + z as f64, c, 1.0);
        col(lines, x0 + 16.0, z0 + z as f64, c, 1.0);
    }
    let mut push_ring = |lines: &mut Vec<WorldLine>, y: f64, c: u32, w: f32| {
        lines.push(WorldLine::new([x0, y, z0], [x0, y, z0 + 16.0], c, w, WorldDepth::ThroughWalls));
        lines.push(WorldLine::new([x0, y, z0 + 16.0], [x0 + 16.0, y, z0 + 16.0], c, w, WorldDepth::ThroughWalls));
        lines.push(WorldLine::new([x0 + 16.0, y, z0 + 16.0], [x0 + 16.0, y, z0], c, w, WorldDepth::ThroughWalls));
        lines.push(WorldLine::new([x0 + 16.0, y, z0], [x0, y, z0], c, w, WorldDepth::ThroughWalls));
    };
    let mut y = min_y;
    while y <= max_y + 1 {
        let c = if y % 8 == 0 { CELL } else { YELLOW };
        push_ring(lines, y as f64, c, 1.0);
        y += 2;
    }
    for x in [0.0, 16.0] {
        for z in [0.0, 16.0] {
            col(lines, x0 + x, z0 + z, MAJOR, 4.0);
        }
    }
    // 相机所在 section 的 16 高框（置顶 1px）。
    let (sx0, sy0, sz0) = (x0, section_y, z0);
    let (sx1, sy1, sz1) = (x0 + 16.0, section_y + 16.0, z0 + 16.0);
    let pts = [
        [sx0, sy0, sz0], [sx1, sy0, sz0], [sx1, sy0, sz1], [sx0, sy0, sz1],
        [sx0, sy1, sz0], [sx1, sy1, sz0], [sx1, sy1, sz1], [sx0, sy1, sz1],
    ];
    for (a, b) in [
        (0, 1), (1, 2), (2, 3), (3, 0),
        (4, 5), (5, 6), (6, 7), (7, 4),
        (0, 4), (1, 5), (2, 6), (3, 7),
    ] {
        lines.push(WorldLine::new(pts[a], pts[b], MAJOR, 1.0, WorldDepth::ThroughWalls));
    }
    let mut y = min_y;
    while y <= max_y + 1 {
        push_ring(lines, y as f64, MAJOR, 4.0);
        y += 16;
    }
}

/// 竖直墙盒：4 面半透明 quad + 边框线 + 每 `interval` 格一条网格线（原版 renderWallsWithLines）。
fn mh_push_wall_box(
    quads: &mut Vec<WorldQuad>,
    lines: &mut Vec<WorldLine>,
    min: [f64; 3],
    max: [f64; 3],
    fill: u32,
    line: u32,
    interval: f64,
) {
    let (x0, y0, z0) = (min[0], min[1], min[2]);
    let (x1, y1, z1) = (max[0], max[1], max[2]);
    quads.push(WorldQuad::new([[x0, y0, z0], [x0, y1, z0], [x1, y1, z0], [x1, y0, z0]], fill, WorldDepth::Tested));
    quads.push(WorldQuad::new([[x0, y0, z1], [x0, y1, z1], [x1, y1, z1], [x1, y0, z1]], fill, WorldDepth::Tested));
    quads.push(WorldQuad::new([[x0, y0, z0], [x0, y1, z0], [x0, y1, z1], [x0, y0, z1]], fill, WorldDepth::Tested));
    quads.push(WorldQuad::new([[x1, y0, z0], [x1, y1, z0], [x1, y1, z1], [x1, y0, z1]], fill, WorldDepth::Tested));
    let mut seg = |a: [f64; 3], b: [f64; 3]| {
        lines.push(WorldLine::new(a, b, line, 1.5, WorldDepth::Tested));
    };
    // 四角竖线 + 顶底水平边。
    for (x, z) in [(x0, z0), (x1, z0), (x0, z1), (x1, z1)] {
        seg([x, y0, z], [x, y1, z]);
    }
    for y in [y0, y1] {
        seg([x0, y, z0], [x1, y, z0]);
        seg([x1, y, z0], [x1, y, z1]);
        seg([x1, y, z1], [x0, y, z1]);
        seg([x0, y, z1], [x0, y, z0]);
    }
    if interval > 0.0 {
        let mut x = x0 + interval;
        while x < x1 - 0.01 {
            seg([x, y0, z0], [x, y1, z0]);
            seg([x, y0, z1], [x, y1, z1]);
            x += interval;
        }
        let mut z = z0 + interval;
        while z < z1 - 0.01 {
            seg([x0, y0, z], [x0, y1, z]);
            seg([x1, y0, z], [x1, y1, z]);
            z += interval;
        }
        let mut y = y0 + interval;
        while y < y1 - 0.01 {
            seg([x0, y, z0], [x1, y, z0]);
            seg([x1, y, z0], [x1, y, z1]);
            seg([x1, y, z1], [x0, y, z1]);
            seg([x0, y, z1], [x0, y, z0]);
            y += interval;
        }
    }
}

/// 一整面竖直边界墙（群系边界用）：横向沿 x 或 z 延伸，画半透明 quad + 每格水平线 + 两端竖线。
fn mh_push_biome_wall(
    quads: &mut Vec<WorldQuad>,
    lines: &mut Vec<WorldLine>,
    along_x: bool,
    fixed: f64,
    a0: f64,
    a1: f64,
    y0: f64,
    y1: f64,
    fill: u32,
    line: u32,
) {
    let q = if along_x {
        [[fixed, y0, a0], [fixed, y1, a0], [fixed, y1, a1], [fixed, y0, a1]]
    } else {
        [[a0, y0, fixed], [a0, y1, fixed], [a1, y1, fixed], [a1, y0, fixed]]
    };
    quads.push(WorldQuad::new(q, fill, WorldDepth::Tested));
    let mut seg = |a: [f64; 3], b: [f64; 3]| {
        lines.push(WorldLine::new(a, b, line, 1.2, WorldDepth::Tested));
    };
    if along_x {
        seg([fixed, y0, a0], [fixed, y1, a0]);
        seg([fixed, y0, a1], [fixed, y1, a1]);
        let mut y = y0;
        while y <= y1 + 0.01 {
            seg([fixed, y, a0], [fixed, y, a1]);
            y += 1.0;
        }
    } else {
        seg([a0, y0, fixed], [a0, y1, fixed]);
        seg([a1, y0, fixed], [a1, y1, fixed]);
        let mut y = y0;
        while y <= y1 + 0.01 {
            seg([a0, y, fixed], [a1, y, fixed]);
            y += 1.0;
        }
    }
}

/// 原版 Java Random：种子还原与 nextInt(10)==0 判定（史莱姆区块）。
fn mh_java_next_int(seed: &mut i64, bound: i32) -> i32 {
    let mut s = (*seed ^ 0x5DEECE66D) & ((1i64 << 48) - 1);
    let mut bits = 0i32;
    loop {
        s = s.wrapping_mul(0x5DEECE66D).wrapping_add(0xB) & ((1i64 << 48) - 1);
        bits = (s >> 17) as i32;
        let val = bits % bound;
        if bits.wrapping_sub(val).wrapping_add(bound - 1) >= 0 {
            *seed = s;
            return val;
        }
    }
}

fn mh_is_slime_chunk(world_seed: i64, cx: i32, cz: i32) -> bool {
    let x = cx as i64;
    let z = cz as i64;
    let mut s = world_seed
        .wrapping_add(x.wrapping_mul(x).wrapping_mul(4987142))
        .wrapping_add(x.wrapping_mul(5947611))
        .wrapping_add(z.wrapping_mul(z).wrapping_mul(4392871))
        .wrapping_add(z.wrapping_mul(389711))
        ^ 987234911i64;
    mh_java_next_int(&mut s, 10) == 0
}

/// 七段数字：在地面画 block light 数字（0 暗红、1..15 亮绿，原版数字标记样式）。
fn mh_push_digit(
    lines: &mut Vec<WorldLine>,
    digit: u8,
    cx: f64,
    y: f64,
    cz: f64,
    w: f64,
    h: f64,
    color: u32,
) {
    const SEG: [u8; 10] = [0x3F, 0x06, 0x5B, 0x4F, 0x66, 0x6D, 0x7D, 0x07, 0x7F, 0x6F];
    let mask = SEG[(digit as usize).min(9)];
    let x0 = cx - w * 0.5;
    let x1 = cx + w * 0.5;
    let z0 = cz - h * 0.5;
    let z1 = cz + h * 0.5;
    let zm = cz;
    let mut seg = |a: [f64; 3], b: [f64; 3]| {
        lines.push(WorldLine::new(a, b, color, 1.8, WorldDepth::Tested));
    };
    if mask & 0x01 != 0 {
        seg([x0, y, z0], [x1, y, z0]);
    }
    if mask & 0x02 != 0 {
        seg([x1, y, z0], [x1, y, zm]);
    }
    if mask & 0x04 != 0 {
        seg([x1, y, zm], [x1, y, z1]);
    }
    if mask & 0x08 != 0 {
        seg([x0, y, z1], [x1, y, z1]);
    }
    if mask & 0x10 != 0 {
        seg([x0, y, zm], [x0, y, z1]);
    }
    if mask & 0x20 != 0 {
        seg([x0, y, z0], [x0, y, zm]);
    }
    if mask & 0x40 != 0 {
        seg([x0, y, zm], [x1, y, zm]);
    }
}

/// 沿 x 或 z 延伸的单面竖墙：1 quad + 两端竖线 + 每 interval 格水平线。
fn mh_push_wall_quad(
    quads: &mut Vec<WorldQuad>,
    lines: &mut Vec<WorldLine>,
    along_x: bool,
    fixed: f64,
    a0: f64,
    a1: f64,
    y0: f64,
    y1: f64,
    fill: u32,
    line: u32,
    interval: f64,
) {
    let q = if along_x {
        [[fixed, y0, a0], [fixed, y1, a0], [fixed, y1, a1], [fixed, y0, a1]]
    } else {
        [[a0, y0, fixed], [a0, y1, fixed], [a1, y1, fixed], [a1, y0, fixed]]
    };
    quads.push(WorldQuad::new(q, fill, WorldDepth::Tested));
    let mut seg = |a: [f64; 3], b: [f64; 3]| {
        lines.push(WorldLine::new(a, b, line, 1.5, WorldDepth::Tested));
    };
    if along_x {
        seg([fixed, y0, a0], [fixed, y1, a0]);
        seg([fixed, y0, a1], [fixed, y1, a1]);
        let mut y = y0 + interval;
        while y < y1 - 0.01 {
            seg([fixed, y, a0], [fixed, y, a1]);
            y += interval;
        }
    } else {
        seg([a0, y0, fixed], [a0, y1, fixed]);
        seg([a1, y0, fixed], [a1, y1, fixed]);
        let mut y = y0 + interval;
        while y < y1 - 0.01 {
            seg([a0, y, fixed], [a1, y, fixed]);
            y += interval;
        }
    }
}

const MH_STRUCT_COLORS: [u32; 9] = [
    0xFFD0_7CFF,
    0xFF4F_C3F7,
    0xFFFF_B74D,
    0xFFB0_BEC5,
    0xFF81_C784,
    0xFFFF_5252,
    0xFFFF_80AB,
    0xFF4D_B6AC,
    0xFFBA_68C8,
];

/// MiniHUD world-space renderers and shapes, called once per world stage.
fn draw_minihud_world(host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
    if !matches!(event.stage, RenderLevelStage::AfterLevel) {
        return;
    }
    let (light_on, biome_on, chunk_on, slime_on, spawn_on, random_on, region_on, struct_on, shapes, colors) = {
        let ui = lock(&UI);
        (
            ui.mh[MH_RENDER_LIGHT],
            ui.mh[MH_RENDER_BIOME],
            ui.mh[MH_RENDER_CHUNK],
            ui.mh[MH_RENDER_SLIME],
            ui.mh[MH_RENDER_SPAWN],
            ui.mh[MH_RENDER_RANDOM],
            ui.mh[MH_RENDER_REGION],
            ui.mh[MH_STRUCT_MAIN],
            [
                ui.mh[MH_SHAPE_SPAWN],
                ui.mh[MH_SHAPE_DESPAWN],
                ui.mh[MH_SHAPE_CYLINDER],
                ui.mh[MH_SHAPE_BOX],
                ui.mh[MH_SHAPE_CIRCLE],
                ui.mh[MH_SHAPE_TARGET],
            ],
            ui.mh_colors,
        )
    };
    if !(light_on || biome_on || chunk_on || slime_on || spawn_on || random_on || region_on || struct_on || shapes.iter().any(|x| *x)) {
        return;
    }
    let Some(pos) = host
        .local_player()
        .and_then(|p| p.entity().position(host))
        .or_else(|| host.camera().map(|c| c.position))
    else {
        return;
    };
    let cam_block = [pos[0].floor() as i32, pos[1].floor() as i32, pos[2].floor() as i32];
    let dim = host.dimension();
    let overworld = dim.to_string() == "minecraft:overworld";
    let world_h = host
        .level(host.dimension())
        .and_then(|l| l.height(host))
        .map(|(lo, h)| (lo, lo + h - 1))
        .unwrap_or((-64, 319));
    let (min_y, max_y) = world_h;

    let mut lines: Vec<WorldLine> = Vec::with_capacity(1024);
    let mut quads: Vec<WorldQuad> = Vec::with_capacity(256);

    if light_on || biome_on {
        let c = lock(&MH_CACHE);
        if light_on && c.light_on {
            let _base = mh_color_value(2, colors[2]);
            for item in &c.light {
                if let Some((x, z, h, bl, sl)) = *item {
                    let y = h as f64 + 0.03;
                    let xf = x as f64 + 0.5;
                    let zf = z as f64 + 0.5;
                    // 标记方块：block light 0 红，否则绿；保留天空光提示。
                    // 原版方块光 0 + 天空光足够为黄色 #FFFF33，全黑为 #FF4848，块光足够为绿色 #209040。
                    let marker = if bl == 0 {
                        if sl == 0 { 0xFFFF_4848 } else { 0xFFFF_FF33 }
                    } else {
                        0xFF20_9040
                    };
                    let half = 0.42;
                    for (a, b) in [
                        ([xf - half, y, zf - half], [xf + half, y, zf - half]),
                        ([xf + half, y, zf - half], [xf + half, y, zf + half]),
                        ([xf + half, y, zf + half], [xf - half, y, zf + half]),
                        ([xf - half, y, zf + half], [xf - half, y, zf - half]),
                    ] {
                        lines.push(WorldLine::new(a, b, marker, 1.2, WorldDepth::Tested));
                    }
                    let num_c = if bl == 0 { 0xFFC0_3030 } else { 0xFF20_FF40 };
                    let n = (bl.min(15)) as u8;
                    let ny = y + 0.015;
                    if n < 10 {
                        mh_push_digit(&mut lines, n, xf, ny, zf, 0.26, 0.56, num_c);
                    } else {
                        mh_push_digit(&mut lines, n / 10, xf - 0.13, ny, zf, 0.20, 0.56, num_c);
                        mh_push_digit(&mut lines, n % 10, xf + 0.13, ny, zf, 0.20, 0.56, num_c);
                    }
                }
            }
        }
        if biome_on
            && c.biome_on
            && c.biome.len() == (MH_BIOME_SIDE * MH_BIOME_SIDE) as usize
        {
            // 原版默认单色 #30F030 0.25 alpha；边框 RGB 0x30F030。
            let fill = 0x40_30_F0_30u32;
            let line = 0xFF_30_F0_30u32;
            let side = MH_BIOME_SIDE as usize;
            let ox = c.biome_origin[0];
            let oz = c.biome_origin[1];
            let y0 = (cam_block[1] & !15) as f64;
            let y1 = y0 + 16.0;
            // X 方向边界（相邻两列沿 x 不同 -> 墙在 x 方向固定、沿 z 延伸）。
            for ix in 0..side.saturating_sub(1) {
                let mut iz = 0usize;
                while iz < side {
                    let a = c.biome[iz * side + ix].as_deref();
                    let b = c.biome[iz * side + ix + 1].as_deref();
                    let diff = matches!((a, b), (Some(x), Some(y)) if x != y);
                    if !diff {
                        iz += 1;
                        continue;
                    }
                    let start = iz;
                    while iz < side {
                        let a2 = c.biome[iz * side + ix].as_deref();
                        let b2 = c.biome[iz * side + ix + 1].as_deref();
                        if !matches!((a2, b2), (Some(x), Some(y)) if x != y) {
                            break;
                        }
                        iz += 1;
                    }
                    mh_push_biome_wall(
                        &mut quads,
                        &mut lines,
                        true,
                        (ox + ix as i32 + 1) as f64,
                        (oz + start as i32) as f64,
                        (oz + iz as i32) as f64,
                        y0,
                        y1,
                        fill,
                        line,
                    );
                }
            }
            // Z 方向边界（沿 z 相邻不同 -> 墙在 z 方向固定、沿 x 延伸）。
            for iz in 0..side.saturating_sub(1) {
                let mut ix = 0usize;
                while ix < side {
                    let a = c.biome[iz * side + ix].as_deref();
                    let b = c.biome[(iz + 1) * side + ix].as_deref();
                    let diff = matches!((a, b), (Some(x), Some(y)) if x != y);
                    if !diff {
                        ix += 1;
                        continue;
                    }
                    let start = ix;
                    while ix < side {
                        let a2 = c.biome[iz * side + ix].as_deref();
                        let b2 = c.biome[(iz + 1) * side + ix].as_deref();
                        if !matches!((a2, b2), (Some(x), Some(y)) if x != y) {
                            break;
                        }
                        ix += 1;
                    }
                    mh_push_biome_wall(
                        &mut quads,
                        &mut lines,
                        false,
                        (oz + iz as i32 + 1) as f64,
                        (ox + start as i32) as f64,
                        (ox + ix as i32) as f64,
                        y0,
                        y1,
                        fill,
                        line,
                    );
                }
            }
        }
    }

    // 原版 F3+G 区块边界（MiniHUD 区块边界与 Tweakeroo 区块显示共用一套实现）。
    if chunk_on {
        mh_push_chunk_border(&mut lines, cam_block, min_y, max_y);
    }

    let snap = lock(&MH_SDATA).clone();
    let live_seed = host
        .level(host.dimension())
        .and_then(|l| l.seed(host));
    let live_spawn = if overworld {
        host.level(host.dimension())
            .and_then(|l| l.spawn_chunk_range(host))
    } else {
        None
    };

    if slime_on && overworld {
        if let Some(seed) = live_seed.or(snap.seed) {
            let pcx = cam_block[0] >> 4;
            let pcz = cam_block[2] >> 4;
            let top = (cam_block[1] as f64).max(min_y as f64);
            let fill = 0x30_20_F0_20u32;
            let line = 0xFF_20_F0_20u32;
            for cx in (pcx - 7)..=(pcx + 7) {
                for cz in (pcz - 7)..=(pcz + 7) {
                    if !mh_is_slime_chunk(seed, cx, cz) {
                        continue;
                    }
                    mh_push_wall_box(
                        &mut quads,
                        &mut lines,
                        [(cx * 16) as f64, min_y as f64, (cz * 16) as f64],
                        [((cx + 1) * 16) as f64, top + 0.01, ((cz + 1) * 16) as f64],
                        fill,
                        line,
                        16.0,
                    );
                }
            }
        }
    }

    let spawn_info = live_spawn
        .map(|rg| (rg.spawn, rg.radius.max(0)))
        .or_else(|| snap.spawn.map(|sp| (sp, snap.spawn_radius.max(0))));
    if spawn_on && overworld && let Some((sp, r)) = spawn_info {
        let ccx = sp[0].div_euclid(16);
        let ccz = sp[2].div_euclid(16);
        // 原版默认启动：green = radius-1, red(lazy) = radius+1。
        if r >= 1 {
            let rr = r - 1;
            let min = [((ccx - rr) * 16) as f64, min_y as f64, ((ccz - rr) * 16) as f64];
            let max = [((ccx + rr + 1) * 16) as f64, (max_y + 1) as f64, ((ccz + rr + 1) * 16) as f64];
            mh_push_wall_box(&mut quads, &mut lines, min, max, 0x30_30_FF_20, 0xFF_30_FF_20, 16.0);
        }
        let rr = r + 1;
        let min = [((ccx - rr) * 16) as f64, min_y as f64, ((ccz - rr) * 16) as f64];
        let max = [((ccx + rr + 1) * 16) as f64, (max_y + 1) as f64, ((ccz + rr + 1) * 16) as f64];
        mh_push_wall_box(&mut quads, &mut lines, min, max, 0x30_FF_30_20, 0xFF_FF_30_20, 16.0);
        // 出生点 1x1 方块框。
        let (sx, sy, sz) = (sp[0] as f64, sp[1] as f64, sp[2] as f64);
        mh_push_box(
            &mut lines,
            [sx - 0.002, sy - 0.002, sz - 0.002],
            [sx + 1.002, sy + 1.002, sz + 1.002],
            0xFF_30_FF_20,
            2.0,
        );
    }

    if random_on {
        // 原版随机刻范围：玩家周围 128 格内区块中心的并集外边界墙。
        let pcx = cam_block[0] >> 4;
        let pcz = cam_block[2] >> 4;
        let rad = 9i32;
        let in_range = |cx: i32, cz: i32| {
            let dx = (cx * 16 + 8) as f64 - pos[0];
            let dz = (cz * 16 + 8) as f64 - pos[2];
            dx * dx + dz * dz < 128.0 * 128.0
        };
        let fill = 0x30_30_FE_73u32;
        let line = 0xFF_30_FE_73u32;
        let (yb, yt) = (min_y as f64, (max_y + 1) as f64);
        for cx in (pcx - rad)..=(pcx + rad) {
            for cz in (pcz - rad)..=(pcz + rad) {
                if !in_range(cx, cz) {
                    continue;
                }
                let bx = (cx * 16) as f64;
                let bz = (cz * 16) as f64;
                if !in_range(cx - 1, cz) {
                    mh_push_wall_quad(&mut quads, &mut lines, true, bx, bz, bz + 16.0, yb, yt, fill, line, 16.0);
                }
                if !in_range(cx + 1, cz) {
                    mh_push_wall_quad(&mut quads, &mut lines, true, bx + 16.0, bz, bz + 16.0, yb, yt, fill, line, 16.0);
                }
                if !in_range(cx, cz - 1) {
                    mh_push_wall_quad(&mut quads, &mut lines, false, bz, bx, bx + 16.0, yb, yt, fill, line, 16.0);
                }
                if !in_range(cx, cz + 1) {
                    mh_push_wall_quad(&mut quads, &mut lines, false, bz + 16.0, bx, bx + 16.0, yb, yt, fill, line, 16.0);
                }
            }
        }
    }

    if region_on {
        // 原版区域文件边界：512x512 方块区域。
        let rx = cam_block[0] & !511;
        let rz = cam_block[2] & !511;
        mh_push_wall_box(
            &mut quads,
            &mut lines,
            [rx as f64, min_y as f64, rz as f64],
            [(rx + 512) as f64, (max_y + 1) as f64, (rz + 512) as f64],
            0x30_FF_80_19,
            0xFF_FF_80_19,
            16.0,
        );
    }

    if struct_on && !snap.structs.is_empty() {
        let c = lock(&MH_CACHE);
        if c.struct_h.len() == snap.structs.len() {
            let ui = lock(&UI);
            // 只开「结构边界总开关」时默认显示全部 9 类；选中任意子类后按子类筛选。
            let any_kind = (0..9).any(|k| ui.mh[MH_STRUCT_FIRST + k]);
            for (i, st) in snap.structs.iter().enumerate() {
                let k = st.kind as usize;
                if k >= 9
                    || MH_STRUCT_FIRST + k >= N_MH
                    || (any_kind && !ui.mh[MH_STRUCT_FIRST + k])
                {
                    continue;
                }
                let lc = MH_STRUCT_COLORS[k];
                if let Some(bx) = st.bounds {
                    // 原版 MiniHUD 结构边界只画结构起点的整体包容盒（12 条线/结构），
                    // 48 个结构最多 576 条线，远低于引擎 4096 条线/视图的固定容量。
                    mh_push_box(
                        &mut lines,
                        [bx[0] as f64 - 0.02, bx[1] as f64 - 0.02, bx[2] as f64 - 0.02],
                        [bx[3] as f64 + 1.02, bx[4] as f64 + 1.02, bx[5] as f64 + 1.02],
                        lc,
                        2.0,
                    );
                } else {
                    let at = st.at;
                    let h = c.struct_h[i] as f64;
                    let fill = (lc & 0x00FF_FFFF) | 0x30_00_00_00;
                    mh_push_wall_box(
                        &mut quads,
                        &mut lines,
                        [(at[0]) as f64, h - 8.0, (at[2]) as f64],
                        [(at[0] + 16) as f64, h + 24.0, (at[2] + 16) as f64],
                        fill,
                        lc,
                        8.0,
                    );
                }
            }
        }
    }

    if shapes.iter().any(|x| *x) {
        let color = mh_color_value(5, colors[5]);
        let center = [pos[0], pos[1] + 1.0, pos[2]];
        if shapes[0] {
            mh_push_sphere(&mut lines, center, 24.0, 32, color, 2.0);
        }
        if shapes[1] {
            mh_push_sphere(&mut lines, center, 128.0, 64, color, 1.5);
        }
        if shapes[2] {
            let y = pos[1];
            mh_push_circle(&mut lines, pos[0], y + 0.1, pos[2], 6.0, 32, color, 2.0, 0);
            mh_push_circle(&mut lines, pos[0], y + 12.0, pos[2], 6.0, 32, color, 2.0, 0);
            for i in 0..12 {
                let a = i as f64 / 12.0 * std::f64::consts::TAU;
                let x = pos[0] + 6.0 * a.cos();
                let z = pos[2] + 6.0 * a.sin();
                lines.push(WorldLine::new(
                    [x, y + 0.1, z],
                    [x, y + 12.0, z],
                    color,
                    2.0,
                    WorldDepth::ThroughWalls,
                ));
            }
        }
        if shapes[3] {
            let bx = pos[0].floor();
            let by = pos[1].floor();
            let bz = pos[2].floor();
            mh_push_box(
                &mut lines,
                [bx - 8.0, by, bz - 8.0],
                [bx + 8.0, by + 16.0, bz + 8.0],
                color,
                2.0,
            );
        }
        if shapes[4] {
            mh_push_circle(
                &mut lines,
                pos[0],
                pos[1] + 0.1,
                pos[2],
                16.0,
                64,
                color,
                2.0,
                0,
            );
        }
        if shapes[5]
            && let Some(CrosshairTarget::Block { pos: tp, .. }) = host.crosshair_target()
        {
            mh_push_box(
                &mut lines,
                [tp.x as f64 - 0.002, tp.y as f64 - 0.002, tp.z as f64 - 0.002],
                [tp.x as f64 + 1.002, tp.y as f64 + 1.002, tp.z as f64 + 1.002],
                color,
                2.5,
            );
        }
    }

    // 引擎 lines()/quads() 是整批原子提交：超过本视图固定容量的批次会被整批拒收。
    // 提交前按固定顺序裁剪到剩余容量，保证已成形的其它 MiniHUD 线条/面不被全部吞掉。
    let usage = event.draw.usage();
    let quad_room = usage.quad_capacity.saturating_sub(usage.quads) as usize;
    let line_room = usage.line_capacity.saturating_sub(usage.lines) as usize;
    if quads.len() > quad_room {
        quads.truncate(quad_room);
    }
    if lines.len() > line_room {
        lines.truncate(line_room);
    }
    if !quads.is_empty() && event.draw.quads(&quads).is_err() {
        // 已按固定容量裁剪；若仍被引擎拒绝则保持其它绘制不变。
    }
    if !lines.is_empty() && event.draw.lines(&lines).is_err() {
        // 已按固定容量裁剪；若仍被引擎拒绝则保持其它绘制不变。
    }
}

fn draw(host: &dyn ClientHost, event: &mut GuiRenderPostEvent<'_>) {
    let size = event.batch.size();
    *lock(&HUD_SIZE) = size;
    let now = host.millis();
    let dead = event.gui_hidden || !host.playing() || screen_up(host);
    if dead || !(size[0] > 0.0 && size[1] > 0.0) {
        let mut ui = lock(&UI);
        ui.btn = [0.0; 4];
        ui.hs_btn = [0.0; 4];
        ui.panel = [0.0; 4];
        ui.close = [0.0; 4];
        ui.back = [0.0; 4];
        ui.rows = [[0.0; 4]; MAX_ROWS];
        ui.row_count = 0;
        ui.held = false;
        ui.drag = false;
        ui.drag_moved = false;
        ui.scroll_active = false;
        ui.scroll_moved = false;
        ui.pending_tap = None;
        ui.vis = 0.0;
        ui.page_cur = ui.page;
        ui.page_prev = None;
        ui.page_t = 1.0;
        ui.last_ms = now;
        if !host.playing() {
            ui.hide_at = None;
            ui.hidden = false;
            ui.was_open = false;
            ui.tap_ms = 0;
        }
        DRAWN.store(0, Ordering::Relaxed);
        return;
    }
    // Advance the open / category transitions by the frame's wall time.
    let (open, anim_vis, page_t, page_prev, page_cur) = {
        let mut ui = lock(&UI);
        let dt = if ui.last_ms == 0 {
            0.0
        } else {
            now.saturating_sub(ui.last_ms).min(100) as f32 / 1000.0
        };
        ui.last_ms = now;
        let want_open = ui.open;
        if want_open {
            ui.vis = (ui.vis + dt / ANIM_OPEN_S).min(1.0);
            ui.hidden = false;
            ui.hide_at = None;
            ui.was_open = true;
        } else {
            if ui.was_open {
                ui.was_open = false;
                ui.hide_at = Some(now.saturating_add(AUTO_HIDE_MS));
            }
            // Dragging or touching the button postpones its auto-hide.
            if (ui.drag || ui.held) && ui.hide_at.is_some() {
                ui.hide_at = Some(now.saturating_add(AUTO_HIDE_MS));
            }
            ui.vis = (ui.vis - dt / (ANIM_OPEN_S * 0.75)).max(0.0);
            if ui.vis <= 0.0 {
                if let Some(t) = ui.hide_at {
                    if now >= t {
                        ui.hidden = true;
                        ui.hide_at = None;
                        ui.tap_ms = 0;
                    }
                }
            }
        }
        if ui.open {
            if ui.page != ui.page_cur {
                ui.page_prev = Some(ui.page_cur);
                ui.page_cur = ui.page;
                ui.page_t = 0.0;
            }
            ui.page_t = (ui.page_t + dt / ANIM_CAT_S).min(1.0);
        } else {
            // Closing: no page slide, fade the page that was on screen.
            ui.page_prev = None;
            ui.page_t = 1.0;
            if ui.vis <= 0.0 {
                ui.page_cur = ui.page;
            }
        }
        (ui.open, ui.vis, ui.page_t, ui.page_prev, ui.page_cur)
    };
    // Auto Tool Switch failure toast, centered for 1.5 seconds.
    if now < lock(&UI).toast_until {
        let msg = "替换失败";
        let tw = event.batch.text_width(msg);
        let bw = tw + 20.0;
        let bh = 24.0;
        let bx = ((size[0] - bw) * 0.5).round();
        let by = ((size[1] - bh) * 0.5).round();
        event.batch.fill([bx, by, bw, bh], 0xE0_20_20_20);
        event.batch.text(msg, [bx + 10.0, by + 8.0], 0xFFFF5555, false);
    }

    let cursor = host.cursor();

    // The floating button shows while the panel is closed; the open menu has
    // its own 关闭 button, so the two never overlap.
    let mut btn = [0.0; 4];
    let mut hs_btn = [0.0; 4];
    if anim_vis <= 0.0 && !open {
        let (hidden, btn_alpha) = {
            let ui = lock(&UI);
            let alpha = match ui.hide_at {
                Some(t) if t > now => {
                    let left = t - now;
                    if left < AUTO_FADE_MS {
                        left as f32 / AUTO_FADE_MS as f32
                    } else {
                        1.0
                    }
                }
                _ => 1.0,
            };
            (ui.hidden, alpha.clamp(0.0, 1.0))
        };
        if hidden {
            // Keep the old button spot tappable to reveal it again.
            let prev = lock(&UI).btn;
            btn = if prev[2] > 0.0 && prev[3] > 0.0 {
                prev
            } else {
                float_btn_rect(size, lock(&UI).btn_pos)
            };
        } else {
            let mouse_drag = {
                let ui = lock(&UI);
                (ui.drag && !ui.drag_touch).then(|| cursor)
            };
            if let Some(p) = mouse_drag {
                drag_to(p, size);
            }
            // Small round button: a "T" inside a circle (draggable, tap to open).
            let r = FLOAT_R;
            let pos = lock(&UI).btn_pos;
            btn = float_btn_rect(size, pos);
            let (bx, by) = (btn[0], btn[1]);
            let a = btn_alpha;
            let hov = (cursor[0] - (bx + r)).powi(2) + (cursor[1] - (by + r)).powi(2) <= r * r;
            // Circle rasterised in 1px strips: border ring, then the inner disc.
            for (rr, color) in [
                (r, fade(C_BORDER, a)),
                (r - 1.5, fade(if hov { 0xFF_23_2A_38 } else { 0xF2_19_1E_29 }, a)),
            ] {
                let rows = (rr * 2.0).ceil() as i32;
                for yy in 0..rows {
                    let dy = yy as f32 + 0.5 - rr;
                    let hw = (rr * rr - dy * dy).max(0.0).sqrt();
                    if hw > 0.0 {
                        event.batch.fill(
                            [bx + r - hw, by + r - rr + yy as f32, hw * 2.0, 1.0],
                            color,
                        );
                    }
                }
            }
            // The "T": a top bar and a centered stem.
            let cx = bx + r;
            let cy = by + r;
            let bar_w = 12.0;
            let bar_h = 3.0;
            event
                .batch
                .fill([cx - bar_w * 0.5, cy - 7.5, bar_w, bar_h], fade(C_TEXT, a));
            event
                .batch
                .fill([cx - 1.5, cy - 7.5 + bar_h, 3.0, 11.0], fade(C_TEXT, a));
            if lock(&UI).feat[HOTBAR_SWITCH] {
                let label = "切栏 ›";
                let w = (event.batch.text_width(label) + BTN_PAD_X).max(56.0);
                let hx = (btn[0] + btn[2] - w)
                    .clamp(BTN_MARGIN, (size[0] - w - BTN_MARGIN).max(BTN_MARGIN));
                let above = btn[1] - BTN_H - 4.0;
                let hy = if above >= BTN_MARGIN {
                    above
                } else {
                    (btn[1] + BTN_H + 4.0).min((size[1] - BTN_H - BTN_MARGIN).max(BTN_MARGIN))
                };
                hs_btn = [hx, hy, w, BTN_H];
                event.batch.fill(hs_btn, fade(C_BORDER, a));
                event.batch.fill(
                    [hx + 1.0, hy + 1.0, w - 2.0, BTN_H - 2.0],
                    fade(0xE6_19_1E_29, a),
                );
                let lw = event.batch.text_width(label);
                event.batch.text(label, [hx + (w - lw) * 0.5, hy + 7.0], fade(C_TEXT, a), false);
            }
        }
    }
    // Inventory Preview HUD (物品栏预览): left-side grid of the carried items.
    if lock(&UI).feat[INV_PREVIEW] {
        draw_inventory_preview(host, event);
    }
    // MiniHUD info lines, drawn under the Tweakeroo menu panel.
    draw_minihud(host, event);

    let mut panel = [0.0; 4];
    let mut close = [0.0; 4];
    let mut back = [0.0; 4];
    let mut rows = [[0.0; 4]; MAX_ROWS];
    let mut row_count = 0usize;
    let mut row_base = 0usize;
    let mut scroll_max = 0usize;
    if anim_vis > 0.0 {
        let snap = {
            let ui = lock(&UI);
            MenuSnap {
                feat: ui.feat,
                speed: ui.speed,
                atk_speed: ui.atk_speed,
                zoom: ui.zoom,
                sens: ui.sens,
                range_idx: ui.range_idx,
                grid_idx: ui.grid_idx,
                fly_idx: ui.fly_idx,
                pdir: ui.pdir,
                saved_until: ui.saved_until,
                mh: ui.mh,
                mh_scale: ui.mh_scale,
                mh_place: ui.mh_place,
                mh_colors: ui.mh_colors,
                reach_idx: ui.reach_idx,
                chat_bg: ui.chat_bg,
                scroll: ui.scroll,
            }
        };
        // Panel entrance: slide in from the right while fading in; closing
        // mirrors it. The category switch cross-slides old and new pages.
        let e_open = ease_out(anim_vis);
        let base_off = (1.0 - e_open) * OPEN_SLIDE;
        let base_alpha = anim_vis;
        if open && page_t < 1.0 {
            let e = ease_out(page_t);
            let forward = match (page_prev, page_cur) {
                (None, _) => true,
                (Some(prev), cur) => page_depth(cur) >= page_depth(prev),
            };
            let dir = if forward { 1.0 } else { -1.0 };
            if let Some(p) = page_prev {
                let _ = draw_layer(
                    host,
                    event,
                    size,
                    &snap,
                    p,
                    base_off - dir * e * CAT_SLIDE,
                    base_alpha * (1.0 - e),
                    now,
                );
            }
            let layer = draw_layer(
                host,
                event,
                size,
                &snap,
                page_cur,
                base_off + dir * (1.0 - e) * CAT_SLIDE,
                base_alpha * e,
                now,
            );
            panel = layer.panel;
            close = layer.close;
            back = layer.back;
            rows = layer.rows;
            row_count = layer.count;
            row_base = layer.base;
            scroll_max = layer.max_scroll;
        } else {
            let layer = draw_layer(
                host,
                event,
                size,
                &snap,
                page_cur,
                base_off,
                base_alpha,
                now,
            );
            panel = layer.panel;
            close = layer.close;
            back = layer.back;
            rows = layer.rows;
            row_count = layer.count;
            row_base = layer.base;
            scroll_max = layer.max_scroll;
        }
    }

    let mut ui = lock(&UI);
    ui.btn = btn;
    ui.hs_btn = hs_btn;
    ui.panel = panel;
    ui.close = close;
    ui.back = back;
    ui.rows = rows;
    ui.row_count = row_count;
    ui.row_base = row_base;
    ui.scroll_max = scroll_max;
    if ui.scroll > scroll_max {
        ui.scroll = scroll_max;
    }
    drop(ui);
    DRAWN.store(now, Ordering::Relaxed);
}

/// Free Camera state, refreshed before the client tick: when the toggle is on the
/// detached camera starts at the player's eye with the player's look; when off
/// the detached state is dropped so the camera returns to the player untouched.
fn view_tick_pre(host: &mut dyn ClientHost) {
    let (free, active) = {
        let ui = lock(&UI);
        (ui.feat[FREE_CAM], ui.fc_active)
    };
    if free && !active {
        let rot = host.local_rotation();
        let eye = host
            .local_player()
            .and_then(|p| p.entity().eye_position(host));
        if let (Some(rot), Some(eye)) = (rot, eye) {
            let mut ui = lock(&UI);
            if ui.feat[FREE_CAM] && !ui.fc_active {
                ui.fc_pos = eye;
                ui.fc_yaw = rot[0];
                ui.fc_pitch = rot[1];
                ui.fc_active = true;
                ui.smooth_yaw = 0.0;
                ui.smooth_pitch = 0.0;
            }
        }
    } else if !free && active {
        lock(&UI).fc_active = false;
    }
    let active_now = {
        let ui = lock(&UI);
        ui.feat[FREE_CAM] && ui.fc_active
    };
    if active_now {
        // The body stays where it was, even if it was moving or gliding when
        // the free camera was turned on.
        host.set_local_player_velocity([0.0, 0.0, 0.0]);
    }
}

/// View-category rotation features, run once per client tick AFTER the tick so
/// the result is not overwritten by the tick's own turn handling:
///   * Aim Lock / Snap Aim Lock: hold the locked yaw and pitch.
///   * Snap Aim: one-shot round to 45° yaw / 15° pitch grid.
///   * Smooth View: flush the residual turn accumulated by `player_turn`.
///   * Angle Snap: round the final yaw and pitch to the nearest 15 degrees.
fn view_adjust(host: &mut dyn ClientHost) {
    let (snap, smooth, lock_on, snap_lock, snap_aim) = {
        let ui = lock(&UI);
        (
            ui.feat[ANGLE_SNAP],
            ui.feat[SMOOTH_VIEW],
            ui.feat[AIM_LOCK],
            ui.feat[SNAP_AIM_LOCK],
            ui.feat[SNAP_AIM],
        )
    };
    if lock_on || snap_lock {
        let (y, p) = {
            let mut ui = lock(&UI);
            if !ui.aim_locked {
                if let Some(r) = host.local_rotation() {
                    if snap_lock {
                        ui.aim_yaw = (r[0] / 45.0).round() * 45.0;
                        ui.aim_pitch = ((r[1] / 15.0).round() * 15.0).clamp(-90.0, 90.0);
                    } else {
                        ui.aim_yaw = r[0];
                        ui.aim_pitch = r[1];
                    }
                    ui.aim_locked = true;
                }
            }
            (ui.aim_yaw, ui.aim_pitch)
        };
        if lock(&UI).aim_locked {
            let _ = host.set_local_rotation(y, p);
        }
        // A locked view owns the rotation; leave no smooth residual behind.
        let mut ui = lock(&UI);
        ui.smooth_yaw = 0.0;
        ui.smooth_pitch = 0.0;
        return;
    }
    lock(&UI).aim_locked = false;

    if snap_aim {
        let fire = !lock(&UI).snap_done;
        if fire {
            if let Some(r) = host.local_rotation() {
                let y = (r[0] / 45.0).round() * 45.0;
                let p = ((r[1] / 15.0).round() * 15.0).clamp(-90.0, 90.0);
                let _ = host.set_local_rotation(y, p);
            }
            lock(&UI).snap_done = true;
        }
    } else {
        lock(&UI).snap_done = false;
    }

    if smooth && !snap {
        let (dy, dp) = {
            let ui = lock(&UI);
            (ui.smooth_yaw, ui.smooth_pitch)
        };
        if dy.abs() > 0.002 || dp.abs() > 0.002 {
            if let Some(r) = host.local_rotation() {
                let ay = dy * 0.35;
                let ap = dp * 0.35;
                let _ = host.set_local_rotation(r[0] + ay, (r[1] + ap).clamp(-90.0, 90.0));
                let mut ui = lock(&UI);
                ui.smooth_yaw = dy - ay;
                ui.smooth_pitch = dp - ap;
            }
        } else if dy != 0.0 || dp != 0.0 {
            let mut ui = lock(&UI);
            ui.smooth_yaw = 0.0;
            ui.smooth_pitch = 0.0;
        }
    } else {
        let mut ui = lock(&UI);
        ui.smooth_yaw = 0.0;
        ui.smooth_pitch = 0.0;
    }

    if snap {
        if let Some(r) = host.local_rotation() {
            let y = (r[0] / SNAP_STEP).round() * SNAP_STEP;
            let p = ((r[1] / SNAP_STEP).round() * SNAP_STEP).clamp(-90.0, 90.0);
            if (y - r[0]).abs() > 0.01 || (p - r[1]).abs() > 0.01 {
                let _ = host.set_local_rotation(y, p);
            }
        }
    }
}

/// Reverse of a facing direction name.
fn dir_opposite(d: &str) -> &'static str {
    match d {
        "north" => "south",
        "south" => "north",
        "east" => "west",
        "west" => "east",
        "up" => "down",
        _ => "up",
    }
}

fn dir_is_known(d: &str) -> bool {
    matches!(d, "north" | "east" | "south" | "west" | "up" | "down")
}

fn dir_is_horizontal(d: &str) -> bool {
    matches!(d, "north" | "east" | "south" | "west")
}

/// `BlockPlaceContext.getHorizontalDirection` (yaw 0 south, 90 west, 180 north, -90 east).
fn horizontal_from_yaw(yaw: f32) -> &'static str {
    let v = ((f64::from(yaw) / 90.0 + 0.5).floor() as i64).rem_euclid(4) as usize;
    ["south", "west", "north", "east"][v]
}

fn yaw_for_horizontal(d: &str) -> f32 {
    match d {
        "south" => 0.0,
        "west" => 90.0,
        "north" => 180.0,
        "east" => -90.0,
        _ => 0.0,
    }
}

fn look_dir_from_rotation(yaw: f32, pitch: f32) -> &'static str {
    if pitch <= -45.0 {
        "up"
    } else if pitch >= 45.0 {
        "down"
    } else {
        horizontal_from_yaw(yaw)
    }
}

/// Read one serialized property from `block_state_string` output.
fn state_prop<'a>(state: &'a str, key: &str) -> Option<&'a str> {
    let inner = &state[state.find('[')? + 1..];
    let inner = inner.strip_suffix(']').unwrap_or(inner);
    for part in inner.split(',') {
        if let Some((k, v)) = part.split_once('=')
            && k.trim() == key
        {
            return Some(v.trim());
        }
    }
    None
}

fn state_block_id(state: &str) -> &str {
    state.split('[').next().unwrap_or(state)
}

/// Look-direction relation for blocks whose facing was hidden by the clicked face;
/// true = same as nearest look direction, false = opposite.
fn block_facing_relation(block: &str) -> Option<bool> {
    let name = block.strip_prefix("minecraft:").unwrap_or(block);
    match name {
        "observer" => Some(true),
        "piston" | "sticky_piston" | "dispenser" | "dropper" | "barrel"
        | "command_block" | "chain_command_block" | "repeating_command_block"
        | "jigsaw" | "crafter" => Some(false),
        _ => None,
    }
}

/// Whether a block's `facing` accepts up / down when placed via look rotation.
fn supports_vertical_facing(block: &str) -> bool {
    let name = block.strip_prefix("minecraft:").unwrap_or(block);
    matches!(
        name,
        "observer"
            | "piston"
            | "sticky_piston"
            | "dispenser"
            | "dropper"
            | "barrel"
            | "command_block"
            | "chain_command_block"
            | "repeating_command_block"
            | "jigsaw"
            | "crafter"
    )
}

/// Nearest horizontal face direction for a horizontal vector (x, z).
fn horizontal_face(v: [f64; 2]) -> [i32; 3] {
    if v[0].abs() >= v[1].abs() {
        if v[0] >= 0.0 { [1, 0, 0] } else { [-1, 0, 0] }
    } else if v[1] >= 0.0 {
        [0, 0, 1]
    } else {
        [0, 0, -1]
    }
}

/// Flex Place (灵活放置) 的 5 路选区：屏幕中心 / 左 / 右 / 上 / 下。
#[derive(Clone, Copy, PartialEq, Eq)]
enum FlexCell {
    Center,
    Left,
    Right,
    Up,
    Down,
}

/// 边缘触发带：离开面中心超过该距离就进入对应方向的选区。
/// 原版 Tweakeroo 的箭头区域覆盖了面的大半；0.16 让点箭头附近就能触发。
const FLEX_EDGE: f64 = 0.16;

/// 按摄像机朝向把点击点映射成 5 路选区和目标方块位移。
/// 顶/底面按屏幕右/上方向映射到水平相邻方块；侧面屏幕左右映射到面内水平轴，上下映射到世界 Y。
/// 底面朝上时屏幕“上”与水平前向相反，需要翻转。
fn flex_pick(
    cam_yaw: f32,
    pos: [i32; 3],
    hit: &mod_api::BlockHit,
) -> Option<(FlexCell, [i32; 3])> {
    let face = hit.face;
    if !matches!(face, [1 | -1, 0, 0] | [0, 1 | -1, 0] | [0, 0, 1 | -1]) {
        return None;
    }
    let local = [
        (hit.point[0] - f64::from(pos[0])).clamp(0.0, 1.0),
        (hit.point[1] - f64::from(pos[1])).clamp(0.0, 1.0),
        (hit.point[2] - f64::from(pos[2])).clamp(0.0, 1.0),
    ];
    // Offset from the face center in the face plane (-0.5 .. 0.5).
    let q = [
        local[0] - 0.5 - 0.5 * f64::from(face[0]),
        local[1] - 0.5 - 0.5 * f64::from(face[1]),
        local[2] - 0.5 - 0.5 * f64::from(face[2]),
    ];
    let yaw = f64::from(cam_yaw).to_radians();
    let (sy, cy) = yaw.sin_cos();
    let fwd = [-sy, cy];
    let right = [-cy, -sy];
    if face[1] != 0 {
        // Top face: screen up is forward; bottom face (looking up): screen up is backward.
        let vf = if face[1] > 0 { fwd } else { [-fwd[0], -fwd[1]] };
        let sr = q[0] * right[0] + q[2] * right[1];
        let sf = q[0] * vf[0] + q[2] * vf[1];
        if sr.abs() <= FLEX_EDGE && sf.abs() <= FLEX_EDGE {
            return Some((FlexCell::Center, [0, 0, 0]));
        }
        if sf.abs() >= sr.abs() {
            let (cell, dir) = if sf > 0.0 {
                (FlexCell::Up, vf)
            } else {
                (FlexCell::Down, [-vf[0], -vf[1]])
            };
            let d = horizontal_face(dir);
            Some((cell, [d[0], 0, d[2]]))
        } else {
            let (cell, dir) = if sr > 0.0 {
                (FlexCell::Right, right)
            } else {
                (FlexCell::Left, [-right[0], -right[1]])
            };
            let d = horizontal_face(dir);
            Some((cell, [d[0], 0, d[2]]))
        }
    } else {
        // Side face: the in-plane horizontal axis is the one perpendicular to
        // the face normal. Screen right maps onto that axis by the camera's
        // right vector; screen up / down stay world vertical.
        let horizontal = if face[0] != 0 { [0.0, 0.0, 1.0] } else { [1.0, 0.0, 0.0] };
        let rsign = if horizontal[0] * right[0] + horizontal[2] * right[1] >= 0.0 {
            1.0
        } else {
            -1.0
        };
        let sr = (q[0] * horizontal[0] + q[2] * horizontal[2]) * rsign;
        let vy = q[1];
        if sr.abs() <= FLEX_EDGE && vy.abs() <= FLEX_EDGE {
            return Some((FlexCell::Center, [0, 0, 0]));
        }
        if vy.abs() >= sr.abs() {
            let (cell, dy) = if vy > 0.0 {
                (FlexCell::Up, 1)
            } else {
                (FlexCell::Down, -1)
            };
            Some((cell, [0, dy, 0]))
        } else {
            let (cell, s) = if sr > 0.0 {
                (FlexCell::Right, 1.0)
            } else {
                (FlexCell::Left, -1.0)
            };
            let dx = horizontal[0] * rsign * s;
            let dz = horizontal[2] * rsign * s;
            Some((cell, [dx.round() as i32, 0, dz.round() as i32]))
        }
    }
}

/// 灵活放置提示覆盖层：在准星所指方块的面上画出与原版 Tweakeroo 风格一致的
/// 5 路箭头（中/左/右/上/下），当前准星所在的一格高亮。
fn draw_flex_overlay(host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
    if !matches!(event.stage, RenderLevelStage::AfterLevel) || !lock(&UI).feat[FLEX_PLACE] {
        return;
    }
    let holding = host
        .local_player()
        .and_then(|p| host.living(p.entity()))
        .is_some_and(|l| {
            Hand::BOTH.iter().any(|hand| {
                l.hand_item(host, *hand)
                    .is_some_and(|stack| host.item_block(stack.item()).is_some())
            })
        });
    if !holding {
        return;
    }
    let Some(cam) = host.camera() else {
        return;
    };
    let Some(CrosshairTarget::Block { pos, hit, .. }) = host.crosshair_target() else {
        return;
    };
    let p = [pos.x, pos.y, pos.z];
    let Some((selected, _)) = flex_pick(cam.yaw, p, &hit) else {
        return;
    };
    let face = hit.face;
    let yaw = f64::from(cam.yaw).to_radians();
    let (sy, cy) = yaw.sin_cos();
    let right = [-cy, 0.0, -sy];
    let fwd = [-sy, 0.0, cy];
    let (u, v) = if face[1] != 0 {
        let vf = if face[1] > 0 {
            fwd
        } else {
            [-fwd[0], 0.0, -fwd[2]]
        };
        (right, vf)
    } else {
        let horizontal = if face[0] != 0 {
            [0.0, 0.0, 1.0]
        } else {
            [1.0, 0.0, 0.0]
        };
        let s = if horizontal[0] * right[0] + horizontal[2] * right[2] >= 0.0 {
            1.0
        } else {
            -1.0
        };
        ([horizontal[0] * s, 0.0, horizontal[2] * s], [0.0, 1.0, 0.0])
    };
    let n = [f64::from(face[0]), f64::from(face[1]), f64::from(face[2])];
    let c = [
        f64::from(p[0]) + 0.5 + n[0] * 0.504,
        f64::from(p[1]) + 0.5 + n[1] * 0.504,
        f64::from(p[2]) + 0.5 + n[2] * 0.504,
    ];
    let pt = |du: f64, dv: f64| {
        [
            c[0] + u[0] * du + v[0] * dv,
            c[1] + u[1] * du + v[1] * dv,
            c[2] + u[2] * du + v[2] * dv,
        ]
    };
    let mut quads: Vec<WorldQuad> = Vec::with_capacity(6);
    let mut lines: Vec<WorldLine> = Vec::with_capacity(16);
    let badge = |du: f64, dv: f64, half: f64, color: u32, quads: &mut Vec<WorldQuad>| {
        quads.push(WorldQuad::new(
            [
                pt(du - half, dv + half),
                pt(du - half, dv - half),
                pt(du + half, dv - half),
                pt(du + half, dv + half),
            ],
            color,
            WorldDepth::ThroughWalls,
        ));
    };
    // 中心格
    let c_selected = selected == FlexCell::Center;
    badge(
        0.0,
        0.0,
        0.085,
        if c_selected { 0x70FFD24A } else { 0x55101010 },
        &mut quads,
    );
    let c_line = if c_selected { 0xFFFFFFE0 } else { 0xF0FF4A4A };
    for (a, b) in [
        ((-0.05, 0.05), (0.05, 0.05)),
        ((0.05, 0.05), (0.05, -0.05)),
        ((0.05, -0.05), (-0.05, -0.05)),
        ((-0.05, -0.05), (-0.05, 0.05)),
    ] {
        lines.push(WorldLine::new(
            pt(a.0, a.1),
            pt(b.0, b.1),
            c_line,
            3.0,
            WorldDepth::ThroughWalls,
        ));
    }
    // 四向箭头：位置、选中与否、箭头两笔端点（以格中心为原点）
    let arms: [(FlexCell, f64, f64, (f64, f64), [(f64, f64); 2]); 4] = [
        (
            FlexCell::Left,
            -0.31,
            0.0,
            (-0.07, 0.0),
            [(-0.03, 0.07), (-0.03, -0.07)],
        ),
        (
            FlexCell::Right,
            0.31,
            0.0,
            (0.07, 0.0),
            [(0.03, 0.07), (0.03, -0.07)],
        ),
        (
            FlexCell::Up,
            0.0,
            0.31,
            (0.0, 0.07),
            [(0.07, -0.03), (-0.07, -0.03)],
        ),
        (
            FlexCell::Down,
            0.0,
            -0.31,
            (0.0, -0.07),
            [(0.07, 0.03), (-0.07, 0.03)],
        ),
    ];
    for (cell, du, dv, tip, ends) in arms {
        let on = selected == cell;
        badge(
            du,
            dv,
            0.09,
            if on { 0x70FFD24A } else { 0x55101010 },
            &mut quads,
        );
        let color = if on { 0xFFFFFFE0 } else { 0xF0FF4A4A };
        lines.push(WorldLine::new(
            pt(du + tip.0, dv + tip.1),
            pt(du + ends[0].0, dv + ends[0].1),
            color,
            4.0,
            WorldDepth::ThroughWalls,
        ));
        lines.push(WorldLine::new(
            pt(du + tip.0, dv + tip.1),
            pt(du + ends[1].0, dv + ends[1].1),
            color,
            4.0,
            WorldDepth::ThroughWalls,
        ));
    }
    let _ = event.draw.quads(&quads);
    let _ = event.draw.lines(&lines);
}

/// Flex Place (灵活放置): a Tweakeroo-style 5-way selector on the pointed face.
/// Tapping an outer zone picks the adjacent block behind that zone as the
/// clicked target, moving the hit point with it, so the block lands adjacent /
/// diagonally off the original face; tapping the middle keeps vanilla placement.
/// The candidate is checked with preview_placement_at before it is applied.
fn flexible_placement(
    host: &mut dyn ClientHost,
    event: &mut mod_api::PlacementTargetInputEvent<'_>,
) {
    if !lock(&UI).feat[FLEX_PLACE] || event.click.stack.is_none() {
        return;
    }
    let Some(cam) = host.camera() else {
        return;
    };
    let pos = [event.target.x, event.target.y, event.target.z];
    let hit = *event.hit;
    let Some((cell, shift)) = flex_pick(cam.yaw, pos, &hit) else {
        return;
    };
    if cell == FlexCell::Center {
        return;
    }
    let target_pos = [pos[0] + shift[0], pos[1] + shift[1], pos[2] + shift[2]];
    let candidate_hit = mod_api::BlockHit::new(
        [
            hit.point[0] + f64::from(shift[0]),
            hit.point[1] + f64::from(shift[1]),
            hit.point[2] + f64::from(shift[2]),
        ],
        hit.face,
        hit.inside,
    );
    let target = mod_api::BlockPos::new(target_pos[0], target_pos[1], target_pos[2]);
    if host
        .preview_placement_at(event.click.hand, target, candidate_hit)
        .is_some()
    {
        *event.target = target;
        *event.hit = candidate_hit;
    }
}

/// Precise Placement (精准方块放置): override only this placement's context
/// rotation so a directional block gets the 精准朝向 selected in the menu.
/// Preview tells us the block state/property and how its facing follows the
/// real rotation; the camera itself is never moved.
fn precise_placement(
    host: &mut dyn ClientHost,
    event: &mut mod_api::PlacementInputEvent<'_>,
) -> Flow {
    let (on, pdir) = {
        let ui = lock(&UI);
        (ui.feat[PRECISE], ui.pdir)
    };
    if !on {
        return Flow::Continue;
    }
    let Some(state) = host.preview_placement(event.click.hand, *event.hit) else {
        return Flow::Continue;
    };
    let Some(desc) = host.block_state_string(state) else {
        return Flow::Continue;
    };
    let target = PRECISE_DIRS[pdir % PRECISE_DIRS.len()];
    let facing = state_prop(&desc, "facing").or_else(|| {
        state_prop(&desc, "orientation").and_then(|o| o.split('_').next())
    });
    let Some(facing) = facing else {
        return Flow::Continue;
    };
    if !dir_is_known(facing) || facing == target {
        return Flow::Continue;
    }
    let Some(cam) = host.camera() else {
        return Flow::Continue;
    };
    let (yaw, pitch) = (cam.yaw, cam.pitch);
    let look_full = look_dir_from_rotation(yaw, pitch);
    let look_for_facing = if dir_is_horizontal(facing) {
        horizontal_from_yaw(yaw)
    } else {
        look_full
    };
    let same = if facing == look_for_facing {
        true
    } else if facing == dir_opposite(look_for_facing) {
        false
    } else if let Some(rule) = block_facing_relation(state_block_id(&desc)) {
        rule
    } else {
        return Flow::Continue;
    };
    if !dir_is_horizontal(target) && !supports_vertical_facing(state_block_id(&desc)) {
        return Flow::Continue;
    }
    let look_target = if same {
        target
    } else {
        dir_opposite(target)
    };
    let (ny, np) = if dir_is_horizontal(look_target) {
        (yaw_for_horizontal(look_target), 0.0)
    } else {
        (
            yaw,
            if look_target == "up" { -90.0 } else { 90.0 },
        )
    };
    if (ny - yaw).abs() > 1.0e-3 || (np - pitch).abs() > 1.0e-3 {
        *event.rotation = Some([ny, np]);
    }
    Flow::Continue
}

fn is_tool_item(host: &dyn ClientHost, key: mod_api::ItemKey) -> bool {
    const MATS: [&str; 6] = ["wooden", "stone", "iron", "golden", "diamond", "netherite"];
    const SUF: [&str; 5] = ["_pickaxe", "_axe", "_shovel", "_hoe", "_sword"];
    for m in MATS {
        for suf in SUF {
            if let Ok(id) = Identifier::parse(&format!("minecraft:{m}{suf}")) {
                if host.item_key(&id) == Some(key) {
                    return true;
                }
            }
        }
    }
    if let Ok(id) = Identifier::parse("minecraft:shears") {
        if host.item_key(&id) == Some(key) {
            return true;
        }
    }
    false
}

fn held_is_stackable_block(host: &dyn ClientHost) -> bool {
    let Some(p) = host.local_player() else {
        return false;
    };
    let Some(l) = host.living(p.entity()) else {
        return false;
    };
    match l.hand_item(host, Hand::Main) {
        Some(stack) => host.max_stack_size(stack.item()).unwrap_or(0) >= 16,
        None => false,
    }
}


/// Tool kind (1 pickaxe, 2 axe, 3 shovel, 4 hoe, 5 sword, 6 shears) and
/// material tier (1 wooden .. 6 netherite) of `key`, if it is a tool.
fn tool_of(host: &dyn ClientHost, key: mod_api::ItemKey) -> Option<(u8, u8)> {
    const MATS: [(&str, u8); 6] = [
        ("wooden", 1),
        ("golden", 2),
        ("stone", 3),
        ("iron", 4),
        ("diamond", 5),
        ("netherite", 6),
    ];
    const KINDS: [(&str, u8); 5] = [
        ("_pickaxe", 1),
        ("_axe", 2),
        ("_shovel", 3),
        ("_hoe", 4),
        ("_sword", 5),
    ];
    for (m, tier) in MATS {
        for (suf, kind) in KINDS {
            if let Ok(id) = Identifier::parse(&format!("minecraft:{m}{suf}")) {
                if host.item_key(&id) == Some(key) {
                    return Some((kind, tier));
                }
            }
        }
    }
    if let Ok(id) = Identifier::parse("minecraft:shears") {
        if host.item_key(&id) == Some(key) {
            return Some((6, 1));
        }
    }
    None
}

/// Best tool kind for a block id string, by name family.
fn wanted_kind(block: &str) -> Option<u8> {
    let b = block.strip_prefix("minecraft:").unwrap_or(block);
    const SHEAR: [&str; 5] = ["leaves", "wool", "vine", "cobweb", "grass"];
    if SHEAR.iter().any(|k| b.contains(k)) {
        return Some(6);
    }
    const AXE: [&str; 12] = [
        "_log", "_wood", "planks", "fence", "door", "trapdoor", "sign", "chest",
        "crafting_table", "bookshelf", "barrel", "pumpkin",
    ];
    if AXE.iter().any(|k| b.contains(k)) {
        return Some(2);
    }
    const PICK: [&str; 24] = [
        "stone", "cobble", "deepslate", "ore", "granite", "diorite", "andesite", "tuff",
        "brick", "terracotta", "concrete", "sandstone", "netherrack", "basalt", "blackstone",
        "obsidian", "quartz", "purpur", "prismarine", "anvil", "amethyst", "bone_block",
        "furnace", "copper",
    ];
    if PICK.iter().any(|k| b.contains(k)) {
        return Some(1);
    }
    const SHOVEL: [&str; 11] = [
        "dirt", "grass_block", "sand", "gravel", "clay", "snow", "soul_sand", "soul_soil",
        "mud", "farmland", "podzol",
    ];
    if SHOVEL.iter().any(|k| b.contains(k)) {
        return Some(3);
    }
    None
}

/// Channel shared by the client and the integrated/dedicated server for feature
/// flags and one-shot actions. Message 0 = feature bitmask (little-endian u32),
/// message 1 = clear container at block position (x/y/z little-endian i32).
const PAYLOAD_CHANNEL: &str = "tweakeroo:net";

static REMOTE_FLAGS: Mutex<Vec<(u128, u128)>> = Mutex::new(Vec::new());
/// 最近一次客户端同步过来的 128 位特性位图（服务端世界钩子用）。
static SERVER_GLOBAL_FLAGS: Mutex<u128> = Mutex::new(0);
static REMOTE_REACH: Mutex<Vec<(u128, usize)>> = Mutex::new(Vec::new());
/// 每个玩家同步来的 (范围限制索引, 网格步长索引)。
static REMOTE_CFG: Mutex<Vec<(u128, u8, u8)>> = Mutex::new(Vec::new());
/// (玩家 uuid, 是否正在强制距离, 预设索引)：避免每 tick 重复写属性修饰符。
static REACH_APPLIED: Mutex<Vec<(u128, bool, usize)>> = Mutex::new(Vec::new());

fn remote_flags(uuid: u128) -> u128 {
    lock(&REMOTE_FLAGS)
        .iter()
        .find(|(id, _)| *id == uuid)
        .map(|(_, bits)| *bits)
        .unwrap_or(0)
}

fn set_remote_flags(uuid: u128, bits: u128) {
    let mut table = lock(&REMOTE_FLAGS);
    if let Some(entry) = table.iter_mut().find(|(id, _)| *id == uuid) {
        entry.1 = bits;
    } else {
        table.push((uuid, bits));
    }
    *lock(&SERVER_GLOBAL_FLAGS) = bits;
}

/// 服务端世界钩子拿不到具体玩家时使用的位图：最近一次客户端同步的位图，
/// 单机同实例时再并入本地 UI 位图。
fn world_flags() -> u128 {
    let synced = *lock(&SERVER_GLOBAL_FLAGS);
    synced | local_flags_mask()
}

/// 某位玩家当前生效的完整位图。
fn flags_for(uuid: u128) -> u128 {
    remote_flags(uuid) | local_flags_mask()
}

fn set_remote_reach(uuid: u128, idx: usize) {
    let mut table = lock(&REMOTE_REACH);
    if let Some(entry) = table.iter_mut().find(|(id, _)| *id == uuid) {
        entry.1 = idx;
    } else {
        table.push((uuid, idx));
    }
}

fn remote_reach(uuid: u128) -> usize {
    lock(&REMOTE_REACH)
        .iter()
        .find(|(id, _)| *id == uuid)
        .map(|(_, idx)| *idx)
        .unwrap_or(0)
}

fn set_remote_cfg(uuid: u128, range: u8, grid: u8) {
    let mut table = lock(&REMOTE_CFG);
    if let Some(entry) = table.iter_mut().find(|(id, _, _)| *id == uuid) {
        entry.1 = range;
        entry.2 = grid;
    } else {
        table.push((uuid, range, grid));
    }
}

fn remote_cfg(uuid: u128) -> (u8, u8) {
    lock(&REMOTE_CFG)
        .iter()
        .find(|(id, _, _)| *id == uuid)
        .map(|(_, r, g)| (*r, *g))
        .unwrap_or((DEFAULT_RANGE_IDX as u8, DEFAULT_GRID_IDX as u8))
}

fn local_flags_mask() -> u128 {
    let ui = lock(&UI);
    let mut mask = 0u128;
    for (i, on) in ui.feat.iter().enumerate() {
        if *on && i < 128 {
            mask |= 1u128 << i;
        }
    }
    mask
}

/// Send the client's feature bitmask regularly (and right after a toggle) so
/// server-authoritative inventory moves follow the client's switches.
fn sync_flags(host: &mut dyn ClientHost, force: bool) {
    let mask = local_flags_mask();
    let due = {
        let mut ui = lock(&UI);
        ui.sync_acc = ui.sync_acc.saturating_add(1);
        let due = force || mask != ui.sync_mask || ui.sync_acc >= 10;
        if due {
            ui.sync_mask = mask;
            ui.sync_acc = 0;
        }
        due
    };
    if !due {
        return;
    }
    let (reach_idx, range_idx, grid_idx) = {
        let ui = lock(&UI);
        (
            ui.reach_idx % REACH_PRESETS.len(),
            ui.range_idx % RANGE_OPTIONS.len(),
            ui.grid_idx % GRID_OPTIONS.len(),
        )
    };
    let mut body = Vec::with_capacity(20);
    body.push(0u8);
    body.extend_from_slice(&mask.to_le_bytes());
    body.push(reach_idx as u8);
    body.push(range_idx as u8);
    body.push(grid_idx as u8);
    let _ = host.send_payload_to_server(
        &PayloadId(PAYLOAD_CHANNEL.to_owned()),
        PayloadBytes(body),
    );
}

/// Whether `item` is a tool by its registry id. Used to limit Auto Tool Switch
/// to tools while still covering modded tool items with vanilla suffixes.
fn tool_kind_id(host: &dyn mod_api::Host, item: mod_api::ItemKey) -> Option<u8> {
    let id = item.id(host);
    let name = id.rsplit(':').next().unwrap_or(id.as_str());
    if name == "shears" {
        return Some(6);
    }
    // pickaxe before axe, because "pickaxe" ends with "axe".
    if name.ends_with("pickaxe") || name.ends_with("hammer") || name.ends_with("excavator") {
        return Some(1);
    }
    if name.ends_with("shovel") {
        return Some(3);
    }
    if name.ends_with("hoe") || name.ends_with("mattock") {
        return Some(4);
    }
    if name.ends_with("sword") || name.ends_with("rapier") || name.ends_with("cleaver") {
        return Some(5);
    }
    if name.ends_with("axe") || name.ends_with("hatchet") {
        return Some(2);
    }
    None
}

/// Client-side Auto Tool hint: while a tool at remaining durability <= 6 has
/// no matching spare with more than 6 durability in the inventory, show the
/// centered "替换失败" toast once. The actual swap runs on the server.
fn auto_tool_notice(host: &mut dyn ClientHost) {
    let on = lock(&UI).feat[AUTO_TOOL];
    let mut low_item: Option<(mod_api::ItemKey, u8)> = None;
    if on {
        if let Some(held) = host
            .local_player()
            .and_then(|p| host.living(p.entity()))
            .and_then(|l| l.hand_item(host, Hand::Main))
        {
            if let Some(maxd) = host.max_damage(held.item()) {
                if maxd > 0 && held.damage() <= maxd {
                    let rem = maxd - held.damage();
                    if rem <= 6 {
                        if let Some(kind) = tool_kind_id(host, held.item()) {
                            low_item = Some((held.item(), kind));
                        }
                    }
                }
            }
        }
    }
    let Some((item, kind)) = low_item else {
        lock(&UI).auto_fail_item = None;
        return;
    };
    let spare = host.local_player().and_then(|p| {
        p.inventory(host).map(|stacks| {
            stacks.iter().any(|st| {
                if st.item() != item && tool_kind_id(host, st.item()) != Some(kind) {
                    return false;
                }
                let maxd = host.max_damage(st.item()).unwrap_or(0);
                maxd > 0 && st.damage() <= maxd && maxd - st.damage() > 6
            })
        })
    }).unwrap_or(false);
    let mut ui = lock(&UI);
    if spare {
        ui.auto_fail_item = None;
    } else if ui.auto_fail_item != Some(item) {
        ui.auto_fail_item = Some(item);
        let now = host.millis();
        if now >= ui.toast_until {
            ui.toast_until = now + 1500;
        }
    }
}

/// Server-side Auto Tool Switch: remaining durability <= 6 swaps in the best
/// same-item tool from the main inventory. A hotbar copy is selected in place;
/// a backpack copy is swapped with the held hotbar slot. Runs on the
/// authoritative side so slot numbers are exact and the client cannot drift.
/// 自定义交互距离：用服务端瞬时属性修饰符把玩家方块/实体交互距离设到预设值。
/// 仅服务器/整合服生效；关闭时移除修饰符还原原版数值。
fn server_reach(host: &mut dyn ServerHost, p: PlayerRef, flags: u128, idx: usize) {
    let Ok(id) = Identifier::parse("tweakeroo:reach_override") else {
        return;
    };
    let Some(living) = host.living(p.entity()) else {
        return;
    };
    let uuid = p.uuid();
    let on = flags & (1u128 << REACH_OVERRIDE) != 0;
    let idx = idx % REACH_PRESETS.len();
    let last = lock(&REACH_APPLIED)
        .iter()
        .find(|(u, _, _)| *u == uuid)
        .map(|(_, on, idx)| (*on, *idx));
    let attrs = ["minecraft:block_interaction_range", "minecraft:entity_interaction_range"];
    if on {
        let has = living
            .attribute_modifiers(host, attrs[0])
            .map(|v| v.iter().any(|m| m.id == id))
            .unwrap_or(false);
        if has && last == Some((true, idx)) {
            return;
        }
        let (block, entity) = REACH_PRESETS[idx];
        for (attr, target) in [(attrs[0], block), (attrs[1], entity)] {
            let base = living.attribute_base(host, attr).unwrap_or(target);
            let modifier = AttributeModifier::new(id.clone(), target - base, AttributeOperation::AddValue);
            let _ = living.replace_attribute_modifier(host, attr, modifier, ModifierLifetime::Transient);
        }
    } else {
        if last.is_none_or(|(on, _)| !on) {
            return;
        }
        for attr in attrs {
            let _ = living.remove_attribute_modifier(host, attr, &id);
        }
    }
    let mut table = lock(&REACH_APPLIED);
    if let Some(e) = table.iter_mut().find(|(u, _, _)| *u == uuid) {
        *e = (uuid, on, idx);
    } else {
        table.push((uuid, on, idx));
    }
}

fn server_auto_tool(host: &mut dyn ServerHost, p: PlayerRef, flags: u128) {
    if flags & (1u128 << AUTO_TOOL) == 0 {
        return;
    }
    let Some(cur) = p.selected_slot(host).filter(|s| *s < 9) else {
        return;
    };
    let Some(slots) = p.inventory_slots(host) else {
        return;
    };
    let Some(held) = slots
        .iter()
        .find(|(slot, _)| *slot == cur as u32)
        .map(|(_, stack)| stack.clone())
    else {
        return;
    };
    let Some(maxd) = host.max_damage(held.item()) else {
        return;
    };
    if maxd == 0 || held.damage() > maxd {
        return;
    }
    let item = held.item();
    let Some(kind) = tool_kind_id(host, item) else {
        return;
    };
    if maxd - held.damage() > 6 {
        return;
    }
    // Prefer an exact same-item spare; if none, accept another tool of the
    // same kind (e.g. another pickaxe, including modded/Tinkers tools).
    let mut best_same: Option<(u32, u32, ItemStack)> = None;
    let mut best_kind: Option<(u32, u32, ItemStack)> = None;
    for (slot, st) in &slots {
        if *slot >= 36 || *slot == cur as u32 {
            continue;
        }
        let same_item = st.item() == item;
        if !same_item && tool_kind_id(host, st.item()) != Some(kind) {
            continue;
        }
        let Some(mx) = host.max_damage(st.item()) else {
            continue;
        };
        if mx == 0 || st.damage() > mx {
            continue;
        }
        let rem = mx - st.damage();
        if rem <= 6 {
            continue;
        }
        let slot_best = if same_item { &mut best_same } else { &mut best_kind };
        if slot_best.as_ref().map_or(true, |(_, br, _)| rem > *br) {
            *slot_best = Some((*slot, rem, st.clone()));
        }
    }
    let Some((slot, _, spare)) = best_same.or(best_kind) else {
        return;
    };
    if slot < 9 {
        let _ = p.set_selected_slot(host, slot as usize);
        return;
    }
    let old = held;
    let _ = host.transaction(|host, _tx| -> Result<(), ()> {
        p.set_inventory_slot(host, cur as u32, Some(spare.clone()))
            .map_err(|_| ())?;
        p.set_inventory_slot(host, slot, Some(old.clone()))
            .map_err(|_| ())?;
        Ok(())
    });
}

/// Server-side Hand Restock: when the held stack has one item left and the
/// main inventory holds a fuller stack of the same item, select a hotbar one
/// or swap a backpack one into the held slot.
fn server_hand_restock(host: &mut dyn ServerHost, p: PlayerRef, flags: u128) {
    if flags & (1u128 << HAND_RESTOCK) == 0 {
        return;
    }
    let Some(cur) = p.selected_slot(host).filter(|s| *s < 9) else {
        return;
    };
    let Some(slots) = p.inventory_slots(host) else {
        return;
    };
    let Some(held) = slots
        .iter()
        .find(|(slot, _)| *slot == cur as u32)
        .map(|(_, stack)| stack.clone())
    else {
        return;
    };
    let n = held.count();
    if n > 1 || host.max_stack_size(held.item()).unwrap_or(1) <= 1 {
        return;
    }
    let mut hot: Option<(u32, u32)> = None;
    let mut inv: Option<(u32, u32)> = None;
    for (slot, st) in &slots {
        if *slot >= 36 || *slot == cur as u32 || !st.same_item(&held) {
            continue;
        }
        if st.count() <= n {
            continue;
        }
        if *slot < 9 {
            if hot.map_or(true, |(_, c)| st.count() > c) {
                hot = Some((*slot, st.count()));
            }
        } else if inv.map_or(true, |(_, c)| st.count() > c) {
            inv = Some((*slot, st.count()));
        }
    }
    if let Some((slot, _)) = hot {
        if p.set_selected_slot(host, slot as usize) {
            return;
        }
    }
    if let Some((slot, _)) = inv {
        let Some(spare) = slots
            .iter()
            .find(|(s, _)| *s == slot)
            .map(|(_, stack)| stack.clone())
        else {
            return;
        };
        let old = held;
        let _ = host.transaction(|host, _tx| -> Result<(), ()> {
            p.set_inventory_slot(host, cur as u32, Some(spare.clone()))
                .map_err(|_| ())?;
            p.set_inventory_slot(host, slot, Some(old.clone()))
                .map_err(|_| ())?;
            Ok(())
        });
    }
}

struct NetHandler;

impl IPayloadHandler for NetHandler {
    fn handle(
        &self,
        payload: PayloadBytes,
        context: &mut dyn IPayloadContext,
    ) -> Result<(), PayloadHandleError> {
        let b = payload.0;
        if b.len() >= 17 && b[0] == 0 {
            let mut raw = [0u8; 16];
            raw.copy_from_slice(&b[1..17]);
            let bits = u128::from_le_bytes(raw);
            if let Ok(player) = context.player() {
                set_remote_flags(player.uuid(), bits);
                if b.len() >= 18 {
                    set_remote_reach(player.uuid(), (b[17] as usize) % REACH_PRESETS.len());
                }
                if b.len() >= 20 {
                    set_remote_cfg(
                        player.uuid(),
                        b[18] % RANGE_OPTIONS.len() as u8,
                        b[19] % GRID_OPTIONS.len() as u8,
                    );
                }
            }
        } else if b.first() == Some(&2) {
            if let Ok(player) = context.player()
                && let Ok(host) = context.server_host()
            {
                let body = build_mh_snapshot(host, player);
                let _ = player.send_payload(
                    host,
                    &PayloadId(MH_CHANNEL.to_owned()),
                    PayloadBytes(body),
                );
            }
        }
        Ok(())
    }
}

/// Runs the timed click features from `client_tick_pre`:
///   * Scaffold (脚手架): while the use key is held, look down-forward and
///     click use every 4 ticks so a block is laid under the feet as you walk.
///   * Periodic Place (周期放置): click use every 10 ticks.
///   * Periodic Attack (周期攻击): click attack every `ATK_SPEEDS[atk_speed]`
///     ticks (default 10 ticks = 2 次/秒, adjustable 20/10/5/4/2/1/0.5 次/秒).
fn run_autos(host: &mut dyn ClientHost) {
    let (sc, pp, pa) = {
        let ui = lock(&UI);
        (ui.feat[0], ui.feat[PERIOD_PLACE], ui.feat[PERIOD_ATTACK])
    };
    // Scaffold
    if sc && key_down(host, "key.use") && held_is_stackable_block(host) {
        let due = {
            let mut ui = lock(&UI);
            ui.sc_acc += 1;
            if ui.sc_acc >= 4 {
                ui.sc_acc = 0;
                true
            } else {
                false
            }
        };
        if due {
            if let Some(cam) = host.camera() {
                let _ = host.set_local_rotation(cam.yaw, 72.0);
            }
            let _ = host.click_mapping("key.use");
        }
    } else {
        lock(&UI).sc_acc = 0;
    }
    // Periodic Place
    if pp {
        let due = {
            let mut ui = lock(&UI);
            ui.pp_acc += 1;
            if ui.pp_acc >= 10 {
                ui.pp_acc = 0;
                true
            } else {
                false
            }
        };
        if due {
            let _ = host.click_mapping("key.use");
        }
    } else {
        lock(&UI).pp_acc = 0;
    }
    // Periodic Attack (interval chosen by the 攻击速度 row, default 10 ticks = 2/s)
    if pa {
        let due = {
            let mut ui = lock(&UI);
            let interval = ATK_SPEEDS[ui.atk_speed % ATK_SPEEDS.len()].max(1);
            ui.pa_acc += 1;
            if ui.pa_acc >= interval {
                ui.pa_acc = 0;
                true
            } else {
                false
            }
        };
        if due {
            let _ = host.click_mapping("key.attack");
        }
    } else {
        lock(&UI).pa_acc = 0;
    }
    // Particle suppression: the API only offers a clear-all call.
    let (nw, np, nb) = {
        let ui = lock(&UI);
        (
            ui.feat[NO_WEATHER],
            ui.feat[NO_PARTICLES],
            ui.feat[NO_BREAK_PART],
        )
    };
    if nw || np || nb {
        let _ = host.clear_particles();
    }
}

/// Inventory Preview HUD: a compact grid of the carried main-inventory
/// stacks, drawn on the left middle of the screen while it is on.
fn draw_inventory_preview(host: &dyn ClientHost, event: &mut GuiRenderPostEvent<'_>) {
    let Some(p) = host.local_player() else {
        return;
    };
    let Some(stacks) = p.inventory(host) else {
        return;
    };
    if stacks.is_empty() {
        return;
    }
    let size = event.batch.size();
    let cols = 4usize;
    let cell = 18.0f32;
    let mut rows = (stacks.len() + cols - 1) / cols;
    if rows > 12 {
        rows = 12;
    }
    let w = cols as f32 * cell + 4.0;
    let h = rows as f32 * cell + 4.0;
    let x = 4.0f32;
    let mut y = ((size[1] - h) * 0.5).round();
    if y < 4.0 {
        y = 4.0;
    }
    event.batch.fill([x, y, w, h], 0x90_10_10_10);
    for (k, st) in stacks.iter().enumerate() {
        if k >= cols * rows {
            break;
        }
        let cx = x + 2.0 + (k % cols) as f32 * cell;
        let cy = y + 2.0 + (k / cols) as f32 * cell;
        let _ = event.batch.item_stack(st, [cx, cy], 16.0);
        let c = st.count();
        if c > 1 {
            let t = format!("{c}");
            let tw = event.batch.text_width(&t);
            event.batch.text(&t, [cx + 16.0 - tw, cy + 8.0], 0xFF_FF_FF_FF, true);
        }
    }
}

/// Hotbar Switch (快捷栏切换): move to the next hotbar slot that holds an
/// item, wrapping around and skipping empty ones.
fn cycle_hotbar(host: &mut dyn ClientHost) {
    let Some(p) = host.local_player() else {
        return;
    };
    let cur = p.selected_slot(host).unwrap_or(0) % 9;
    for k in 1..=9 {
        let s = ((cur + k) % 9) as u8;
        if host.select_hotbar_slot(s).is_err() {
            let _ = host.select_hotbar_slot(cur as u8);
            return;
        }
        let Some(living) = host.living(p.entity()) else {
            return;
        };
        if living.hand_item(host, Hand::Main).is_some() {
            return;
        }
    }
    let _ = host.select_hotbar_slot(cur as u8);
}

/// One-shot hotbar randomizer: move to a random non-empty hotbar slot.
fn random_hotbar(host: &mut dyn ClientHost) {
    let Some(p) = host.local_player() else { return };
    let Some(slots) = p.inventory(host) else { return };
    let cur = p.selected_slot(host).unwrap_or(0) % 9;
    let mut cands: Vec<u8> = Vec::new();
    for s in 0..9usize {
        if s != cur && slots.get(s).is_some_and(|v| v.count() > 0) {
            cands.push(s as u8);
        }
    }
    if cands.is_empty() {
        return;
    }
    let k = (host.millis() as usize) % cands.len();
    let _ = host.select_hotbar_slot(cands[k]);
}

/// The stacks inside a container item's `minecraft:container` component, each
/// with its slot index (0..=26), in slot order.
fn shulker_items(host: &dyn ClientHost, stack: &ItemStack) -> Vec<(usize, ItemStack)> {
    let Some(comp) = stack.components() else {
        return Vec::new();
    };
    let mut found: Option<&Tag> = None;
    for (k, v) in comp.as_nbt().iter() {
        if k.to_string_lossy() == "minecraft:container" {
            found = Some(v);
            break;
        }
    }
    let Some(Tag::List(items)) = found else {
        return Vec::new();
    };
    let host: &dyn mod_api::Host = host;
    let mut out: Vec<(usize, ItemStack)> = Vec::new();
    for (idx, it) in items.iter().enumerate() {
        let Tag::Compound(m) = it else {
            continue;
        };
        let mut slot = idx;
        let mut item_tag: Option<&Tag> = None;
        for (k, v) in m.iter() {
            match (k.to_string_lossy().as_str(), v) {
                ("slot", Tag::Int(s)) => slot = (*s).max(0) as usize,
                ("item", Tag::Compound(_)) => item_tag = Some(v),
                _ => {}
            }
        }
        if slot >= SHULKER_COLS * SHULKER_ROWS {
            continue;
        }
        let Some(Tag::Compound(sub)) = item_tag else {
            continue;
        };
        if let Some(st) = ItemStack::from_nbt(host, sub) {
            out.push((slot, st));
        }
    }
    out.sort_by_key(|(slot, _)| *slot);
    out
}

/// Drawn as the image component of a shulker box's tooltip: the box contents
/// as a 9 x 3 grid of item icons (with their stack counts) inside the normal
/// tooltip frame. The "潜影盒内容" header line above it comes from `item_tooltip`.
struct ShulkerPart;

#[mod_api::horizon_part]
impl ItemPart for ShulkerPart {
    fn tooltip_component(
        &self,
        host: &dyn ClientHost,
        event: &mut TooltipComponentEvent<'_>,
    ) -> Option<[f32; 2]> {
        if !lock(&UI).feat[SHULKER_PREVIEW] {
            return None;
        }
        if shulker_items(host, event.stack).is_empty() {
            return None;
        }
        Some([SHULKER_W, SHULKER_H])
    }

    fn tooltip_component_draw(
        &self,
        host: &dyn ClientHost,
        event: &mut TooltipComponentDrawEvent<'_>,
    ) {
        if !lock(&UI).feat[SHULKER_PREVIEW] {
            return;
        }
        for (slot, st) in shulker_items(host, event.stack) {
            let col = (slot % SHULKER_COLS) as f32;
            let row = (slot / SHULKER_COLS) as f32;
            let at = [
                event.origin[0] + col * SHULKER_CELL + 1.0,
                event.origin[1] + row * SHULKER_CELL + 1.0,
            ];
            event.draw.gui_draw_item_with(&st, at, None);
        }
    }
}



/// Read the cached habit settings (written by 保存设置) from the mod's config
/// directory into the live UI state. Called once each time a world starts.
/// Habit cache lives in the mod's own registered setting (the launcher keeps
/// it in `horizon-mods/.horizon-mod-data/tweakeroo/habit`, which survives
/// closing the app); `config/tweakeroo/state.txt` is kept as a second copy.
const HABIT_KEY: &str = "habit";

fn apply_state_text(text: &str) {
    let mut ui = lock(&UI);
    let mut any = false;
    for line in text.lines() {
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let v = v.trim();
        match k.trim() {
            "feat" => {
                let bits = u128::from_str_radix(v.trim_start_matches("0x"), 16).unwrap_or(0);
                for (i, slot) in ui.feat.iter_mut().enumerate() {
                    *slot = i < 128 && bits & (1u128 << i) != 0;
                }
                any = true;
            }
            "speed" => {
                if let Ok(n) = v.parse::<usize>() {
                    ui.speed = n % SPEEDS.len();
                    any = true;
                }
            }
            "atk_speed" => {
                if let Ok(n) = v.parse::<usize>() {
                    ui.atk_speed = n % ATK_SPEEDS.len();
                    any = true;
                }
            }
            "zoom" => {
                if let Ok(n) = v.parse::<usize>() {
                    ui.zoom = n % ZOOM_FACTORS.len();
                    any = true;
                }
            }
            "sens" => {
                if let Ok(n) = v.parse::<usize>() {
                    ui.sens = n % SENS_FACTORS.len();
                    any = true;
                }
            }
            "pdir" => {
                if let Ok(n) = v.parse::<usize>() {
                    ui.pdir = n % PRECISE_DIRS.len();
                    any = true;
                }
            }
            "mh" => {
                let bits = u64::from_str_radix(v.trim_start_matches("0x"), 16).unwrap_or(0);
                for (i, slot) in ui.mh.iter_mut().enumerate() {
                    *slot = i < 64 && bits & (1u64 << i) != 0;
                }
                if ui.mh[MH_STRUCT_MAIN]
                    && (0..9).all(|k| !ui.mh[MH_STRUCT_FIRST + k])
                {
                    for k in 0..9 {
                        ui.mh[MH_STRUCT_FIRST + k] = true;
                    }
                }
                any = true;
            }
            "mh_scale" => {
                if let Ok(n) = v.parse::<usize>() {
                    ui.mh_scale = n % MH_SCALES.len();
                    any = true;
                }
            }
            "mh_place" => {
                if let Ok(n) = v.parse::<usize>() {
                    ui.mh_place = n % MH_PLACES.len();
                    any = true;
                }
            }
            "reach_idx" => {
                if let Ok(n) = v.parse::<usize>() {
                    ui.reach_idx = n % REACH_PRESETS.len();
                    any = true;
                }
            }
            "range_idx" => {
                if let Ok(n) = v.parse::<usize>() {
                    ui.range_idx = n % RANGE_OPTIONS.len();
                    any = true;
                }
            }
            "grid_idx" => {
                if let Ok(n) = v.parse::<usize>() {
                    ui.grid_idx = n % GRID_OPTIONS.len();
                    any = true;
                }
            }
            "fly_idx" => {
                if let Ok(n) = v.parse::<usize>() {
                    ui.fly_idx = n % FLY_FACTORS.len();
                    any = true;
                }
            }
            "mh_colors" => {
                let vals: Vec<usize> = v
                    .split(',')
                    .filter_map(|x| x.trim().parse::<usize>().ok())
                    .collect();
                for i in 0..ui.mh_colors.len() {
                    if let Some(n) = vals.get(i) {
                        ui.mh_colors[i] = *n % mh_color_len(i);
                    }
                }
                any = true;
            }
            "chat_bg" => {
                if let Ok(n) = v.parse::<usize>() {
                    ui.chat_bg = n % CHAT_BG_NAMES.len();
                    any = true;
                }
            }
            _ => {}
        }
    }
    if any {
        ui.fp_acc = 0;
        ui.fp_hold = false;
        ui.sync_mask = u128::MAX;
    }
}

fn load_state(host: &dyn ClientHost) {
    // 1) The registered setting: persistent across app restarts.
    if let Some(text) = host.setting("tweakeroo", HABIT_KEY) {
        if text.contains("feat=") {
            apply_state_text(&text);
            return;
        }
    }
    // 2) Fallback: the config file copy.
    let Ok(path) = ConfigPath::new(STATE_FILE) else {
        return;
    };
    if let Ok(bytes) = host.config_files().read(&path) {
        if let Ok(text) = String::from_utf8(bytes) {
            apply_state_text(&text);
        }
    }
}

/// Write every switch and cycle choice to the cache (`保存设置`).
fn save_state(host: &dyn ClientHost) {
    let text = {
        let ui = lock(&UI);
        let mut bits = 0u128;
        for (i, on) in ui.feat.iter().enumerate() {
            if *on && i < 128 {
                bits |= 1u128 << i;
            }
        }
        let mut mh_bits = 0u64;
        for (i, on) in ui.mh.iter().enumerate() {
            if *on && i < 64 {
                mh_bits |= 1u64 << i;
            }
        }
        let mh_colors = format!(
            "{},{},{},{},{},{}",
            ui.mh_colors[0] % mh_color_len(0),
            ui.mh_colors[1] % mh_color_len(1),
            ui.mh_colors[2] % mh_color_len(2),
            ui.mh_colors[3] % mh_color_len(3),
            ui.mh_colors[4] % mh_color_len(4),
            ui.mh_colors[5] % mh_color_len(5),
        );
        format!(
            "feat=0x{bits:032x}\nspeed={}\natk_speed={}\nzoom={}\nsens={}\npdir={}\nreach_idx={}\nrange_idx={}\ngrid_idx={}\nfly_idx={}\nmh=0x{mh_bits:016x}\nmh_scale={}\nmh_place={}\nmh_colors={}\nchat_bg={}\n",
            ui.speed % SPEEDS.len(),
            ui.atk_speed % ATK_SPEEDS.len(),
            ui.zoom % ZOOM_FACTORS.len(),
            ui.sens % SENS_FACTORS.len(),
            ui.pdir % PRECISE_DIRS.len(),
            ui.reach_idx % REACH_PRESETS.len(),
            ui.range_idx % RANGE_OPTIONS.len(),
            ui.grid_idx % GRID_OPTIONS.len(),
            ui.fly_idx % FLY_FACTORS.len(),
            ui.mh_scale % MH_SCALES.len(),
            ui.mh_place % MH_PLACES.len(),
            mh_colors,
            ui.chat_bg % CHAT_BG_NAMES.len(),
        )
    };
    host.set_setting("tweakeroo", HABIT_KEY, &text);
    if let Ok(path) = ConfigPath::new(STATE_FILE) {
        let _ = host.config_files().write(&path, text.as_bytes());
    }
}

fn press(host: &mut dyn ClientHost, point: [f32; 2], touch: bool) -> bool {
    if !fresh(host) {
        return false;
    }
    let (btn, hs_btn, panel, close, back, rows, open, page, row_count, row_base, hidden) = {
        let ui = lock(&UI);
        (
            ui.btn, ui.hs_btn, ui.panel, ui.close, ui.back, ui.rows, ui.open, ui.page,
            ui.row_count, ui.row_base, ui.hidden,
        )
    };
    if !open {
        // Swallow taps while the panel is still sliding out.
        if lock(&UI).vis > 0.0 {
            return true;
        }
        if hidden {
            // Scheme 5: tap the button's old spot, or double-tap the right
            // side of the screen, to bring the button back.
            let size = *lock(&HUD_SIZE);
            let right = size[0] > 0.0 && point[0] >= size[0] * RIGHT_ZONE;
            let now = host.millis();
            let mut reveal = hit(btn, point, TOUCH_PAD);
            if !reveal && right {
                let mut ui = lock(&UI);
                let quick = ui.tap_ms > 0
                    && now.saturating_sub(ui.tap_ms) <= DOUBLE_TAP_MS
                    && (point[0] - ui.tap_pos[0]).abs() <= DOUBLE_TAP_DIST
                    && (point[1] - ui.tap_pos[1]).abs() <= DOUBLE_TAP_DIST;
                if quick {
                    reveal = true;
                    ui.tap_ms = 0;
                } else {
                    ui.tap_ms = now;
                    ui.tap_pos = point;
                }
            }
            if reveal {
                let mut ui = lock(&UI);
                ui.hidden = false;
                ui.hide_at = None;
                ui.tap_ms = 0;
                return true;
            }
            return false;
        }
        if hit(btn, point, TOUCH_PAD) {
            let mut ui = lock(&UI);
            ui.held = true;
            ui.drag = true;
            ui.drag_moved = false;
            ui.drag_touch = touch;
            ui.drag_off = [point[0] - btn[0], point[1] - btn[1]];
            ui.drag_from = point;
            return true;
        }
        if hit(hs_btn, point, TOUCH_PAD) {
            lock(&UI).held = true;
            cycle_hotbar(host);
            return true;
        }
        return false;
    }
    // Open: the close button.
    if hit(close, point, TOUCH_PAD) {
        let mut ui = lock(&UI);
        ui.open = false;
        ui.page = Page::Root;
        ui.scroll = 0;
        ui.scroll_active = false;
        ui.pending_tap = None;
        ui.held = true;
        return true;
    }
    // Tap on blank area outside the panel: close, and swallow the tap.
    if !hit(panel, point, 0.0) {
        let mut ui = lock(&UI);
        ui.open = false;
        ui.page = Page::Root;
        ui.scroll = 0;
        ui.scroll_active = false;
        ui.pending_tap = None;
        ui.held = true;
        return true;
    }
    // Back to the parent page: 分类详情 -> Tweakeroo 分类；分类/MiniHUD -> 一级菜单。
    if page != Page::Root && hit(back, point, TOUCH_PAD) {
        let mut ui = lock(&UI);
        ui.page = match page {
            Page::Cat(_) => Page::Tweak,
            Page::MiniHudCat(_) => Page::MiniHud,
            Page::Tweak | Page::MiniHud => Page::Root,
            Page::Root => Page::Root,
        };
        ui.scroll = 0;
        ui.scroll_active = false;
        ui.pending_tap = None;
        ui.held = true;
        return true;
    }
    for i in 0..row_count.min(MAX_ROWS) {
        if hit(rows[i], point, 0.0) {
            let idx = row_base + i;
            let mut ui = lock(&UI);
            ui.held = true;
            ui.scroll_active = true;
            ui.scroll_moved = false;
            ui.scroll_from = point;
            ui.scroll_start = ui.scroll;
            ui.pending_tap = Some((page, idx));
            return true;
        }
    }
    // Inside the panel but not on a row: drag anywhere to scroll, swallow the tap.
    let mut ui = lock(&UI);
    ui.held = true;
    ui.scroll_active = true;
    ui.scroll_moved = false;
    ui.scroll_from = point;
    ui.scroll_start = ui.scroll;
    ui.pending_tap = None;
    true
}

/// Apply the action of the row at `idx` on `page` (called on tap release, so
/// swiping the list never triggers a switch by accident).
fn activate_row(host: &mut dyn ClientHost, page: Page, idx: usize) {
    let mut ui = lock(&UI);
    match page {
        Page::Root => {
            ui.page = match idx {
                0 => Page::Tweak,
                1 => Page::MiniHud,
                _ => ui.page,
            };
            ui.scroll = 0;
        }
        Page::Tweak => {
            if idx < N_CATS {
                ui.page = Page::Cat(idx);
                ui.scroll = 0;
            }
        }
        Page::MiniHud => {
            if idx < MH_CATS.len() {
                ui.page = Page::MiniHudCat(idx);
                ui.scroll = 0;
            }
        }
        Page::MiniHudCat(c) => {
            if let Some(r) = rows_of_mh(c).get(idx) {
                match *r {
                    Row::MhFeat(f) => {
                        ui.mh[f] = !ui.mh[f];
                        if f == MH_STRUCT_MAIN && ui.mh[MH_STRUCT_MAIN] {
                            for k in 0..9 {
                                ui.mh[MH_STRUCT_FIRST + k] = true;
                            }
                        }
                    }
                    Row::MhScale => {
                        ui.mh_scale = (ui.mh_scale + 1) % MH_SCALES.len();
                    }
                    Row::MhPlace => {
                        ui.mh_place = (ui.mh_place + 1) % MH_PLACES.len();
                    }
                    Row::MhColor(g) => {
                        let gi = g.min(5);
                        ui.mh_colors[gi] = (ui.mh_colors[gi] + 1) % mh_color_len(gi);
                    }
                    Row::Save => {
                        ui.pending_save = true;
                    }
                    _ => {}
                }
            }
        }
        Page::Cat(c) => {
            if let Some(r) = rows_of(c).get(idx) {
                match *r {
                    Row::Feat(f) => {
                        ui.feat[f] = !ui.feat[f];
                        if f == FAST_PLACE {
                            ui.fp_acc = 0;
                            ui.fp_hold = false;
                        }
                        if f == AUTO_TOOL {
                            ui.auto_fail_item = None;
                        }
                        if f == AIM_LOCK || f == SNAP_AIM_LOCK {
                            ui.aim_locked = false;
                        }
                        if f == SNAP_AIM {
                            ui.snap_done = false;
                        }
                        ui.sync_mask = u128::MAX;
                    }
                    Row::Speed => {
                        ui.speed = (ui.speed + 1) % SPEEDS.len();
                        ui.fp_acc = 0;
                    }
                    Row::AttackSpeed => {
                        ui.atk_speed = (ui.atk_speed + 1) % ATK_SPEEDS.len();
                        ui.pa_acc = 0;
                    }
                    Row::Name(_) => {}
                    Row::ZoomScale => {
                        ui.zoom = (ui.zoom + 1) % ZOOM_FACTORS.len();
                    }
                    Row::Sensitivity => {
                        ui.sens = (ui.sens + 1) % SENS_FACTORS.len();
                    }
                    Row::ReachPreset => {
                        ui.reach_idx = (ui.reach_idx + 1) % REACH_PRESETS.len();
                    }
                    Row::RangeCycle => {
                        ui.range_idx = (ui.range_idx + 1) % RANGE_OPTIONS.len();
                        ui.sync_mask = u128::MAX;
                    }
                    Row::GridCycle => {
                        ui.grid_idx = (ui.grid_idx + 1) % GRID_OPTIONS.len();
                        ui.sync_mask = u128::MAX;
                    }
                    Row::FlyCycle => {
                        ui.fly_idx = (ui.fly_idx + 1) % FLY_FACTORS.len();
                    }
                    Row::HotbarNext => {
                        drop(ui);
                        cycle_hotbar(host);
                        return;
                    }
                    Row::HotbarRandom => {
                        drop(ui);
                        random_hotbar(host);
                        return;
                    }
                    Row::PreciseDir => {
                        ui.pdir = (ui.pdir + 1) % PRECISE_DIRS.len();
                    }
                    Row::ChatBg => {
                        ui.chat_bg = (ui.chat_bg + 1) % CHAT_BG_NAMES.len();
                    }
                    Row::Save => {
                        ui.pending_save = true;
                    }
                    _ => {}
                }
            }
        }
    }
    let _ = host;
}

/// Move the floating button with the pointer once it has travelled past
/// DRAG_THRESH, clamped into the screen.
fn drag_to(point: [f32; 2], size: [f32; 2]) {
    let mut ui = lock(&UI);
    if ui.scroll_active {
        let dx = point[0] - ui.scroll_from[0];
        let dy = point[1] - ui.scroll_from[1];
        if dx.abs() > DRAG_THRESH || dy.abs() > DRAG_THRESH {
            ui.scroll_moved = true;
        }
        if ui.scroll_moved {
            // 手指上滑 -> 内容向下翻（scroll 增大）。
            let step = ROW_H + ROW_GAP;
            let delta = (-dy / step).round() as i64;
            let max = ui.scroll_max as i64;
            let n = (ui.scroll_start as i64 + delta).clamp(0, max) as usize;
            ui.scroll = n;
        }
        return;
    }
    if !ui.drag {
        return;
    }
    if (point[0] - ui.drag_from[0]).abs() > DRAG_THRESH
        || (point[1] - ui.drag_from[1]).abs() > DRAG_THRESH
    {
        ui.drag_moved = true;
    }
    if ui.drag_moved && size[0] > 0.0 && size[1] > 0.0 {
        let max_x = (size[0] - ui.btn[2] - BTN_MARGIN).max(BTN_MARGIN);
        let max_y = (size[1] - ui.btn[3] - BTN_MARGIN).max(BTN_MARGIN);
        let nx = (point[0] - ui.drag_off[0]).clamp(BTN_MARGIN, max_x);
        let ny = (point[1] - ui.drag_off[1]).clamp(BTN_MARGIN, max_y);
        ui.btn_pos = Some([nx.round(), ny.round()]);
    }
}

/// Pointer lifted (`touch` tells which pointer, `lift` is false for a cancelled
/// touch): a drag on the floating button ends where it was dropped, a tap opens
/// the menu.
fn release(host: &mut dyn ClientHost, touch: bool, lift: bool) -> bool {
    let (was, tap, scroll) = {
        let mut ui = lock(&UI);
        let was = ui.held;
        ui.held = false;
        if ui.scroll_active {
            let moved = ui.scroll_moved;
            let tap = ui.pending_tap.take();
            ui.scroll_active = false;
            ui.scroll_moved = false;
            (was, if lift && !moved { tap } else { None }, true)
        } else {
            if ui.drag && ui.drag_touch == touch {
                let moved = ui.drag_moved;
                ui.drag = false;
                ui.drag_moved = false;
                if lift && !moved {
                    ui.open = true;
                    ui.page = Page::Root;
                    ui.scroll = 0;
                }
            }
            (was, None, false)
        }
    };
    if scroll {
        if let Some((page, idx)) = tap {
            activate_row(host, page, idx);
        }
        return true;
    }
    was
}

/// Numeric NBT value of an item component read from the item report.
fn tag_num(tag: &Tag) -> Option<f64> {
    match tag {
        Tag::Byte(v) => Some(f64::from(*v)),
        Tag::Short(v) => Some(f64::from(*v)),
        Tag::Int(v) => Some(f64::from(*v)),
        Tag::Long(v) => Some(*v as f64),
        Tag::Float(bits) => Some(f64::from(f32::from_bits(*bits))),
        Tag::Double(bits) => Some(f64::from_bits(*bits)),
        _ => None,
    }
}

fn tag_text(tag: &Tag) -> Option<String> {
    match tag {
        Tag::String(s) => Some(s.to_string_lossy()),
        _ => None,
    }
}

/// Chestplate armor + toughness rank with the base 1 the original Tweakeroo
/// `getArmorAndArmorToughnessValue` adds, from the item's attribute modifiers.
/// `None` when the item has no armor/toughness modifier data.
fn armor_toughness_value(host: &dyn ClientHost, key: mod_api::ItemKey) -> Option<f64> {
    let comp = host.item_default_component(key, "minecraft:attribute_modifiers")?;
    let list: &[Tag] = match &comp {
        Tag::List(v) => v.as_slice(),
        Tag::Compound(_) => match comp.get("modifiers") {
            Some(Tag::List(v)) => v.as_slice(),
            _ => return None,
        },
        _ => return None,
    };
    let mut total = 1.0f64;
    let mut found = false;
    for entry in list {
        if !matches!(entry, Tag::Compound(_)) {
            continue;
        }
        let Some(attr) = entry.get("type").and_then(tag_text) else {
            continue;
        };
        let short = attr.rsplit(':').next().unwrap_or(attr.as_str());
        if short != "armor" && short != "armor_toughness" {
            continue;
        }
        let slot = entry
            .get("slot")
            .and_then(tag_text)
            .unwrap_or_else(|| "any".to_owned());
        if slot != "chest" && slot != "any" {
            continue;
        }
        let Some(amount) = entry.get("amount").and_then(tag_num) else {
            continue;
        };
        let op = entry
            .get("operation")
            .and_then(tag_text)
            .unwrap_or_else(|| "add_value".to_owned());
        match op.as_str() {
            "add_value" => total += amount,
            "add_multiplied_base" => total += amount,
            "add_multiplied_total" => total *= 1.0 + amount,
            _ => continue,
        }
        found = true;
    }
    found.then_some(total)
}

fn is_elytra(host: &dyn ClientHost, key: mod_api::ItemKey) -> bool {
    key.id(host) == "minecraft:elytra"
}

/// Chest armor test: the `equippable` component's chest slot (mods included),
/// with the vanilla chestplate ids as a fallback for older item data.
fn is_chestplate(host: &dyn ClientHost, key: mod_api::ItemKey) -> bool {
    if let Some(tag) = host.item_default_component(key, "minecraft:equippable") {
        if let Some(slot) = tag.get("slot").and_then(tag_text) {
            if slot == "chest" {
                return true;
            }
        }
    }
    key.id(host).ends_with("_chestplate")
}

fn chest_rank_value(host: &dyn ClientHost, key: mod_api::ItemKey) -> f64 {
    if let Some(value) = armor_toughness_value(host, key) {
        if value > 1.0 {
            return value;
        }
    }
    let id = key.id(host);
    let name = id.strip_prefix("minecraft:").unwrap_or(&id);
    let (armor, toughness) = match name {
        "leather_chestplate" => (3.0, 0.0),
        "golden_chestplate" | "chainmail_chestplate" => (5.0, 0.0),
        "iron_chestplate" => (6.0, 0.0),
        "diamond_chestplate" => (8.0, 2.0),
        "netherite_chestplate" => (8.0, 3.0),
        _ => (0.0, 0.0),
    };
    1.0 + armor + toughness
}

fn enchant_level(stack: &ItemStack, id: &str) -> u32 {
    let want = id.rsplit(':').next().unwrap_or(id);
    stack
        .enchantments()
        .into_iter()
        .filter(|(key, _)| key.rsplit(':').next().unwrap_or(key.as_str()) == want)
        .map(|(_, level)| level)
        .max()
        .unwrap_or(0)
}

/// Original `equipBestElytra`: usable elytra, highest Unbreaking, then lowest
/// damage (later slot wins ties); only main inventory + hotbar slots 0..36.
fn best_elytra_slot(host: &dyn ClientHost) -> Option<u8> {
    let inv = host.local_inventory()?;
    let mut best: Option<(u32, u32, u8)> = None;
    for (i, slot) in inv.iter().enumerate() {
        let Some(stack) = slot else {
            continue;
        };
        if !is_elytra(host, stack.item()) {
            continue;
        }
        let max = host.max_damage(stack.item()).unwrap_or(0);
        let damage = stack.damage();
        if max < 11 || damage >= max - 10 {
            continue;
        }
        let unbreaking = enchant_level(stack, "minecraft:unbreaking");
        let better = match best {
            None => true,
            Some((best_unb, best_dmg, _)) => {
                unbreaking > best_unb || (unbreaking == best_unb && damage <= best_dmg)
            }
        };
        if better {
            best = Some((unbreaking, damage, i as u8));
        }
    }
    best.map(|(_, _, i)| i)
}

/// Original `swapElytraAndChestPlate`: best remaining chestplate by armor +
/// toughness, then Protection level (equal or better wins).
fn best_chestplate_slot(host: &dyn ClientHost) -> Option<u8> {
    let inv = host.local_inventory()?;
    let mut best: Option<(f64, u32, u8)> = None;
    for (i, slot) in inv.iter().enumerate() {
        let Some(stack) = slot else {
            continue;
        };
        if !is_chestplate(host, stack.item()) {
            continue;
        }
        let max = host.max_damage(stack.item()).unwrap_or(0);
        let damage = stack.damage();
        if max < 11 || damage >= max - 10 {
            continue;
        }
        let value = chest_rank_value(host, stack.item());
        let protection = enchant_level(stack, "minecraft:protection");
        let better = match best {
            None => true,
            Some((best_value, best_prot, _)) => {
                value > best_value || (value == best_value && protection >= best_prot)
            }
        };
        if better {
            best = Some((value, protection, i as u8));
        }
    }
    best.map(|(_, _, i)| i)
}

/// Auto Switch Elytra, following Tweakeroo with the trigger changed to a
/// double tap of the jump key (space):
/// * double-tap jump while airborne, not fall-flying, not in fluid, not
///   levitation, no screen: equip the best usable elytra if the chest slot
///   lacks one or it is about to break (damage > maxDamage - 10), then start
///   gliding;
/// * landing / stopping fall flight with an elytra on: equip the best usable
///   chestplate (damage < maxDamage - 10).
fn auto_elytra_tick(host: &mut dyn ClientHost) {
    let on = lock(&UI).feat[AUTO_ELYTRA];
    let screen_open = host.current_screen().is_some();
    let jump_down = host.playing() && !screen_open && key_down(host, "key.jump");
    let double_tap = {
        let mut ui = lock(&UI);
        if !on {
            ui.prev_glide = false;
            ui.elytra_air = false;
            ui.prev_jump = jump_down;
            ui.jump_tap_ms = 0;
            return;
        }
        let now = host.millis();
        let mut tapped = false;
        if jump_down && !ui.prev_jump {
            if ui.jump_tap_ms > 0
                && now.saturating_sub(ui.jump_tap_ms) <= JUMP_DOUBLE_TAP_MS
            {
                tapped = true;
                ui.jump_tap_ms = 0;
            } else {
                ui.jump_tap_ms = now;
            }
        }
        if screen_open || !host.playing() {
            ui.jump_tap_ms = 0;
        }
        ui.prev_jump = jump_down;
        tapped
    };
    let glide = host.local_is_fall_flying();
    let prev_glide = {
        let mut ui = lock(&UI);
        let prev = ui.prev_glide;
        ui.prev_glide = glide;
        prev
    };
    // The original equip/swap helpers return early while any screen is open.
    if screen_open {
        return;
    }
    // Original onStopFlying: fall flying just ended while the chest is elytra.
    if prev_glide && !glide {
        if let Some(chest) = host.local_chest_armor() {
            if is_elytra(host, chest.item()) {
                if let Some(slot) = best_chestplate_slot(host) {
                    let _ = host.swap_chest_armor(slot);
                }
                return;
            }
        }
    }
    if host.local_is_on_ground() {
        let airborne = {
            let mut ui = lock(&UI);
            ui.elytra_air
        };
        if airborne {
            lock(&UI).elytra_air = false;
            if let Some(chest) = host.local_chest_armor() {
                if is_elytra(host, chest.item()) {
                    if let Some(slot) = best_chestplate_slot(host) {
                        let _ = host.swap_chest_armor(slot);
                    }
                }
            }
        }
        return;
    }
    if host.local_is_flying() {
        return;
    }
    if glide {
        lock(&UI).elytra_air = true;
        return;
    }
    // The double tap is the only trigger for putting an elytra on.
    if !double_tap {
        return;
    }
    let Some(player) = host.local_player() else {
        return;
    };
    let in_fluid = player
        .entity()
        .fluid_heights(host)
        .map(|heights| !heights.is_empty())
        .unwrap_or(false);
    if in_fluid {
        return;
    }
    if let Some(key) = host.effect_key("minecraft:levitation") {
        if let Some(living) = host.living(player.entity()) {
            if living.effect(host, key).is_some() {
                return;
            }
        }
    }
    let need = match host.local_chest_armor() {
        Some(chest) if is_elytra(host, chest.item()) => {
            let max = host.max_damage(chest.item()).unwrap_or(0);
            chest.damage() > max.saturating_sub(10)
        }
        _ => true,
    };
    if need {
        if let Some(slot) = best_elytra_slot(host) {
            if host.swap_chest_armor(slot) {
                lock(&UI).elytra_air = true;
                let _ = host.start_local_player_gliding();
            }
        }
    } else {
        lock(&UI).elytra_air = true;
        let _ = host.start_local_player_gliding();
    }
}


/// Client-side batch runtime: aim lock/snap, fireworks, flight speed, death
/// coordinates, potion warnings, hold/fast-left-click and scaffold visibility refresh.
fn client_batch_tick(host: &mut dyn ClientHost) {
    // Refresh the mesher only when the scaffolding hide switch changes.
    let want_scaf = lock(&UI).feat[NO_SCAFFOLD_RENDER];
    let scaf_changed = {
        let mut ui = lock(&UI);
        if ui.scaffold_hidden != want_scaf {
            ui.scaffold_hidden = want_scaf;
            true
        } else {
            false
        }
    };
    if scaf_changed {
        host.refresh_render_visibility();
    }
    let (rocket, auto_weapon, fly, fly_brake, death_msg, potion_warn, fast_left, hold_atk, hold_use, fly_idx) = {
        let ui = lock(&UI);
        (
            ui.feat[AUTO_ROCKET], ui.feat[AUTO_WEAPON], ui.feat[FLY_SPEED], ui.feat[FLY_BRAKE],
            ui.feat[DEATH_COORDS], ui.feat[POTION_WARNING], ui.feat[FAST_LEFT_CLICK],
            ui.feat[HOLD_ATTACK], ui.feat[HOLD_USE],
            ui.fly_idx % FLY_FACTORS.len(),
        )
    };
    let safe = !lock(&UI).open && host.current_screen().is_none();

    // Auto switch to a firework rocket while gliding.
    if rocket && host.local_is_fall_flying() {
        let held_is_rocket = host.local_held_stack(Hand::Main).is_some_and(|st| {
            st.item().id(host).contains("firework_rocket")
        });
        if !held_is_rocket {
            let mut target = None;
            if let Some(slots) = host.local_inventory() {
                for (s, st) in slots.iter().take(9).enumerate() {
                    if st.as_ref().is_some_and(|st| st.item().id(host).contains("firework_rocket")) {
                        target = Some(s as u8);
                        break;
                    }
                }
            }
            if let Some(s) = target {
                let _ = host.select_hotbar_slot(s);
            }
        }
    }

    // Auto Switch Weapon: on the rising edge of attack, equip the best sword/axe.
    if safe {
        let atk_down = key_down(host, "key.attack");
        let prev = lock(&UI).prev_attack_down;
        lock(&UI).prev_attack_down = atk_down;
        if auto_weapon && atk_down && !prev {
            let current_ok = host
                .local_held_stack(Hand::Main)
                .and_then(|st| tool_of(host, st.item()))
                .is_some_and(|(kind, _)| kind == 2 || kind == 5);
            if !current_ok {
                let mut best: Option<(u8, u8, u8)> = None;
                if let Some(slots) = host.local_inventory() {
                    for (slot, st) in slots.iter().take(9).enumerate() {
                        let Some(stack) = st else { continue };
                        let Some((kind, tier)) = tool_of(host, stack.item()) else { continue };
                        if kind != 5 && kind != 2 {
                            continue;
                        }
                        let kind_score = if kind == 5 { 2 } else { 1 };
                        let score = (tier, kind_score);
                        let better = best.is_none_or(|(bt, bk, _)| score > (bt, bk));
                        if better {
                            best = Some((tier, kind_score, slot as u8));
                        }
                    }
                }
                if let Some((_, _, slot)) = best {
                    let _ = host.select_hotbar_slot(slot);
                }
            }
        }
    }

    // Flight speed / Brake: steer horizontal velocity, or damp it with no key held.
    if (fly || fly_brake) && safe && host.local_is_flying() {
        if let (Some(p), Some(rot)) = (host.local_player(), host.local_rotation()) {
            let fwd = (key_down(host, "key.forward") as i32 - key_down(host, "key.back") as i32) as f32;
            let left = (key_down(host, "key.left") as i32 - key_down(host, "key.right") as i32) as f32;
            if fly && (fwd != 0.0 || left != 0.0) {
                let yr = rot[0].to_radians();
                let (sy, cy) = yr.sin_cos();
                let fx = -sy;
                let fz = cy;
                let lx = cy;
                let lz = sy;
                let mut vx = fx * fwd + lx * left;
                let mut vz = fz * fwd + lz * left;
                let len = (vx * vx + vz * vz).sqrt();
                if len > 0.001 {
                    vx /= len;
                    vz /= len;
                }
                let speed = 0.05 * FLY_FACTORS[fly_idx] as f64;
                let vy = p.entity().velocity(host).map(|v| v[1]).unwrap_or(0.0);
                host.set_local_player_velocity([vx as f64 * speed, vy, vz as f64 * speed]);
            } else if fly_brake && fwd == 0.0 && left == 0.0 {
                if let Some(v) = p.entity().velocity(host) {
                    if v[0].abs() > 0.005 || v[2].abs() > 0.005 {
                        host.set_local_player_velocity([v[0] * 0.35, v[1], v[2] * 0.35]);
                    }
                }
            }
        }
    }

    // Death coordinates notice.
    if death_msg {
        if let Some(p) = host.local_player() {
            let hp = host.living(p.entity()).and_then(|l| l.health(host)).unwrap_or(1.0);
            let was = lock(&UI).death_reported;
            if hp <= 0.0 && !was {
                lock(&UI).death_reported = true;
                if let Some(pos) = p.entity().position(host) {
                    let _ = host.chat_line(Text::literal(format!(
                        "[Tweakeroo] 死亡坐标: X {:.1}  Y {:.1}  Z {:.1}",
                        pos[0], pos[1], pos[2]
                    )));
                }
            } else if hp > 0.0 && was {
                lock(&UI).death_reported = false;
            }
        }
    }

    // Potion effect expiry warning (10 seconds left, once per effect).
    if potion_warn {
        let mut notices: Vec<String> = Vec::new();
        if let Some(p) = host.local_player() {
            if let Some(l) = host.living(p.entity()) {
                if let Some(effects) = l.effects(host) {
                    let mut active: Vec<String> = Vec::new();
                    let mut due: Vec<(String, i32)> = Vec::new();
                    for e in effects {
                        let name = e.id.id(host);
                        if name.is_empty() {
                            continue;
                        }
                        active.push(name.clone());
                        if e.duration > 0 && e.duration <= 200 {
                            due.push((name, e.duration));
                        }
                    }
                    let mut ui = lock(&UI);
                    ui.potion_warned.retain(|k| active.iter().any(|n| n == k));
                    for (name, dur) in due {
                        if !ui.potion_warned.contains(&name) {
                            ui.potion_warned.push(name.clone());
                            notices.push(format!(
                                "[Tweakeroo] 药水效果即将结束: {} ({} 秒)",
                                name,
                                (dur + 19) / 20
                            ));
                        }
                    }
                }
            }
        }
        for msg in notices {
            let _ = host.chat_line(Text::literal(msg));
        }
    }

    // Hold Attack / Hold Use: keep the mapping held while the menu is closed.
    {
        let prev_atk = lock(&UI).hold_atk_prev;
        if hold_atk && safe {
            if !prev_atk {
                let _ = host.set_mapping_down("key.attack", true);
                lock(&UI).hold_atk_prev = true;
            }
        } else if prev_atk {
            let _ = host.set_mapping_down("key.attack", false);
            lock(&UI).hold_atk_prev = false;
        }
        let prev_use = lock(&UI).hold_use_prev;
        if hold_use && safe {
            if !prev_use {
                let _ = host.set_mapping_down("key.use", true);
                lock(&UI).hold_use_prev = true;
            }
        } else if prev_use {
            let _ = host.set_mapping_down("key.use", false);
            lock(&UI).hold_use_prev = false;
        }
    }

    // Fast Left Click: extra attack clicks every 2 ticks while the key is held.
    if fast_left && safe && key_down(host, "key.attack") {
        let due = {
            let mut ui = lock(&UI);
            ui.fast_left_acc += 1;
            if ui.fast_left_acc >= 2 {
                ui.fast_left_acc = 0;
                true
            } else {
                false
            }
        };
        if due {
            let _ = host.click_mapping("key.attack");
        }
    } else {
        lock(&UI).fast_left_acc = 0;
    }
}

fn placement_rule_allows(host: &dyn ClientHost, event: &mod_api::PlacementInputEvent<'_>) -> bool {
    let (range_on, grid_on, range, grid) = {
        let ui = lock(&UI);
        (
            ui.feat[2],
            ui.feat[1],
            RANGE_OPTIONS[ui.range_idx % RANGE_OPTIONS.len()],
            GRID_OPTIONS[ui.grid_idx % GRID_OPTIONS.len()],
        )
    };
    if !range_on && !grid_on {
        return true;
    }
    let Some(p) = host.local_player() else {
        return true;
    };
    let target = [
        event.click.pos[0] + event.hit.face[0],
        event.click.pos[1] + event.hit.face[1],
        event.click.pos[2] + event.hit.face[2],
    ];
    if grid_on && (target[0].rem_euclid(grid) != 0 || target[2].rem_euclid(grid) != 0) {
        return false;
    }
    if range_on {
        if let Some(pos) = p.entity().position(host) {
            let dx = (target[0] as f64 + 0.5) - pos[0];
            let dy = (target[1] as f64 + 0.5) - (pos[1] + 0.9);
            let dz = (target[2] as f64 + 0.5) - pos[2];
            if (dx * dx + dy * dy + dz * dz).sqrt() > range + 0.75 {
                return false;
            }
        }
    }
    true
}

fn server_break_allowed(host: &mut dyn ServerHost, p: PlayerRef, pos: [i32; 3], flags: u128, cfg: (u8, u8)) -> bool {
    let range_on = flags & (1u128 << BREAK_RESTRICT) != 0;
    let grid_on = flags & (1u128 << BREAK_GRID) != 0;
    if !range_on && !grid_on {
        return true;
    }
    if grid_on {
        let grid = GRID_OPTIONS[(cfg.1 as usize) % GRID_OPTIONS.len()];
        if pos[0].rem_euclid(grid) != 0 || pos[2].rem_euclid(grid) != 0 {
            return false;
        }
    }
    if range_on {
        if let Some(p0) = p.entity().position(host) {
            let range = RANGE_OPTIONS[(cfg.0 as usize) % RANGE_OPTIONS.len()];
            let dx = (pos[0] as f64 + 0.5) - p0[0];
            let dy = (pos[1] as f64 + 0.5) - (p0[1] + 0.9);
            let dz = (pos[2] as f64 + 0.5) - p0[2];
            if (dx * dx + dy * dy + dz * dz).sqrt() > range + 0.75 {
                return false;
            }
        }
    }
    true
}

/// Block Type Break Restriction: only break blocks matching the block item held in main hand.
fn break_type_allowed(host: &mut dyn ServerHost, p: PlayerRef, pos: [i32; 3], flags: u128) -> bool {
    if flags & (1u128 << BREAK_TYPE) == 0 {
        return true;
    }
    let held_id = host
        .living(p.entity())
        .and_then(|l| l.hand_item(host, Hand::Main))
        .map(|st| st.item().id(host));
    let Some(held_id) = held_id else {
        return false;
    };
    let dim = p
        .dimension(host)
        .map(|d| d.to_string())
        .unwrap_or_else(|| "minecraft:overworld".to_owned());
    let block_name = host
        .level(&dim)
        .and_then(|lvl| lvl.block_state(host, pos))
        .and_then(|st| host.block_state_string(st))
        .map(|s| s.split('[').next().unwrap_or("").to_owned());
    block_name.as_deref() == Some(held_id.as_str())
}

/// Break Replace: put the just-broken block back from the breaker's inventory.
fn replace_broken_block(host: &mut dyn ServerHost, event: &PlayerDestroyedBlockEvent, flags: u128) {
    if flags & (1u128 << BREAK_REPLACE) == 0 {
        return;
    }
    let Some(p) = host.acting_player() else {
        return;
    };
    if !matches!(p.game_mode(host), Some(GameMode::Survival | GameMode::Adventure)) {
        return;
    }
    let Some(state_text) = host.block_state_string(event.state) else {
        return;
    };
    let base = state_text.split('[').next().unwrap_or("");
    let Ok(id) = Identifier::parse(base) else {
        return;
    };
    let Some(item) = host.item_key(&id) else {
        return;
    };
    let Some(slots) = p.inventory_slots(host) else {
        return;
    };
    let mut chosen: Option<(u32, ItemStack)> = None;
    for (slot, st) in &slots {
        if *slot >= 36 || st.item() != item || st.count() == 0 {
            continue;
        }
        let better = chosen.as_ref().is_none_or(|(s, _)| *slot < 9 && *s >= 9);
        if better {
            chosen = Some((*slot, st.clone()));
        }
    }
    let Some((slot, mut stack)) = chosen else {
        return;
    };
    let dim = p
        .dimension(host)
        .map(|d| d.to_string())
        .unwrap_or_else(|| "minecraft:overworld".to_owned());
    let Some(level) = host.level(&dim) else {
        return;
    };
    let placed = matches!(
        level.set_block(
            host,
            event.pos,
            event.state,
            BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
        ),
        Ok(true)
    );
    if !placed {
        return;
    }
    let left = stack.count().saturating_sub(1);
    let replacement = if left > 0 {
        if stack.set_count(left).is_err() {
            return;
        }
        Some(stack)
    } else {
        None
    };
    let _ = p.set_inventory_slot(host, slot, replacement);
}

/// Angel Block: place the held block in mid-air where the player looks on an empty-hand use packet.
fn try_angel_block(host: &mut dyn ServerHost, event: &PlayerAirRightClickEvent<'_>) {
    let flags = flags_for(event.player);
    if flags & (1u128 << ANGEL_BLOCK) == 0 {
        return;
    }
    let Some(p) = host.player(event.player) else {
        return;
    };
    let mode = p.game_mode(host);
    if matches!(mode, Some(GameMode::Spectator)) {
        return;
    }
    let consume = matches!(mode, Some(GameMode::Survival | GameMode::Adventure));
    let hand = if event.hand == "offhand" { Hand::Off } else { Hand::Main };
    let Some(living) = host.living(p.entity()) else {
        return;
    };
    let Some(stack) = living.hand_item(host, hand) else {
        return;
    };
    let n = stack.count();
    if n == 0 {
        return;
    }
    let item_id = stack.item().id(host);
    let Some(state) = host.block_state_id(&item_id) else {
        return;
    };
    let Some(eye) = p.entity().eye_position(host) else {
        return;
    };
    let Some(rot) = p.entity().rotation(host) else {
        return;
    };
    let yr = rot[0].to_radians() as f64;
    let pr = rot[1].to_radians() as f64;
    let dx = -yr.sin() * pr.cos();
    let dy = -pr.sin();
    let dz = yr.cos() * pr.cos();
    let dist = 4.5;
    let pos = [
        (eye[0] + dx * dist).floor() as i32,
        (eye[1] + dy * dist).floor() as i32,
        (eye[2] + dz * dist).floor() as i32,
    ];
    let dim = p
        .dimension(host)
        .map(|d| d.to_string())
        .unwrap_or_else(|| "minecraft:overworld".to_owned());
    let Some(level) = host.level(&dim) else {
        return;
    };
    let Some(old) = level.block_state(host, pos) else {
        return;
    };
    if !host.block_states().is_air(old).unwrap_or(false) {
        return;
    }
    let placed = matches!(
        level.set_block(
            host,
            pos,
            state,
            BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
        ),
        Ok(true)
    );
    if !placed {
        return;
    }
    let slot = match hand {
        Hand::Main => p.selected_slot(host).unwrap_or(0) as u32,
        Hand::Off => 40,
    };
    if consume {
        let left = n.saturating_sub(1);
        let mut ns = stack.clone();
        let replacement = if left > 0 {
            let _ = ns.set_count(left);
            Some(ns)
        } else {
            None
        };
        let _ = p.set_inventory_slot(host, slot, replacement);
    }
}

fn player_in_nether_portal(host: &dyn ClientHost) -> bool {
    let Some(pos) = host
        .local_player()
        .and_then(|p| p.entity().position(host))
    else {
        return false;
    };
    let block = [pos[0].floor() as i32, pos[1].floor() as i32, pos[2].floor() as i32];
    let Some(level) = host.level(host.dimension()) else {
        return false;
    };
    level
        .block_state(host, block)
        .and_then(|st| host.block_state_string(st))
        .is_some_and(|s| s.contains("nether_portal"))
}

fn text_has(t: &Text, needle: &str) -> bool {
    let hit = match &t.content {
        mod_api::text::TextContent::Literal(s) => s.contains(needle),
        mod_api::text::TextContent::Translatable { key, .. } => key.contains(needle),
        _ => false,
    };
    hit || t.children.iter().any(|c| text_has(c, needle))
}

/// Slime block part: when 禁用粘液块减速 is on, restore ordinary 0.6 friction.
struct SlimePart;

#[mod_api::horizon_part]
impl BlockPart for SlimePart {
    fn friction(&self, _context: &dyn LoopContext, event: &mut FrictionEvent<'_>) {
        if world_flags() & (1u128 << NO_SLIME_SLOW) != 0 {
            event.friction = 0.6;
        }
    }
}

/// Scaffolding block part: lets the mesher omit scaffolding while the toggle is on.
struct ScaffoldPart;

#[mod_api::horizon_part]
impl BlockPart for ScaffoldPart {
    fn block_render_visibility(
        &self,
        _host: &dyn ClientHost,
        event: &mut BlockRenderVisibilityEvent,
    ) {
        if world_flags() & (1u128 << NO_SCAFFOLD_RENDER) != 0 {
            event.hidden = true;
        }
    }
}

#[derive(Default)]
struct Tweakeroo;

#[mod_api::horizon_mod]
impl Hooks for Tweakeroo {
    fn register(&self, r: &mut dyn Registrar, _cx: &RegistrationContext) {
        let _ = r.register_setting(SettingSpec::toggle("enabled", "Tweakeroo", true));
        let _ = r.register_setting(SettingSpec::toggle("debug", "Debug HUD", true));
        // Storage slot for the 习惯设置 → 保存设置 habit cache.
        let _ = r.register_setting(SettingSpec::toggle("habit", "习惯设置记忆", true));
        let _ = r.register_key_mapping(KeyRegistration::new("toggle", "key.keyboard.c"));
        // Shulker Box Preview: one tooltip image part on every shulker box item.
        for id in SHULKER_IDS {
            let key = r.item_key(id);
            r.item_part(key, ShulkerPart);
        }
        // Disable Scaffolding Rendering: mesher-level block part on scaffolding.
        let scaffold_key = r.block_key("minecraft:scaffolding");
        r.block_part(scaffold_key, ScaffoldPart);
        // Disable Slime Block Slowdown: friction override on slime blocks.
        let slime_key = r.block_key("minecraft:slime_block");
        r.block_part(slime_key, SlimePart);
        // Feature flag sync + one-click clear-container action from client to server.
        let mut payloads = r.payload_handlers();
        payloads.registrar("1").play_raw(
            PayloadId(PAYLOAD_CHANNEL.to_owned()),
            Some(std::sync::Arc::new(NetHandler)),
        );
        payloads.registrar("1").optional().play_to_client(
            PayloadId(MH_CHANNEL.to_owned()),
            Some(std::sync::Arc::new(MhClientHandler)),
        );
    }

    /// Disable Overworld Fog / Disable Nether Fog, mapped to Tweakeroo:
    /// * Overworld: the original mixin sets the final shader fog to
    ///   `max(512, viewDistance) * 1.6` .. `* 2.0` (thick fog off, not lava),
    ///   pushing distance fog out past the view. Move both fog ranges and the
    ///   sky/cloud ends to those distances.
    /// * Nether: the original cancels `DimensionEffects.Nether.useThickFog`,
    ///   i.e. drops the Nether's 10..96 thick environmental fog and leaves the
    ///   engine's normal render-distance fog.
    fn render_fog(&self, host: &dyn ClientHost, event: &mut RenderFogEvent<'_>) {
        let (overworld, nether, all_fog, no_rd_fog, water_vis, lava_vis) = {
            let ui = lock(&UI);
            (
                ui.feat[NO_OVERWORLD_FOG],
                ui.feat[NO_NETHER_FOG],
                ui.feat[ALL_TERRAIN_FOG],
                ui.feat[RENDER_DIST_FOG],
                ui.feat[WATER_VIS],
                ui.feat[LAVA_VIS],
            )
        };
        if !(overworld || nether || all_fog || no_rd_fog || water_vis || lava_vis) {
            return;
        }
        use mod_api::client::fog::FogType;
        if all_fog {
            event.fog.environmental_start = 1.0e9;
            event.fog.environmental_end = 2.0e9;
        }
        if no_rd_fog {
            event.fog.render_distance_start = 1.0e9;
            event.fog.render_distance_end = 2.0e9;
            event.fog.sky_end = event.fog.sky_end.max(2.0e9);
            event.fog.cloud_end = event.fog.cloud_end.max(2.0e9);
        }
        match event.fog_type {
            FogType::Water if water_vis => {
                event.fog.environmental_start = 1.0;
                event.fog.environmental_end = 96.0;
            }
            FogType::Lava if lava_vis => {
                event.fog.environmental_start = 1.0;
                event.fog.environmental_end = 64.0;
            }
            FogType::Atmospheric => {
                let dim = host.dimension();
                if dim == "minecraft:the_nether" {
                    if nether || all_fog {
                        event.fog.environmental_start = 1.0e9;
                        event.fog.environmental_end = 2.0e9;
                    }
                } else if dim == "minecraft:overworld" && (overworld || all_fog) {
                    let rd = event.fog.render_distance_end.max(0.0);
                    let distance = 512.0f32.max(rd);
                    let start = distance * 1.6;
                    let end = distance * 2.0;
                    event.fog.environmental_start = start;
                    event.fog.environmental_end = end;
                    event.fog.render_distance_start = start;
                    event.fog.render_distance_end = end;
                    event.fog.sky_end = end;
                    event.fog.cloud_end = end;
                }
            }
            _ => {}
        }
    }

    /// Per-frame mouse/pad turn: Free Camera takes the turn for its own look
    /// and cancels the player's turn; Aim Lock cancels turning while locked;
    /// Invert View flips the pitch delta, Sensitivity scales both deltas and
    /// Smooth View applies 35% now and keeps the rest for the coming ticks.
    fn player_turn(&self, host: &dyn ClientHost, event: &mut PlayerTurnEvent) -> Flow {
        let (free, fc_active, locked, invert, sens_on, smooth, snap, sens_k) = {
            let ui = lock(&UI);
            (
                ui.feat[FREE_CAM],
                ui.fc_active,
                ui.feat[AIM_LOCK] || ui.feat[SNAP_AIM_LOCK],
                ui.feat[INVERT_VIEW],
                ui.feat[SENSITIVITY],
                ui.feat[SMOOTH_VIEW],
                ui.feat[ANGLE_SNAP],
                SENS_FACTORS[ui.sens % SENS_FACTORS.len()],
            )
        };
        if free && fc_active {
            let mut ui = lock(&UI);
            ui.fc_yaw += (event.xo * 0.15) as f32;
            ui.fc_pitch = (ui.fc_pitch + (event.yo * 0.15) as f32).clamp(-90.0, 90.0);
            event.xo = 0.0;
            event.yo = 0.0;
            event.cancelled = true;
            return Flow::Cancel;
        }
        if locked {
            event.xo = 0.0;
            event.yo = 0.0;
            event.cancelled = true;
            return Flow::Cancel;
        }
        let mut dy = event.xo * 0.15;
        let mut dp = event.yo * 0.15;
        if invert {
            dp = -dp;
        }
        if sens_on {
            dy *= f64::from(sens_k);
            dp *= f64::from(sens_k);
        }
        if smooth && !snap {
            let mut ui = lock(&UI);
            ui.smooth_yaw += dy as f32;
            ui.smooth_pitch += dp as f32;
            let ay = ui.smooth_yaw * 0.35;
            let ap = ui.smooth_pitch * 0.35;
            ui.smooth_yaw -= ay;
            ui.smooth_pitch -= ap;
            dy = f64::from(ay);
            dp = f64::from(ap);
        } else if snap {
            let mut ui = lock(&UI);
            ui.smooth_yaw = 0.0;
            ui.smooth_pitch = 0.0;
        }
        if snap {
            if let Some(cur) = host.local_rotation() {
                let step = f64::from(SNAP_STEP);
                let target_yaw = f64::from(cur[0]) + dy;
                let target_pitch = (f64::from(cur[1]) + dp).clamp(-90.0, 90.0);
                let sy = (target_yaw / step).round() * step;
                let sp = ((target_pitch / step).round() * step).clamp(-90.0, 90.0);
                dy = sy - f64::from(cur[0]);
                dp = sp - f64::from(cur[1]);
            }
        }
        event.xo = dy / 0.15;
        event.yo = dp / 0.15;
        Flow::Continue
    }

    /// Free Camera movement: the movement keys steer the detached camera and
    /// are cleared so the actual player stays where they were.
    fn movement_input(&self, _host: &dyn ClientHost, event: &mut MovementInputEvent) {
        let (free, active, yaw, pitch) = {
            let ui = lock(&UI);
            (ui.feat[FREE_CAM], ui.fc_active, ui.fc_yaw, ui.fc_pitch)
        };
        if !(free && active) {
            return;
        }
        let f = f64::from(event.forward);
        let st = f64::from(event.strafe);
        let yr = f64::from(yaw).to_radians();
        let pr = f64::from(pitch).to_radians();
        let (sy, cy) = yr.sin_cos();
        let (sp, cp) = pr.sin_cos();
        let up = (i32::from(event.jump) - i32::from(event.sneak)) as f64;
        // Spectator-style movement: forward follows the camera's pitch, strafe
        // stays horizontal, jump/sneak move straight up/down.
        let mut ui = lock(&UI);
        ui.fc_pos[0] += (-sy * cp * f + cy * st) * 0.35;
        ui.fc_pos[1] += (-sp * f) * 0.35 + up * 0.25;
        ui.fc_pos[2] += (cy * cp * f + sy * st) * 0.35;
        drop(ui);
        event.forward = 0.0;
        event.strafe = 0.0;
        event.jump = false;
        event.sneak = false;
        event.forward_key = false;
        event.backward_key = false;
        event.left_key = false;
        event.right_key = false;
        event.sprint = false;
    }

    /// Runs before the client tick: queued `key.use` clicks are consumed by
    /// this tick, so Fast Place fires from here.
    fn client_tick_pre(&self, host: &mut dyn ClientHost, _event: &mut ClientTickPreEvent) {
        // The "toggle" binding in Controls (default C): each press queues one
        // click on the mod mapping, which only a poll here takes off.
        let mut presses = 0u32;
        while host.consume_click("tweakeroo", "toggle") {
            presses += 1;
            if presses > 8 {
                break;
            }
        }
        if presses % 2 == 1 && host.playing() {
            let mut ui = lock(&UI);
            ui.open = !ui.open;
            ui.page = Page::Root;
            ui.scroll = 0;
            ui.scroll_active = false;
            ui.pending_tap = None;
        }
        if !host.playing() {
            let mut ui = lock(&UI);
            ui.hidden = false;
            ui.hide_at = None;
            ui.was_open = false;
            ui.tap_ms = 0;
            ui.loaded = false;
            ui.fp_acc = 0;
            ui.fp_hold = false;
            ui.fs_sent = false;
            ui.sc_acc = 0;
            ui.pp_acc = 0;
            ui.pa_acc = 0;
            ui.sync_mask = u128::MAX;
            ui.sync_acc = 0;
            ui.auto_fail_item = None;
            ui.prev_glide = false;
            ui.elytra_air = false;
            ui.prev_jump = false;
            ui.jump_tap_ms = 0;
            ui.aim_locked = false;
            ui.snap_done = false;
            ui.fc_active = false;
            ui.smooth_yaw = 0.0;
            ui.smooth_pitch = 0.0;
            ui.death_reported = false;
            ui.potion_warned.clear();
            ui.fast_left_acc = 0;
            ui.hold_atk_prev = false;
            ui.hold_use_prev = false;
            ui.sprint_owned = false;
            ui.sneak_owned = false;
            ui.prev_attack_down = false;
            return;
        }
        // Habit Settings: once per world entry, load what 保存设置 cached, so
        // the switches do not have to be turned on by hand again.
        if !lock(&UI).loaded {
            load_state(host);
            lock(&UI).loaded = true;
            lock(&UI).sync_mask = u128::MAX;
        }
        // 保存设置: write the habit cache here, where the config area is open.
        if lock(&UI).pending_save {
            lock(&UI).pending_save = false;
            save_state(host);
            lock(&UI).saved_until = host.millis().saturating_add(2000);
        }
        // Keep the server's feature bitmask in step with the client's menu.
        sync_flags(host, false);
        // ---- Free Camera state (detach / reset); rotation is applied after the tick ----
        view_tick_pre(host);
        // ---- Batch features (rocket, flight speed, notices, holds, fast left click) ----
        client_batch_tick(host);
        // ---- Auto Switch Elytra ----
        auto_elytra_tick(host);
        // ---- Auto Tool Switch: client hint only; the server performs the swap ----
        auto_tool_notice(host);
        // ---- Scaffold / Periodic Place / Periodic Attack / particles ----
        run_autos(host);
        // Hand Restock is performed on the server tick together with Auto Tool.
        // ---- Fast Place ----
        let (on, interval) = {
            let ui = lock(&UI);
            (ui.feat[FAST_PLACE], SPEEDS[ui.speed % SPEEDS.len()])
        };
        let down = on && key_down(host, "key.use");
        let mut click = false;
        {
            let mut ui = lock(&UI);
            if down {
                if ui.fp_hold {
                    // Only a sustained hold is repeated; a quick tap is left to
                    // the vanilla press so it never places twice.
                    ui.fp_acc += 1;
                    if ui.fp_acc >= interval {
                        ui.fp_acc = 0;
                        click = true;
                    }
                } else {
                    ui.fp_hold = true;
                    ui.fp_acc = 0;
                }
            } else {
                ui.fp_hold = false;
                ui.fp_acc = 0;
            }
        }
        if click {
            let _ = host.click_mapping("key.use");
        }
    }

    /// Runs after the client tick, so the Fake Sneak packet is submitted after
    /// the game's own `player_input` of this tick and wins on the server.
    fn client_tick_post(&self, host: &mut dyn ClientHost, _event: &mut ClientTickPostEvent) {
        let (on, sent) = {
            let ui = lock(&UI);
            (ui.feat[FAKE_SNEAK], ui.fs_sent)
        };
        if !host.playing() {
            if sent {
                lock(&UI).fs_sent = false;
            }
            let mut ui = lock(&UI);
            ui.fc_active = false;
            ui.smooth_yaw = 0.0;
            ui.smooth_pitch = 0.0;
            return;
        }
        // ---- View rotation (angle snap, aim lock, smooth residual) after the tick ----
        view_adjust(host);
        // ---- Fake Sneak + Permanent Sneak/Sprint/Swim ----
        let (psneak, psprint, pswim) = {
            let ui = lock(&UI);
            (ui.feat[PERMA_SNEAK], ui.feat[PERMA_SPRINT], ui.feat[PERMA_SWIM])
        };
        let in_water = host
            .local_player()
            .and_then(|p| p.entity().is_in_water(host))
            .unwrap_or(false);
        let want_sprint_map = psprint || (pswim && in_water);
        // Update the held mappings FIRST (release happens before reading the
        // real key flags below), so turning a feature off can never send a
        // stale packet that still carries its sneak/sprint bit.
        let (sneak_owned, sprint_owned, menu_open) = {
            let ui = lock(&UI);
            (ui.sneak_owned, ui.sprint_owned, ui.open)
        };
        let mapping_ok = !menu_open && host.current_screen().is_none();
        let new_sneak_owned =
            sync_owned_mapping(host, "key.sneak", sneak_owned, psneak, mapping_ok);
        let new_sprint_owned =
            sync_owned_mapping(host, "key.sprint", sprint_owned, want_sprint_map, mapping_ok);
        {
            let mut ui = lock(&UI);
            ui.sneak_owned = new_sneak_owned;
            ui.sprint_owned = new_sprint_owned;
        }
        let mut flags = real_flags(host);
        if psneak {
            flags |= SHIFT_BIT;
        }
        if want_sprint_map {
            flags |= 1 << 6;
        }
        let override_on = on || psneak || want_sprint_map;
        if override_on {
            // Sent every tick while on: the game does not know about this
            // packet, so its own input change must be overwritten each tick.
            if send_input(host, flags) {
                lock(&UI).fs_sent = true;
            }
        } else if sent {
            // Turning it off: one honest packet (built AFTER releasing our
            // held mappings) puts the server's shift/sprint back.
            if send_input(host, flags) {
                lock(&UI).fs_sent = false;
            }
        }
        // MiniHUD surface cache (light overlay / biome boundaries) + server snapshot.
        update_mh_cache(host);
        sync_mh_request(host);
    }

    /// Fake Sneak's edge hold. `Player.maybeBackOffFromEdge` asks whether the
    /// player is staying on the ground surface (vanilla: the shift key is
    /// down); answering yes while Fake Sneak is on applies the crouch edge
    /// backoff without crouching, so the player stops at block edges instead
    /// of walking off them. A pure function of the feature flag, so the
    /// client's own prediction and its server-side twin agree.
    fn player_stays_on_ground_surface(
        &self,
        _context: &dyn LoopContext,
        event: &mut PlayerStaysOnGroundSurfaceEvent,
    ) {
        let ui = lock(&UI);
        if ui.feat[FAKE_SNEAK] || ui.feat[SNEAK_1152] {
            event.staying = true;
        }
    }

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        let ServerTickPhase::ServerTickEnd { world_running: true } = event.phase else {
            return;
        };
        let players = host.players().server_players();
        let local = local_flags_mask();
        for p in players {
            let flags = remote_flags(p.uuid()) | local;
            let ridx = if local & (1u128 << REACH_OVERRIDE) != 0 {
                lock(&UI).reach_idx % REACH_PRESETS.len()
            } else {
                remote_reach(p.uuid()) % REACH_PRESETS.len()
            };
            server_auto_tool(host, p, flags);
            server_hand_restock(host, p, flags);
            server_reach(host, p, flags, ridx);
        }
    }

    /// Suppress vanilla's 4-tick held-use repeat while Fast Place runs; the
    /// presses Fast Place queues (`InteractionAttempt::Press`) still go through.
    fn interaction_key_mapping_triggered(
        &self,
        host: &mut dyn ClientHost,
        event: &mut InteractionKeyMappingTriggeredEvent,
    ) -> Flow {
        // Original Tweakeroo free camera: by default the attack/use keys do
        // not reach the player body while the camera is detached.
        {
            let ui = lock(&UI);
            if ui.feat[FREE_CAM] && ui.fc_active {
                return Flow::Cancel;
            }
        }
        let on = lock(&UI).feat[FAST_PLACE];
        if on && event.key == InteractionKey::Use && event.attempt == InteractionAttempt::Held {
            return Flow::Cancel;
        }
        // Mining Restriction (挖掘限制): only a damageable tool may start a break.
        if lock(&UI).feat[MINE_GUARD]
            && event.key == InteractionKey::Attack
            && event.attempt == InteractionAttempt::Press
        {
            let ok = host
                .local_player()
                .and_then(|p| host.living(p.entity()))
                .and_then(|l| l.hand_item(host, Hand::Main))
                .map(|st| is_tool_item(host, st.item()))
                .unwrap_or(false);
            if !ok {
                return Flow::Cancel;
            }
        }
        Flow::Continue
    }

    /// View Zoom (视角缩放): ask the game for a zoom while it is on (the
    /// spyglass's own view still wins); easing in, with turning slowed a bit.
    fn zoom(&self, _host: &dyn ClientHost, _event: &mut ZoomEvent) -> Option<Zoom> {
        let (on, idx) = {
            let ui = lock(&UI);
            (ui.feat[ZOOM], ui.zoom % ZOOM_FACTORS.len())
        };
        if on {
            Some(Zoom {
                factor: ZOOM_FACTORS[idx],
                smooth: true,
                turn: 0.5,
            })
        } else {
            None
        }
    }

    /// Free Camera: mark the first-person camera as detached so the game draws
    /// the player's own model in the world view — the body stays at the spot
    /// while the camera flies around it.
    fn camera_detached(
        &self,
        _host: &dyn ClientHost,
        _event: &mut CameraDetachedEvent,
    ) -> Option<bool> {
        let (free, active) = {
            let ui = lock(&UI);
            (ui.feat[FREE_CAM], ui.fc_active)
        };
        if free && active { Some(true) } else { None }
    }

    /// Free Camera (自由视角): draw from the detached soul-out camera. The player
    /// stays at the original position and is not turned; the camera starts at the
    /// player's eye and moves with the movement keys, with its own look angles.
    fn camera_pose(&self, _host: &dyn ClientHost, event: &mut CameraPoseEvent<'_>) {
        let (on, active, pos, yaw, pitch) = {
            let ui = lock(&UI);
            (ui.feat[FREE_CAM], ui.fc_active, ui.fc_pos, ui.fc_yaw, ui.fc_pitch)
        };
        if !(on && active) {
            return;
        }
        let p: &mut [f64; 3] = event.position;
        p[0] = pos[0];
        p[1] = pos[1];
        p[2] = pos[2];
        event.yaw = yaw;
        event.pitch = pitch;
    }

    /// Shulker Box Preview (潜影盒预览): the "潜影盒内容" header line for a
    /// container item that holds something. The items themselves are drawn as
    /// a 9 x 3 grid by `ShulkerPart` (the tooltip image below this line).
    fn item_tooltip(&self, host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
        let (preview, hide_shulker) = {
            let ui = lock(&UI);
            (ui.feat[SHULKER_PREVIEW], ui.feat[NO_SHULKER_TOOLTIP])
        };
        if hide_shulker {
            let item_id = event.stack.item().id(host);
            if item_id.contains("shulker_box") {
                event.lines.retain(|(line, _)| {
                    !text_has(line, "潜影盒")
                        && !text_has(line, "Shulker")
                        && !text_has(line, "shulker")
                        && !text_has(line, "container.shulkerBox")
                });
            }
        }
        if !preview {
            return;
        }
        if shulker_items(host, event.stack).is_empty() {
            return;
        }
        event.lines.push((Text::literal("潜影盒内容"), u32::MAX));
    }

    /// Put the shulker contents grid (this mod's item tooltip image) after
    /// every text line, so the tooltip reads: name, 潜影盒内容, then the grid.
    fn render_tooltip_gather_components(
        &self,
        _host: &dyn ClientHost,
        event: &mut RenderTooltipGatherComponentsEvent<'_>,
    ) -> Flow {
        if lock(&UI).feat[SHULKER_PREVIEW] {
            let stack = event.stack;
            let own = event.elements.iter().position(|e| match e {
                TooltipElement::Image(img) => {
                    img.size == [SHULKER_W, SHULKER_H]
                        && matches!(&img.source, TooltipImageSource::ItemPart(st) if st.same_item(stack))
                }
                _ => false,
            });
            if let Some(i) = own {
                if i + 1 < event.elements.len() {
                    let el = event.elements.remove(i);
                    event.elements.push(el);
                }
            }
        }
        Flow::Continue
    }

    /// Item Prevention (物品防误用): swallow presses of the drop key and the
    /// off-hand swap key while it is on, so the held item is not thrown or
    /// swapped by accident.
    fn key_mapping_pre(&self, _host: &mut dyn ClientHost, event: &mut KeyMappingPreEvent<'_>) -> Flow {
        if event.pressed
            && lock(&UI).feat[ITEM_GUARD]
            && (event.mapping == "key.drop" || event.mapping == "key.swapOffhand")
        {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn gui_render_post(&self, host: &dyn ClientHost, event: &mut GuiRenderPostEvent<'_>) {
        draw(host, event);
    }

    fn screen_render_post(&self, host: &dyn ClientHost, _event: &mut ScreenRenderPostEvent<'_>) {
        SCREEN_SEEN.store(host.millis(), Ordering::Relaxed);
    }

    fn touch_input(&self, host: &mut dyn ClientHost, event: &mut TouchInputEvent) -> Flow {
        if !host.playing() || screen_up(host) {
            return Flow::Continue;
        }
        if event.cancelled {
            return Flow::Continue;
        }
        let hs = *lock(&HUD_SIZE);
        let point = [event.point[0] * hs[0], event.point[1] * hs[1]];
        match event.phase {
            0 => {
                if press(host, point, true) {
                    Flow::Cancel
                } else {
                    Flow::Continue
                }
            }
            1 => {
                let held = lock(&UI).held;
                if held {
                    drag_to(point, hs);
                }
                if held {
                    Flow::Cancel
                } else {
                    Flow::Continue
                }
            }
            2 => {
                if release(host, true, true) {
                    Flow::Cancel
                } else {
                    Flow::Continue
                }
            }
            _ => {
                if release(host, true, false) {
                    Flow::Cancel
                } else {
                    Flow::Continue
                }
            }
        }
    }

    fn mouse_button_pre(
        &self,
        host: &mut dyn ClientHost,
        event: &mut MouseButtonPreEvent,
    ) -> Flow {
        if event.button != 0 || !host.playing() || screen_up(host) {
            return Flow::Continue;
        }
        let cursor = host.cursor();
        if event.pressed {
            if press(host, cursor, false) {
                Flow::Cancel
            } else {
                Flow::Continue
            }
        } else {
            let hs = *lock(&HUD_SIZE);
            drag_to(cursor, hs);
            if release(host, false, true) {
                Flow::Cancel
            } else {
                Flow::Continue
            }
        }
    }

    /// Fast Break (快速破坏): quadruple the break speed.
    fn player_break_speed(&self, _host: mod_api::HostSide, event: &mut PlayerBreakSpeedEvent) -> Flow {
        if lock(&UI).feat[FAST_BREAK] {
            event.new_speed = event.original_speed * 4.0;
        }
        Flow::Continue
    }

    /// Render hooks: Placement Grid rim, Brightness Override light.
    fn visuals(&self, host: &dyn ClientHost, event: &mut VisualsEvent<'_>) {
        let (grid, bright) = {
            let ui = lock(&UI);
            (ui.feat[1], ui.feat[BRIGHT])
        };
        if grid && event.rims.len() < 8 && event.lights.len() < 8 {
            if let Some(CrosshairTarget::Block { pos, .. }) = host.crosshair_target() {
                event.rims.push(BlockRim::new([pos.x, pos.y, pos.z], 0xFF00FF00, 2.0));
            }
        }
        if bright && event.lights.len() < 8 {
            if let Some(cam) = host.camera() {
                event
                    .lights
                    .push(ColoredLight::new(cam.position, 0xFFFFFF, 28.0, 8.0));
            }
        }
    }

    /// Entity Hitbox (实体碰撞箱): draw a white outline on every entity.
    fn entity_outline(&self, _host: &dyn ClientHost, event: &mut EntityOutlineEvent<'_>) {
        if lock(&UI).feat[ENTITY_HITBOX] {
            *event.outline = Some(0xFFFFFF);
        }
    }

    /// Map Preview (地图预览): show a small rotating minimap top-right.
    fn minimap(&self, _host: &dyn ClientHost, _event: &mut MinimapEvent) -> Option<Minimap> {
        if lock(&UI).feat[MINIMAP_FEAT] {
            Some(Minimap {
                corner: Corner::TopRight,
                size: 96.0,
                blocks_per_pixel: 1.0,
                rotate: false,
                round: false,
            })
        } else {
            None
        }
    }

    /// Placement input: Precise Placement sets the requested facing for this
    /// placement.
    fn placement_input(
        &self,
        host: &mut dyn ClientHost,
        event: &mut mod_api::PlacementInputEvent<'_>,
    ) -> Flow {
        if !placement_rule_allows(host, event) {
            return Flow::Cancel;
        }
        precise_placement(host, event)
    }

    /// Placement target input: Flex Place moves the clicked target block to the
    /// adjacent block at the tapped face edge and moves the hit point with it.
    fn placement_target_input(
        &self,
        host: &mut dyn ClientHost,
        event: &mut mod_api::PlacementTargetInputEvent<'_>,
    ) -> Flow {
        flexible_placement(host, event);
        Flow::Continue
    }

    /// Flex Place (灵活放置): while a block item is held, right-click first
    /// tries the targeted block's own use (chest, door, button...) instead of
    /// placing straight away.
    fn right_click_block(
        &self,
        _host: mod_api::HostSide,
        event: &mut RightClickBlockEvent<'_>,
    ) -> Flow {
        if lock(&UI).feat[FLEX_PLACE] && event.click.stack.is_some() {
            *event.use_block = TriState::True;
        }
        Flow::Continue
    }

    /// No Death Screen (禁用死亡屏幕): cancels opening the death screen.
    fn screen_opening(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenOpeningEvent<'_>,
    ) -> Option<ScreenOpening> {
        let id = event.new.id;
        let (no_death, no_sign, no_portal_close) = {
            let ui = lock(&UI);
            (ui.feat[NO_DEATH], ui.feat[NO_SIGN_GUI], ui.feat[NO_PORTAL_GUI])
        };
        if no_death && id == "death" {
            return Some(ScreenOpening::Cancel);
        }
        if no_sign && id.contains("sign") {
            return Some(ScreenOpening::Cancel);
        }
        // Tweakeroo's disablePortalGuiClosing: while standing inside a nether
        // portal the game closes the open screen by switching to "playing";
        // cancel that switch so the screen stays open.
        if no_portal_close
            && id == "playing"
            && event.current.id != "playing"
            && event.current.menu.is_none()
            && player_in_nether_portal(host)
        {
            return Some(ScreenOpening::Cancel);
        }
        None
    }

    /// Render level stage: Chunk Display grid, plus the Flex Place 5-way overlay.
    fn render_level_stage(
        &self,
        host: &dyn ClientHost,
        event: &mut RenderLevelStageEvent<'_>,
    ) {
        if !matches!(event.stage, RenderLevelStage::AfterLevel) {
            return;
        }
        draw_flex_overlay(host, event);
        draw_minihud_world(host, event);
        if !lock(&UI).feat[CHUNK_SHOW] {
            return;
        }
        let Some(cam) = host.camera() else {
            return;
        };
        let cam_block = [
            cam.position[0].floor() as i32,
            cam.position[1].floor() as i32,
            cam.position[2].floor() as i32,
        ];
        let (min_y, max_y) = host
            .level(host.dimension())
            .and_then(|l| l.height(host))
            .map(|(lo, h)| (lo, lo + h - 1))
            .unwrap_or((-64, 319));
        let mut lines: Vec<WorldLine> = Vec::with_capacity(1024);
        mh_push_chunk_border(&mut lines, cam_block, min_y, max_y);
        let _ = event.draw.lines(&lines);
    }
    /// Disable Axe Stripping / Shovel Pathing.
    fn block_tool_modification(
        &self,
        _host: &dyn mod_api::Host,
        event: &mut BlockToolModificationEvent<'_>,
    ) -> Flow {
        let flags = world_flags();
        let axe = flags & (1u128 << NO_AXE_STRIP) != 0;
        let shovel = flags & (1u128 << NO_SHOVEL_PATH) != 0;
        let blocked = match event.tool.ability {
            ToolAbility::AxeStrip => axe,
            ToolAbility::ShovelFlatten => shovel,
            _ => false,
        };
        if blocked { Flow::Cancel } else { Flow::Continue }
    }

    /// Disable Observer triggering: cancel neighbour notifications from an observer.
    fn neighbor_notify(
        &self,
        level: &dyn LevelHost,
        event: &mut NeighborNotifyEvent,
    ) -> Flow {
        if world_flags() & (1u128 << NO_OBSERVER) != 0
            && level
                .state_block(event.state)
                .is_some_and(|name| name.contains("observer"))
        {
            return Flow::Cancel;
        }
        Flow::Continue
    }

    /// Disable Bat Spawning.
    fn finalize_spawn(
        &self,
        _host: &dyn mod_api::Host,
        event: &mut FinalizeSpawnEvent<'_>,
    ) -> Flow {
        // `spawn_cancelled` stops the mob from being added; returning Cancel here
        // would only skip finalization and let the mob spawn uninitialised.
        if world_flags() & (1u128 << NO_BAT) != 0 && event.kind == "minecraft:bat" {
            event.spawn_cancelled = true;
        }
        Flow::Continue
    }

    /// Sculk Pulse Length.
    fn sculk_pulse_length(
        &self,
        _host: &mut dyn ServerHost,
        _event: &mut SculkPulseLengthEvent<'_>,
    ) -> Option<i32> {
        (world_flags() & (1u128 << SCULK_PULSE_LONG) != 0).then_some(100)
    }

    /// Structure Block Limit.
    fn structure_block_size_limit(
        &self,
        _host: &mut dyn ServerHost,
        _event: &mut StructureBlockSizeLimitEvent,
    ) -> Option<i32> {
        (world_flags() & (1u128 << STRUCT_LIMIT_LARGE) != 0).then_some(127)
    }

    /// Fill / Clone command limit.
    fn command_block_modification_limit(
        &self,
        _host: &mut dyn ServerHost,
        _event: &mut CommandBlockModificationLimitEvent,
    ) -> Option<i32> {
        (world_flags() & (1u128 << FILL_LIMIT_LARGE) != 0).then_some(1_000_000)
    }

    /// Break Restriction / Breaking Grid / Break Replace.
    fn break_block(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::BreakBlockEvent<'_>,
    ) -> Flow {
        let Some(p) = host.acting_player() else {
            return Flow::Continue;
        };
        let uuid = p.uuid();
        let flags = flags_for(uuid);
        let cfg = remote_cfg(uuid);
        if server_break_allowed(host, p, event.pos, flags, cfg) && break_type_allowed(host, p, event.pos, flags) {
            Flow::Continue
        } else {
            Flow::Cancel
        }
    }

    /// Break Replace: place the block back from inventory.
    fn player_destroyed_block(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PlayerDestroyedBlockEvent,
    ) {
        let flags = host
            .acting_player()
            .map(|p| flags_for(p.uuid()))
            .unwrap_or_else(world_flags);
        replace_broken_block(host, event, flags);
    }

    /// Angel Block: mid-air placement from a UseItem (air click) packet.
    fn player_air_right_click(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PlayerAirRightClickEvent<'_>,
    ) {
        try_angel_block(host, event);
    }

    /// Disable Offhand Rendering.
    fn render_hand(
        &self,
        _host: &dyn ClientHost,
        event: &mut RenderHandEvent<'_, '_>,
    ) -> Flow {
        if lock(&UI).feat[NO_OFFHAND] && event.render.hand == Hand::Off {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    /// Disable Item Switch Animation.
    fn should_cause_reequip_animation_in_slot(
        &self,
        _host: &dyn ClientHost,
        event: &mut ShouldCauseReequipAnimationInSlotEvent<'_>,
    ) {
        if lock(&UI).feat[NO_SWITCH_ANIM] {
            event.reequip = false;
        }
    }

    /// Disable Nether Portal Sound.
    fn play_sound(
        &self,
        _context: &dyn LoopContext,
        event: &mut PlaySoundEvent<'_>,
    ) {
        let enabled = lock(&UI).feat[NO_NETHER_PORTAL_SOUND];
        if !enabled {
            return;
        }
        let portal = |s: &mod_api::SoundPlay| {
            let id = s.identifier.to_ascii_lowercase();
            id.contains("portal")
        };
        let is_portal = event.sound.as_ref().is_some_and(portal) || portal(event.original);
        if is_portal {
            *event.sound = None;
        }
    }

    /// Disable Rain Effects.
    fn render_weather(
        &self,
        _host: &mut dyn ClientHost,
        _event: &mut RenderWeatherEvent<'_>,
    ) -> Flow {
        if lock(&UI).feat[NO_RAIN] { Flow::Cancel } else { Flow::Continue }
    }

    fn tick_weather_effects(
        &self,
        _host: &mut dyn ClientHost,
        _event: &mut TickWeatherEffectsEvent<'_>,
    ) -> Flow {
        if lock(&UI).feat[NO_RAIN] { Flow::Cancel } else { Flow::Continue }
    }

    /// Disable Armor Stand / Dead Mob Rendering.
    fn render_living_pre(
        &self,
        _host: &dyn ClientHost,
        event: &mut RenderLivingPreEvent<'_>,
    ) -> Flow {
        let (no_stand, no_dead) = {
            let ui = lock(&UI);
            (ui.feat[NO_ARMOR_STAND], ui.feat[NO_DEAD_RENDER])
        };
        if (no_stand && event.entity.kind == "minecraft:armor_stand")
            || (no_dead && event.entity.death_time > 0)
        {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    /// Disable Dead Mob Targeting.
    fn client_attack_target(
        &self,
        host: &mut dyn ClientHost,
        event: &mut ClientAttackTargetEvent<'_>,
    ) -> Flow {
        let filter = lock(&UI).feat[NO_DEAD_TARGET];
        if filter && !event.targets.is_empty() {
            event.targets.retain(|t| t.is_alive(host).unwrap_or(true));
        }
        Flow::Continue
    }

    /// Disable Scoreboard / Status Effect HUD layers.
    fn gui_layer_pre(
        &self,
        _host: &dyn ClientHost,
        event: &mut GuiLayerPreEvent<'_>,
    ) -> Flow {
        let ui = lock(&UI);
        if (ui.feat[NO_SCOREBOARD] && event.layer.contains("scoreboard"))
            || (ui.feat[NO_EFFECT_HUD] && event.layer.contains("effect"))
        {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    /// Disable Boss Bar.
    fn customize_boss_event_progress(
        &self,
        _host: &dyn ClientHost,
        _event: &mut CustomizeBossEventProgressEvent<'_>,
    ) -> Flow {
        if lock(&UI).feat[NO_BOSS_BAR] { Flow::Cancel } else { Flow::Continue }
    }

    /// Disable Fire Overlay (the first-person fire sprite over the lower view).
    fn extract_block_screen_effect(
        &self,
        _host: &dyn ClientHost,
        event: &mut ExtractBlockScreenEffectEvent,
    ) -> Flow {
        if lock(&UI).feat[NO_FIRE_OVERLAY] && matches!(event.effect, BlockScreenEffect::Fire) {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    /// Hotbar Scrolling: mouse wheel cycles the hotbar.
    fn mouse_scrolling(
        &self,
        host: &mut dyn ClientHost,
        event: &mut MouseScrollingEvent,
    ) -> Flow {
        if !lock(&UI).feat[HOTBAR_SCROLL] {
            return Flow::Continue;
        }
        let dy = event.accumulated[1];
        if dy == 0 {
            return Flow::Continue;
        }
        let Some(cur) = host.local_selected_slot() else {
            return Flow::Continue;
        };
        let next = if dy > 0 { (cur + 8) % 9 } else { (cur + 1) % 9 };
        let _ = host.select_hotbar_slot(next);
        Flow::Cancel
    }

    /// 相机 HUD 遮罩过滤：暗角 / 南瓜头 / 传送门 / 反胃（NCLR V2.2.0 新接口）。
    fn camera_overlay_filter(
        &self,
        _host: &dyn ClientHost,
        event: &mut CameraOverlayFilterEvent<'_>,
    ) -> Flow {
        let block = {
            let ui = lock(&UI);
            match event.kind {
                CameraOverlayKind::Vignette => ui.feat[NO_VIGNETTE],
                CameraOverlayKind::Equipment => {
                    ui.feat[NO_PUMPKIN]
                        && event.texture.to_ascii_lowercase().contains("pumpkin")
                }
                CameraOverlayKind::Portal => ui.feat[NO_PORTAL_OVERLAY],
                CameraOverlayKind::Nausea => ui.feat[NO_NAUSEA_OVERLAY],
                _ => false,
            }
        };
        if block { Flow::Cancel } else { Flow::Continue }
    }

    /// 禁用视角摇晃：只取消行走 view bobbing，不影响受击倾斜/自由视角。
    fn view_bobbing(&self, _host: &dyn ClientHost, event: &mut ViewBobbingEvent) {
        if lock(&UI).feat[NO_VIEW_BOB] {
            event.bob_view = false;
            event.strength = 0.0;
        }
    }

    /// 禁用原版圆形实体阴影（不影响光影包 shadow map）。
    fn entity_shadows(&self, _host: &dyn ClientHost, _event: &mut EntityShadowsEvent) -> Flow {
        if lock(&UI).feat[NO_ENTITY_SHADOW] { Flow::Cancel } else { Flow::Continue }
    }

    /// 实体渲染过滤：禁用实体渲染（保留玩家）/ 强制渲染隐身实体。
    fn entity_render_filter(
        &self,
        _host: &dyn ClientHost,
        event: &mut EntityRenderFilterEvent<'_>,
    ) -> Option<EntityRenderAction> {
        let (no_entity, render_inv) = {
            let ui = lock(&UI);
            (ui.feat[NO_ENTITY_RENDER], ui.feat[RENDER_INVISIBLE])
        };
        if no_entity && event.kind != "minecraft:player" {
            return Some(EntityRenderAction::Skip);
        }
        if render_inv {
            return Some(EntityRenderAction::Render);
        }
        None
    }

    /// 方块实体渲染过滤：整体禁用 / 刷怪笼展示生物 / 信标光束。
    fn block_entity_render_filter(
        &self,
        _host: &dyn ClientHost,
        event: &mut BlockEntityRenderFilterEvent<'_>,
    ) -> Flow {
        let (no_be, no_spawner, no_beacon) = {
            let ui = lock(&UI);
            (
                ui.feat[NO_BLOCK_ENTITY],
                ui.feat[NO_SPAWNER_MOB],
                ui.feat[NO_BEACON_BEAM],
            )
        };
        let block = no_be
            || (no_spawner && matches!(event.part, BlockEntityRenderPart::SpawnerEntity))
            || (no_beacon && matches!(event.part, BlockEntityRenderPart::BeaconBeam));
        if block { Flow::Cancel } else { Flow::Continue }
    }

    /// 禁用客户端实体刻（保留玩家实体）。
    fn client_entity_tick_filter(
        &self,
        _host: &dyn ClientHost,
        event: &mut ClientEntityTickFilterEvent<'_>,
    ) -> Flow {
        if lock(&UI).feat[NO_CLIENT_ENTITY_TICK] && event.kind != "minecraft:player" {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    /// 禁用客户端方块实体刻（箱子/钟等客户端动画与 tick）。
    fn client_block_entity_tick_filter(
        &self,
        _host: &dyn ClientHost,
        _event: &mut ClientBlockEntityTickFilterEvent<'_>,
    ) -> Flow {
        if lock(&UI).feat[NO_CLIENT_BE_TICK] { Flow::Cancel } else { Flow::Continue }
    }

    /// 禁用区块地形渲染（区块仍加载与模拟）。
    fn chunk_render_filter(
        &self,
        _host: &dyn ClientHost,
        _event: &mut ChunkRenderFilterEvent,
    ) -> Flow {
        if lock(&UI).feat[NO_CHUNK_RENDER] { Flow::Cancel } else { Flow::Continue }
    }

    /// 禁用世界边界墙与暗角。
    fn world_border_render(
        &self,
        _host: &dyn ClientHost,
        _event: &mut WorldBorderRenderEvent,
    ) -> Flow {
        if lock(&UI).feat[NO_WORLD_BORDER] { Flow::Cancel } else { Flow::Continue }
    }

    /// 自定义聊天行背景颜色/不透明度。
    fn chat_background_color(
        &self,
        _host: &dyn ClientHost,
        event: &mut ChatBackgroundColorEvent,
    ) {
        const STYLES: [(bool, u32, f64); 5] = [
            (false, 0x00_00_00, 0.0),
            (true, 0x00_00_00, 0.75),
            (true, 0x0B_12_20, 0.75),
            (true, 0x1A_10_28, 0.70),
            (true, 0x00_00_00, 0.35),
        ];
        let idx = lock(&UI).chat_bg % STYLES.len();
        let (custom, color, opacity) = STYLES[idx];
        if custom {
            event.custom_color = true;
            event.color = color;
            event.opacity = opacity;
        }
    }

    /// 聊天记录跨重启持久化（内建常开，NCLR V2.2.0 chat_history_persistence）。
    fn chat_history_persistence(
        &self,
        _host: &dyn ClientHost,
        event: &mut ChatHistoryPersistenceEvent,
    ) {
        event.persist = true;
    }

    /// 禁用创造物品栏/搜索中的虫蚀方块。
    fn remove_creative_mode_tab_contents(
        &self,
        host: &mut dyn ClientHost,
        event: &mut RemoveCreativeModeTabContentsEvent<'_>,
    ) {
        if !lock(&UI).feat[NO_INFESTED_TAB] {
            return;
        }
        const INFESTED: [&str; 7] = [
            "minecraft:infested_stone",
            "minecraft:infested_cobblestone",
            "minecraft:infested_stone_bricks",
            "minecraft:infested_mossy_stone_bricks",
            "minecraft:infested_cracked_stone_bricks",
            "minecraft:infested_chiseled_stone_bricks",
            "minecraft:infested_deepslate",
        ];
        for id in INFESTED {
            if let Ok(ident) = Identifier::parse(id)
                && let Some(key) = host.item_key(&ident)
            {
                event.remove.push(ItemStack::of(key));
            }
        }
    }

    /// 注册原版 Tweakeroo 的两个自定义超平坦预设：白玻璃世界 / 玻璃世界。
    fn register_flat_presets(
        &self,
        _context: &RegistrationContext,
        event: &mut RegisterFlatPresetsEvent<'_>,
    ) {
        event.presets.push(FlatWorldPreset {
            id: "tweakeroo:white_glass_flat".to_owned(),
            display: "minecraft:white_stained_glass".to_owned(),
            biome: "minecraft:plains".to_owned(),
            features: false,
            lakes: false,
            layers: vec![FlatLayer::new("minecraft:white_stained_glass", 1)],
            structure_sets: Vec::new(),
        });
        event.presets.push(FlatWorldPreset {
            id: "tweakeroo:glass_flat".to_owned(),
            display: "minecraft:glass".to_owned(),
            biome: "minecraft:plains".to_owned(),
            features: false,
            lakes: false,
            layers: vec![FlatLayer::new("minecraft:glass", 1)],
            structure_sets: Vec::new(),
        });
    }

    /// 禁用背包界面的药水效果面板。
    fn screen_render_inventory_mob_effects(
        &self,
        _host: &dyn ClientHost,
        _event: &mut ScreenRenderInventoryMobEffectsEvent<'_>,
    ) -> Flow {
        if lock(&UI).feat[NO_INV_EFFECTS] { Flow::Cancel } else { Flow::Continue }
    }

    /// 玩家列表常显。
    fn tab_list_visibility(
        &self,
        _host: &dyn ClientHost,
        event: &mut TabListVisibilityEvent,
    ) {
        if lock(&UI).feat[TAB_LIST_ALWAYS] {
            event.visible = event.hud_shown;
        }
    }

}
