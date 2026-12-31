# 简体中文（zh-Hans）术语表与风格规范

Game folder: `simp_chinese`. Names in `code` are keys: upper-case, `concept_*` and similar ones are the game's, dotted ones are the app's.
One translation per term and sense. If a term is missing here, look it up in the game before inventing one.

## 1. 风格

**人称.** Use 你, never 您. The game's body text uses 你 about 13 times as often as 您. Drop the pronoun wherever the sentence stands without it: "Discard unsaved changes?" → 放弃未保存的更改？ Your empire / your playset → 你的帝国 / 你的播放集. "Galaxy Forge can't…" → Galaxy Forge无法…；no 我们.

**语气.** Plain written Chinese, short sentences, as in a desktop program. No 请 except where the player must do something to go on. No exclamation marks, no 哦/啦/吧. Avoid 进行, 对于…来说, 被 and strings of 的 when a verb does the job.

**按钮和菜单.** Verb first, no 了/已, no full stop: 打开…, 添加行星, 切断航道. Headings and field labels are nouns: 超空间航道, 轨道半径. States are 已…/未…: 已固定, 未保存的更改.

**空格（已按游戏界面定案）.** No space between Chinese and Latin letters, digits or placeholders.

- Evidence in the installed 4.6.2 text: Chinese next to `$VAR$`/`[Scope]` is tight about 43,000 times and spaced about 1,000. Chinese next to digits is tight about 4,500 times and spaced about 225, and about 150 of those are numbered labels in portrait and name lists, such as 大型鸟类 01. Next to Latin words it is 514 to 120, and most of the spaced ones are Roman-numeral tiers (发电站 II). The tooltip glossary (`concepts`) has no spaced digits or variables at all.
- Right: 在Steam上购买, 3跳内, 已选择{systems}, 需要Stellaris 4存档. Wrong: 在 Steam 上购买, 3 跳.
- Keep spaces that are inside an English name (Galaxy Forge, Paint a Galaxy, Stellaris 4.5) and around the interface's own separators: `·`, `—`, `→`, `<->`, `/`, `×`.
- Keep one space before `#` in ids, none after the number: 行星 #99及其2颗卫星, {name} #{id}.
- English puts a space between two sentences or before a placeholder holding a sentence; Chinese does not: `{placed} This is…` → {placed}这是…. `validation.recompute` starts with a space; drop it.

**标点.** Full-width ，。：；？！（）、in Chinese text, also when the bracket holds only Latin or digits: 关闭（{key}）. `core.list.comma` → {list}、{item}; `core.list.and` → {list}和{item}; `core.list.semicolon` → {list}；{item}. Half-width stays in coordinates ({x}, {y} → ({x}, {y})), versions, code and file names.

- 引号: “ ” and ‘ ’ inside them. Never 「」 (the game has none). Use them only where the English has quotes or names a button, menu item or option in running text: 按“整理区域…”. Don't quote {placeholders} otherwise.
- 书名号《》: not used for mods or the game.
- 省略号: one … on commands that open something and on search boxes (打开…, 搜索…). Two …… for work in progress, as in the game's 载入中…… (`ADDITIONAL_CONTENT_LOADING`): 正在读取行星……
- 破折号: —— in a sentence, but prefer a comma or colon. Keep a single `—` where the message is just "name — kind".
- 范围: digits keep the en dash (等级1–2); {min} to {max} → {min}到{max}.
- 句末: 。 wherever the English has a full stop, nothing where it has none. Tooltips without one stay without.

**数字和单位.** Half-width digits. % and ° follow directly: {percent}%, {angle}°. KB/MB keep the space: {size} KB. Multiplication ×. Write 一/两 only in fixed text (两个恒星系); {n} is always a digit.

**大小写.** Latin words keep their own capitals: Steam, DLC, Esc, PaG. Title case has no equivalent; never add emphasis for it.

**长度.** Buttons and menu rows: 2–6 characters, at most 10. Tool names 2–4. Tooltips and hints: one or two sentences, under 40 characters each. Use the short forms in section 3 (航道, 恒星系) in narrow places; never shorten 恒星系 to 星系 or 系统.

## 2. 占位符与语法

**复数.** Chinese uses only `other`. The form must also read right for 1, and must keep `{n}` even where the English `one` drops it:

```json
"prepare.ordinary_systems.keep": { "text": { "other": "这{n}个恒星系保留现有的行星。" }, "from": "…" }
```

`overlays.…one: "the star"` → {n}颗恒星; `one: "One per galaxy…"` → 每个星系最多{n}个…. The existing tool (`scripts/l10n.sh apply`) writes the outer shape; don't type fingerprints by hand.
Ordinals keep `"type": "ordinal"` with `other` only: {bounds}颗同类行星中的第{n}颗.

**操作记录（ops.\*）.** These lines are the undo history, and they are also embedded in others (撤销：{edit}, {edit}；{clause}). So: bare verb, no 已, no 了, no full stop. Prefer verb + object; use 将… when the object has a destination.

| English                                                                           | 译文                                        | Shows as                                |
| --------------------------------------------------------------------------------- | ------------------------------------------- | --------------------------------------- |
| `ops.renamed` Renamed {old} to {new}                                              | 将{old}重命名为{new}                        | 将Ferragon #489重命名为Kel              |
| `ops.deleted` + `ops.and_its_moons` Deleted {what}; {subject} and its {n} moons   | 删除{what}；{subject}及其{n}颗卫星          | 删除行星 #99及其2颗卫星                 |
| `status.remove.many_with_lanes` Delete {systems} and their {lanes}?               | 删除{systems}及其{lanes}？                  | 删除6个恒星系及其12条航道？             |
| `ops.moved_planet_to_system` Moved {planet} from {from} to {to}, at orbit {orbit} | 将{planet}从{from}移至{to}，轨道半径{orbit} | 将行星 #99从太阳移至南门二，轨道半径120 |
| `ops.added_lane` Added lane {a} <-> {b} (length {length})                         | 添加航道{a} <-> {b}（长度{length}）         | 添加航道太阳 <-> 南门二（长度31）       |
| `chrome.edit.undo_named` Undo {edit}                                              | 撤销：{edit}                                | 撤销：将Ferragon #489重命名为Kel        |

**拼接句.** `{edit}` is a whole sentence and may end in anything, so never hang 的, 及其 or a bare noun on it. Start the added part with a comma and its own verb:

- {edit} and {lanes} → {edit}，含{lanes} · {edit}, with {what} → {edit}，连同{what} · {edit} for {n} days → {edit}，持续{n}天
- {edit} and made it {class} → {edit}，并将其类型改为{class} · {edit} in {place} → {edit}（{place}） · {edit}; {clause} → {edit}；{clause}
- `{subject}` is a noun and sits in the middle of a sentence: {subject}及其空间站; `ops.with_stations` "{subject}, with {n} stations," → {subject}（连同{n}座空间站）, without the trailing comma.

**冠词.** `ops.article.a`/`an` → {noun}. Pairs that differ only in a/an (`line_modifier_a`/`_an`, `becomes_a`/`becomes_an`) get the same text. `shapes.noun.*` are bare nouns: a ring → 圆环; "Placed {shape} of {systems}" → 放置{shape}，共{systems}. `errors.what.*` likewise.

**所有格.** {name}'s zone → {name}的区域. {kind} {id} → {kind}{id}; {kind} #{id} → {kind} #{id}.

**错误短语（errors.doing / action）.** "adding a habitat", "add a habitat" → 添加居住站, so that {kind}不支持{op} and 需要先载入游戏数据才能{action} both work.

**counts.\*.** Number + measure word + noun, nothing else, no 共:

个: 恒星系 system · 新增恒星系 added_system · 锚定恒星系 anchor_system · 天体 body · 地块障碍 blocker · 殖民地 colony · 连通区域 component · 孤岛 island · 副本 copy · 计数器 counter · 区划 district · 效果 effect · 帝国 empire · 标记 flag · 文件夹 folder · 星系 galaxy · 星门 gateway · 文件头键 header_key · 内部类别 internal_class · 类别 class · 问题 issue · 种类 kind · L-星门 l_gate · 航道长度 lane_length · 巨型结构 megastructure · 模组 mod · 修正 modifier · 所有者 owner · 行星特征 planet_feature · 人口 pop · 人口组 pop_group · 前超光速国家 pre_ftl_country · 存档 save · 搜索 search · 出生位 seat · 阶段 stage · 恒星类别 star_class · 虫洞端口 wormhole_mouth · 区域 zone · 区段 section (受损区段 damaged_, 完工区段 finished_, 框架区段 frame_, 废弃区段 ruined_)
条: 航道 lane · 保留的航道 kept_lane · 小行星带 belt · 线索 clue · 虚境隧道 shroud_tunnel ｜ 颗: 行星 planet · 卫星 moon · 小行星 asteroid (恒星 likewise) ｜ 座: 恒星基地 starbase · 空间站 station · 驿站 waystation · 建筑 building ｜ 支: 舰队 fleet · 陆军 army ｜ 处: 资源贮藏 deposit (考古遗址, 异常现象 likewise) ｜ 种: 资源 resource · 类型 type ｜ 片: 星云 nebula ｜ 对: 虫洞 wormhole_pair → {n}对虫洞 ｜ 艘: 舰船 ｜ {n}天 day · {n}跳 jump · {n}行 line and row

## 3. 术语

### 游戏事物

| English                                             | 译文                                                       | 备注                                                                                                         |
| --------------------------------------------------- | ---------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------ |
| system                                              | 恒星系                                                     | `concept_system`. Old event text also says 星系; don't                                                       |
| galaxy                                              | 星系                                                       | `GALAXY_SETTINGS`. Not 银河. Galaxy and system differ only by 恒, so always write 恒星系 in full             |
| galaxy map / system view                            | 星系地图 / 恒星系地图                                      | `LEAVE_GALAXY` Open System View = 打开恒星系地图, `concept_system_map`                                       |
| star / main star                                    | 恒星 / 主恒星                                              | `concept_star`                                                                                               |
| star class                                          | 恒星类别                                                   | `PLANETVIEW_STAR_CLASS`. What the system is filed under (sc_…)                                               |
| star type                                           | 恒星类型                                                   | the class of one star body (pc_…). Keep apart from 恒星类别                                                  |
| planet class, Class field                           | 行星类型 / 类型                                            | `PLANETVIEW_PLANET_CLASS`                                                                                    |
| planet / moon / asteroid                            | 行星 / 卫星 / 小行星                                       | `concept_planet`, `MOON`, `ASTEROID`. 星球 only inside the game's own names                                  |
| body                                                | 天体                                                       | a star, planet, moon or asteroid. Never 身体                                                                 |
| asteroid belt, belt                                 | 小行星带                                                   | `asteroid_belt`                                                                                              |
| ring (on a planet)                                  | 行星环                                                     | the highlight ring is 圆圈                                                                                   |
| orbit (noun) / orbit (number)                       | 轨道 / 轨道半径                                            | see traps                                                                                                    |
| orbit line / inner radius                           | 轨道线 / 内半径                                            |                                                                                                              |
| binary / trinary / companion                        | 双星 / 三合星 / 伴星                                       |                                                                                                              |
| hyperlane                                           | 超空间航道                                                 | `concept_hyperlane`. Not 航路                                                                                |
| lane                                                | 航道                                                       | the short form of the same thing                                                                             |
| bridge lane                                         | 桥接航道                                                   |                                                                                                              |
| hyperlane density                                   | 超空间航道密度                                             | the game writes 航路 in `NUM_HYPERLANES`; we keep 航道                                                       |
| bypass                                              | 旁道                                                       | `any_bypass_trigger`, `effect_random_bypass`                                                                 |
| wormhole / natural wormhole                         | 虫洞 / 天然虫洞                                            | `concept_wormhole`, `NATURAL_WORMHOLE_GALACTIC`                                                              |
| wormhole pair / mouth                               | 虫洞对 / 虫洞端口                                          | `concept_wormhole_pairs`                                                                                     |
| gateway                                             | 星门                                                       | `concept_gateway`. 废弃星门 in `NUM_GATEWAYS`                                                                |
| hyper relay                                         | 超空间中继器                                               | `hyper_relay`                                                                                                |
| L-Gate / L-Cluster                                  | L-星门 / L-星团                                            | `concept_l_gate`, `l_cluster_chain_title`; with the hyphen                                                   |
| L-Gate outcome                                      | L-星门结局                                                 | 灰蛊风暴 Gray Tempest, L-星龙 L-Drakes, 德萨努协和国 Dessanu Consonance                                      |
| shroud tunnel                                       | 虚境隧道                                                   | `SHROUD_TUNNEL_GALACTIC`                                                                                     |
| wayline / waystation                                | 驿道 / 驿站                                                | `OUTLINER_WAYSTATION_NETWORKS`, `OUTLINER_WAYSTATIONS`                                                       |
| starbase / outpost                                  | 恒星基地 / 哨站                                            | `shipclass_starbase`, `starbase_outpost`                                                                     |
| station (orbital, mining, research)                 | 空间站、开采站、研究站                                     | `STATION`, `mining_station`                                                                                  |
| shipyard, module, building                          | 船坞、模块、建筑                                           | `STARBASE_SHIPYARD_TAB`, `BUILDING`                                                                          |
| megastructure / stage                               | 巨型结构 / 阶段                                            | `MEGASTRUCTURE`; "Stage 2" → 阶段2, `STAGE_TITLE`                                                            |
| build chain                                         | 建造链                                                     | event chain is 事件链, `concept_event_chain`                                                                 |
| ring world / segment, section                       | 环形世界 / 区段                                            | `col_ring_mix`, `ring_world_ruined`                                                                          |
| ring world quadrant / frame                         | 象限 / 框架                                                | `galactic_crucible_0`                                                                                        |
| ruined / derelict / destroyed / damaged / restored  | 废弃的 / 遗弃的 / 被毁的 / 受损的 / 已修复的               | `dyson_sphere_ruined` = 废弃的戴森球                                                                         |
| habitat                                             | 居住站                                                     | `concept_habitat`. Not 栖息地                                                                                |
| orbital / major orbital                             | 轨道站 / 大型轨道站                                        | `habitat_major_orbital`                                                                                      |
| orbital ring                                        | 星环基地                                                   | `orbital_ring`                                                                                               |
| ambient object                                      | 环境物体                                                   | debris, wrecks and other scenery                                                                             |
| deposit                                             | 资源贮藏                                                   | `NUM_DEPOSITS_TRIGGER`, `concept_habitat_desc`. Not 存款 or 沉积                                             |
| blocker                                             | 地块障碍                                                   | `concept_blocker`; clear one → 清理                                                                          |
| planet feature                                      | 行星特征                                                   | `DEPOSITS_TITLE`, `concept_blocker_desc`                                                                     |
| modifier / timed modifier                           | 修正 / 限时修正                                            | `concept_modifier`. Not 修饰                                                                                 |
| district / zone (planet)                            | 区划 / 区划特化                                            | `DISTRICT`, `planet_zone`                                                                                    |
| terraforming, candidate                             | 环境改造、环境改造候选                                     | `terraforming_candidate`. Not 地球化                                                                         |
| habitable / uninhabitable                           | 宜居 / 不宜居                                              | `concept_habitable_worlds` = 宜居星球                                                                        |
| guaranteed habitable worlds                         | 确保宜居星球                                               | `FE_GUARANTEED_COLONIES`                                                                                     |
| size (planet)                                       | 规模                                                       | `concept_planet_size`. Other sizes are 大小                                                                  |
| anomaly / level                                     | 异常现象 / 等级                                            | `concept_anomaly`                                                                                            |
| archaeological site, dig site                       | 考古遗址                                                   | `ARCHAEOLOGICAL_SITE`; both English words                                                                    |
| excavating / clue / survey                          | 发掘 / 线索 / 调查                                         | `ARC_CLUES`, `SURVEYED` = 已调查                                                                             |
| nebula / turbulent / calm                           | 星云 / 湍流 / 平静                                         | `turbulent_nebula` = 湍流星云                                                                                |
| storm                                               | 风暴                                                       | 宇宙风暴 for cosmic storm                                                                                    |
| empire / country                                    | 帝国 / 国家                                                | country only where the app means the save's country entry                                                    |
| AI empire, advanced start                           | 电脑帝国、高级电脑帝国                                     | `NUM_EMPIRES`, `NUM_ADVANCED_EMPIRES`. Not AI帝国                                                            |
| fallen / awakened empire                            | 失落帝国 / 觉醒帝国                                        | `concept_fallen_empire`, `COUNTRY_AWAKENED_FALLEN_EMPIRE`. Not 堕落帝国                                      |
| fallen empire kinds                                 | 唯物主义、唯心主义、排外主义、亲外主义、机械智能、蜂巢思维 | `ethic_*`, `machine_intelligence`, `hive_mind`                                                               |
| marauder / clan / home                              | 掠夺者 / 氏族 / 氏族母星系                                 | `gov_marauder_clans` = 掠夺者氏族                                                                            |
| nomad empire / caravaneers                          | 游牧帝国 / 行商                                            | `NUM_NOMAD_EMPIRES`, `caravaneers`                                                                           |
| pre-FTL (civilization), primitives                  | 前超光速（文明）                                           | `PRIMITIVES`. Both English words; not 原始文明                                                               |
| enclave                                             | 太空城邦                                                   | `sm_enclave_cat`; kinds: 商人, 艺术家, 策展人, 虚境行者, 打捞者 + 城邦                                       |
| leviathan / guardian                                | 利维坦 / 守护者                                            | `star_journal_progress_mighty_beasts`; the place is 利维坦巢穴                                               |
| holy world / Horizon Signal                         | 圣地 / 视界信号                                            | `holy_planet`, akx.9000.name                                                                                 |
| Contingency hub                                     | 肃正协议净化中心                                           | `CRISIS_TYPE_CONTINGENCY`, `NAME_Sterilization_Hub_1`                                                        |
| Cutholoid, Voidworm, Kaleidoscope                   | 岩居兽、虚空虫、万华镜                                     | `cutholoids_hatchling`, `situation_kaleidoscope`                                                             |
| precursor / region                                  | 先驱者 / 先驱者区域                                        | `precursors`                                                                                                 |
| capital / home planet / home system                 | 首都 / 母星 / 母星系                                       | `CAPITAL`, `TRIGGER_HOME_PLANET`; 母星系 is the one fixed word without 恒                                    |
| colony / pops / pop group                           | 殖民地 / 人口 / 人口组                                     | `COLONY`, `concept_pops`, `POP_GROUP_DETAILS_TITLE`                                                          |
| colony designation                                  | 殖民地规划                                                 | `COLONY_DESIGNATION`                                                                                         |
| sector / border / territory                         | 星域 / 边境 / 领土                                         | `concept_sector`                                                                                             |
| claim / owner / controller                          | 宣称 / 所有者 / 控制方                                     | `concept_claim`, `TRIGGER_CONTROLLER`; unowned → 无主                                                        |
| species / trait / origin                            | 物种 / 特质 / 起源                                         | `SPECIES`, `TRAIT_TITLE`, `ORIGIN`                                                                           |
| fleet / ship / army / defence army                  | 舰队 / 舰船 / 陆军 / 防御部队                              | `concept_fleet`, `concept_army`, `defense_army`                                                              |
| science, construction, colony, transport ship       | 科研船、工程船、殖民船、运输舰                             | `shipclass_*`, `transport`                                                                                   |
| military power / hull                               | 战斗力 / 船体                                              | `MILITARY_POWER_TIP`, `HULL`                                                                                 |
| **flag** (emblem)                                   | 旗帜                                                       | parts: 徽记 emblem, 背景 background, 主色 / 次色 primary / secondary; map colours 地图颜色                   |
| **flag** (script)                                   | 标记                                                       | star flag 恒星系标记, planet flag 行星标记, global flag 全局标记. First mention in a help text: 标记（flag） |
| flag brush                                          | 标记笔刷                                                   | paints script flags, not emblems                                                                             |
| difficulty, crisis strength                         | 难度、危机强度                                             | `FE_CRISES`; scaling difficulty 递增难度                                                                     |
| mid-game / end-game / victory year                  | 中期 / 末期 / 胜利年份                                     | `FE_MID_GAME`, `FE_END_GAME`, `FE_VICTORY`                                                                   |
| galaxy shape / size                                 | 星系形状 / 星系尺寸                                        | `GALAXY_SHAPE`, `GALAXY_SIZE`; 袖珍、小型、中型、大型、巨型                                                  |
| Elliptical, Spiral, Ring, Spoked                    | 椭圆型、旋涡型、圆环型、辐条型                             | `elliptical`, `spiral`, `ring`, `spoked`                                                                     |
| Sol / UNE / Commonwealth of Man                     | 太阳系 / 地球联合国 / 人类联邦                             | `EMPIRE_DESIGN_humans1`, `…humans2`. `NAME_Sol` is 太阳 and comes from the game data                         |
| Lost Colony, Broken Shackles, Deneb, Alpha Centauri | 失落行星、粉碎的枷锁、天津四、南门二                       | `origin_lost_colony`, `origin_broken_shackles`, `NAME_Alpha_Centauri`                                        |
| Ironman                                             | 铁人模式                                                   | `FE_IRONMAN`                                                                                                 |
| mod / DLC / playset                                 | 模组 / DLC / 播放集                                        | `MATCHMAKING_SERVER_MOD`, `DLC_START`; 播放集 is the Paradox launcher's word                                 |
| Steam Workshop / Steam Cloud                        | Steam创意工坊 / Steam云                                    | `AUTOSAVE_TO_CLOUD_NOCLOUD`                                                                                  |
| save (noun) / save (verb)                           | 存档 / 保存                                                | `SAVE`; autosave 自动存档                                                                                    |
| scenario / static galaxy scenario                   | 场景 / 静态星系场景                                        | `CDV_SCENARIO`                                                                                               |
| new game / campaign                                 | 新游戏 / 战役                                              | 一局游戏 for "a game"                                                                                        |
| day one                                             | 第一天                                                     | "at game start" is 游戏开始时                                                                                |
| leader / leader class                               | 领袖 / 领袖类别                                            |                                                                                                              |
| hire / dismiss (leader)                             | 雇佣 / 解雇                                                | Dismiss on a notice → 关闭                                                                                   |
| ruler / heir / envoy                                | 统治者 / 继承人 / 特使                                     |                                                                                                              |
| paragon                                             | 英杰                                                       |                                                                                                              |
| veteran / destiny / negative trait                  | 老练特质 / 命定特质 / 负面特质                             | veteran class → 老练类别                                                                                     |
| civic / ethic / authority                           | 国民理念 / 思潮 / 权力制度                                 |                                                                                                              |
| council seat / reform                               | 内阁席位 / 改革                                            |                                                                                                              |
| gestalt / hive mind / machine intelligence          | 格式塔 / 蜂巢思维 / 机械智能                               | Wilderness → 生体荒野, individualist machine → 个体机械                                                      |
| corporate / Megacorp                                | 企业政府 / 寰宇企业                                        |                                                                                                              |
| Galactic Community / first contact / spy network    | 星海共同体 / 第一次接触 / 间谍网                           |                                                                                                              |
| founder species / subspecies / pre-sapient          | 创始物种 / 亚种 / 未开智物种                               |                                                                                                              |
| climate preference / habitability                   | 气候偏好 / 宜居性                                          |                                                                                                              |
| tomb world                                          | 死寂星球                                                   |                                                                                                              |
| pre-FTL age                                         | 时代                                                       | 前超光速文明的时代                                                                                           |
| survey / unsurvey / reveal                          | 调查 / 撤回调查 / 揭示                                     |                                                                                                              |
| landscape / look                                    | 地貌 / 外观                                                |                                                                                                              |
| astral rift / brown dwarf                           | 星界裂隙 / 褐矮星                                          |                                                                                                              |
| Gray / Seralune                                     | 小灰 / 塞拉伦涅                                            |                                                                                                              |
| stability / devastation                             | 稳定度 / 荒废度                                            |                                                                                                              |
| stored resources                                    | 库存资源                                                   |                                                                                                              |
| cosmic storm                                        | 宇宙风暴                                                   | early, mid, end → 前期、中期、末期                                                                           |
| faction / job / situation / resolution              | 派系 / 岗位 / 局势 / 议案                                  |                                                                                                              |
| espionage asset / operation                         | 线人 / 谍报行动                                            |                                                                                                              |
| Shroud Patron / psionic aura / empire focus         | 虚境超主 / 灵能光环 / 帝国焦点                             |                                                                                                              |

### 模组与脚本用语

| English                                  | 译文                         | 备注                                                                                         |
| ---------------------------------------- | ---------------------------- | -------------------------------------------------------------------------------------------- |
| initializer                              | 初始化器                     | Chinese modders' own word for `solar_system_initializers`. Home initializer → 母星系初始化器 |
| script / scripted effect / on action     | 脚本 / 脚本效果 / on_action  | keep `on_action` as a key name                                                               |
| event / event target / condition         | 事件 / 事件目标 / 条件       |                                                                                              |
| key / value / header / block / statement | 键 / 值 / 文件头 / 块 / 语句 | a keyboard key is 按键                                                                       |
| definition / localisation                | 定义 / 本地化文本            |                                                                                              |
| spawn (thing appears)                    | 生成                         | the game's settings tooltips use it                                                          |
| spawn (an empire starts)                 | 出生                         | spawn point 出生点, spawn marker 出生标记                                                    |
| spawn weight / weighted                  | 出生权重 / 加权              | "Weighted for its empire" → 为其帝国加权                                                     |
| seat                                     | 出生位                       | same place as 出生点, seen as a slot for an empire. Not 座位 or 席位                         |
| reserved seat / 1st Player / Enabled     | 预留出生位 / 一号玩家 / 启用 | Sol seat → 太阳系出生位                                                                      |
| starting position / starting system      | 起始位置 / 起始恒星系        | `STARTING_SYSTEM`                                                                            |
| usage odds, "How often"                  | 选用几率 / 出现频率          | key name `usage_odds` stays. Spawn chance 生成几率, scaled chance 随规模变化的几率           |
| roll (game picks at random)              | 随机生成, 随机选取           | reroll, roll again → 重新随机. "Can roll" → 可能出现                                         |
| placer, placed by                        | 放置者                       | who puts a thing there: the game, the mod, Galaxy Forge                                      |
| zone (fallen empire zone)                | 失落帝国区域                 | place, fit zones → 布置区域                                                                  |
| anchor                                   | 锚定恒星系 / 锚定于          | the system a zone is measured from                                                           |
| link / unlink / connection               | 关联 / 取消关联 / 连接       |                                                                                              |
| ordinary, plain, regular, normal system  | 普通恒星系                   | one Chinese word for all four                                                                |
| unique / special system                  | 独特恒星系 / 特殊恒星系      | layout → 布局                                                                                |
| entity / field / raw                     | 实体 / 字段 / 原始           | 数据 tab                                                                                     |
| validator / validating                   | 检查 / 正在检查              |                                                                                              |

### 审校时补充

| English                      | 译文                | 备注                                                                          |
| ---------------------------- | ------------------- | ----------------------------------------------------------------------------- |
| inactive gateway             | 失效                | `gateway_ruined` = 失效的星门; ruined gateway is 废弃星门, `gateway_derelict` |
| disabled (fleet, ship)       | 瘫痪                | `lgate_disabled` = 瘫痪的L-星门; not 禁用                                     |
| missing in action            | 任务中失踪          | `MISSING_IN_ACTION`                                                           |
| Lost Colony parent system    | 母国恒星系          | 母星系 is an empire's own home system                                         |
| id (of an entity)            | ID                  | 编号 only as a verb: 重新编号                                                 |
| paint (systems, flags)       | 涂绘                | draw a shape or lane → 绘制                                                   |
| erase                        | 擦除                |                                                                               |
| shared script                | 共享脚本            |                                                                               |
| neighbours                   | 相邻恒星系          |                                                                               |
| orbit step / angle step      | 轨道间隔 / 角度间隔 |                                                                               |
| emblem flag category, file   | 旗帜类别、旗帜文件  | `errors.what.flag_category`, `flag_file`                                      |
| scene (galaxy / system view) | 视图                | 场景 is a scenario                                                            |
| survey event                 | 调查事件            |                                                                               |

### 应用界面

| English                                          | 译文                               | 备注                                                                                                                 |
| ------------------------------------------------ | ---------------------------------- | -------------------------------------------------------------------------------------------------------------------- |
| File, Edit, View, Help                           | 文件、编辑、查看、帮助             | Windows                                                                                                              |
| Open, Open recent, Save, Save as                 | 打开、打开最近的文件、保存、另存为 |                                                                                                                      |
| Close, Cancel, OK, Apply, Continue, Done         | 关闭、取消、确定、应用、继续、完成 | `CANCEL`, `CONTINUE`                                                                                                 |
| Undo, Redo, undo step                            | 撤销、重做、撤销步骤               | "One step to undo" → 可一步撤销                                                                                      |
| Add, Remove, Delete                              | 添加、移除、删除                   | Remove takes off, Delete destroys; the English pair is deliberate                                                    |
| Cut / Copy / Paste                               | 剪切 / 复制 / 粘贴                 | for planets. Cut a lane → 切断                                                                                       |
| Discard, Overwrite, Reload, Load                 | 放弃、覆盖、重新载入、载入         | `UNSAVED_CHANGES` = 未保存的更改; not 加载                                                                           |
| Select, Deselect, Select all                     | 选择、取消选择、全选               | state: 已选择                                                                                                        |
| Inspector / dock / tool strip                    | 检查器 / 侧边栏 / 工具栏           | tabs: 概览、脚本、内容、航道、数据、源文本                                                                           |
| layer / overlay                                  | 图层 / 叠加层                      |                                                                                                                      |
| brush / density / spacing / strength             | 笔刷 / 密度 / 间距 / 强度          |                                                                                                                      |
| selection / lasso                                | 所选内容 / 套索                    | "the selected systems" → 所选恒星系                                                                                  |
| shape tool / Arrange / outline                   | 形状工具 / 排列 / 轮廓             |                                                                                                                      |
| symmetry / mirror / n-fold rotation              | 对称 / 镜像 / {n}重旋转            |                                                                                                                      |
| history / changes                                | 历史记录 / 更改                    |                                                                                                                      |
| issue / error / warning / info                   | 问题 / 错误 / 警告 / 信息          | `ERROR`                                                                                                              |
| user guide / preview / preset / backup, snapshot | 用户指南 / 预览 / 预设 / 备份      |                                                                                                                      |
| points of interest / landmark                    | 兴趣点 / 地标                      | `curator_poi_title`                                                                                                  |
| pin / pinned search / unpin                      | 固定 / 固定的搜索 / 取消固定       | not 钉住                                                                                                             |
| Fit all, Fit selection                           | 缩放至全部、缩放至所选             |                                                                                                                      |
| height (of a system)                             | 高度                               | above/below the galaxy plane → 星系平面上方/下方; ripple, dome, crater, crest, trough → 涟漪、圆丘、凹坑、波峰、波谷 |
| Isolate                                          | 孤立                               | take every lane off                                                                                                  |
| Prevent / Allow (lane)                           | 禁止 / 允许                        | 禁止航道: the game may not generate one there                                                                        |
| Prepare for a new game                           | 准备新游戏                         |                                                                                                                      |
| Export as scenario                               | 导出为场景                         | not carried over → 未转换的内容                                                                                      |
| component, piece, island                         | 连通区域 / 孤岛                    | Join islands → 连接孤岛                                                                                              |
| game data / install (noun)                       | 游戏数据 / 游戏安装目录            | "Locate Stellaris…" → 指定Stellaris位置…                                                                             |
| click, right-click, drag, hover                  | 点击、右键点击、拖动、悬停         | tick/untick → 勾选/取消勾选                                                                                          |
| My systems                                       | 我的恒星系                         | “保存到我的恒星系…”                                                                                                  |
| mark (systems, Territory tool)                   | 标出                               | 标记 is the script flag                                                                                              |
| give away, hand over (systems)                   | 交出                               | give to → 交给; make unowned → 设为无主                                                                              |
| Restore (backup) / Save as a copy                | 恢复 / 保存为副本                  |                                                                                                                      |
| report a bug / bug report                        | 报告错误 / 错误报告                |                                                                                                                      |
| turned off (an edit)                             | 已停用                             |                                                                                                                      |
| overrides (mod files)                            | 覆盖                               |                                                                                                                      |
| Issues tab                                       | “问题”页                           |                                                                                                                      |
| capped (layout)                                  | 计入数量上限                       |                                                                                                                      |
| links that disagree / broken link                | 互相矛盾的关联 / 损坏的关联        |                                                                                                                      |

## 4. 不翻译

- 产品和模组名 as written: Stellaris, Galaxy Forge, Stellaris Galaxy Forge, Paint a Galaxy (PaG), Reserved Spawns, Gigastructural Engineering, Steam, GitHub, Paradox. Don't add 《群星》. "the Paint a Galaxy mod" → Paint a Galaxy模组; "submod" → 子模组.
- The trait names `"Reserved Spawn: {trait}"` and `"Reserved Spawn Sol"` stay English in “ ”, because the player must find them in the empire editor. Seat letters A–Z and Alpha–Omega stay too.
- 文件名、路径、扩展名: .sav, gameDataPath, map/setup_scenarios. Code in backticks keeps its backticks.
- 脚本键、标记名、事件编号 (distar.8000), scopes (prev, from, this, root), and values `yes`/`no` when the text describes the file (`galaxy.header.note_random_hyperlanes`). Yes/No as an answer is 是/否.
- 键盘: Ctrl, Shift, Alt, Enter, Esc, Tab, Home, WASD, Shift+点击. Arrows → 方向键, Up/Down → 上/下方向键, middle-drag → 按住中键拖动, wheel → 滚轮. {key} goes in as it comes.
- Symbols ↑ ↗ ↕ ⚠ ✓ ☆ ✂ and the resource abbreviations' length stay; Phy/Soc/Eng → 物理/社会/工程.

## 5. 易错之处

1. **orbit + 数字是半径.** "orbit 120 at 45°" → 轨道半径120，角度45°. Never 第120条轨道 or 轨道120.
2. **station 有两义.** `counts.waystation` is for wayline networks: {n}座驿站. `counts.station` and everything else (`ops.with_stations`, `core.field.station`, `entity.deposits.*`) it is 空间站.
3. **draw 三义.** "Draws the starting positions again" → 重新随机选取; "it draws its own [hyperlanes]" → 自行生成; "the map draws the middle" → 地图显示.
4. **fit 三义.** Fit all → 缩放至全部; Fit fallen empire zones → 布置; a class that fits its orbit → 适合其轨道. "already stand as asked" → 已符合要求, nothing is standing.
5. **clear 三义.** Clear the initializer, list or rings → 清除/清空; clear a blocker → 清理; "keep the ring clear", "move clear of the ring" → 使圆环内没有恒星系 / 移出圆环.
6. **cut 两义.** Cut a lane → 切断航道; cut a planet (to paste) → 剪切行星. "cut {systems} off from the rest" → 使{systems}与其余部分断开.
7. **take … out, take off, take back.** 移除, 去掉, 收回, not 拿出. "Taking these pairs out" → 移除这些虫洞对.
8. **open 的星门.** "a gate has opened: the outcome has already spawned" is about the L-Gate in the game: 已有L-星门开启, not 打开文件.
9. **Star 是图形.** In `shapes.*`, Star → 星形, its points → 角, Band → 带宽, Swirl → 旋涡, "Hollow" → 空心. In `shapes.option.stars` Stars is 恒星.
10. **ring 四义.** 行星环 (planet), 环形世界 (ring world), 圆圈 (highlight: "{n} ringed on the map" → 地图上圈出{n}个), 圆环 (shape, zone ring).
11. **home.** "home system" 母星系; "marauder home" 氏族母星系; "Home" in `galaxy.next.fit` is the keyboard key; "no home" in the empire list → 无母星系.
12. **class 两义.** For a star system 恒星类别, for a planet 类型. "made it {class}" changes 类型, not 等级.
13. **"A game", "some games".** 一局游戏: "Some games have this planet and some don't." → 有些局中会有这颗行星，有些则没有。"The game places…" is Stellaris itself: 游戏会放置…
14. **seat, not empire.** "Two fallen empires share a connection", "the numbers the map cannot seat" → 地图容纳不下的数量, not 坐下.
15. **Advanced, Fallen, Scaling** in `file.details` are cut-down labels: 高级电脑帝国, 失落帝国, 递增难度.
16. **plain text** in `fields.edit_key.text` means text without a box (不可编辑的文字), not 纯文本.
17. **level.** 等级 for anomalies, storms and starbases; "lay it flat" for the map tilt → 恢复平面视角.
18. **leave / left out.** "{n} left out" → 省略{n}个; "{systems} left" (a nebula) → {systems}离开; "{days} left" → 剩余{days}.
