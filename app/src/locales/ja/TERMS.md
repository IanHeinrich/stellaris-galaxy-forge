# 日本語（ja）用語集とスタイル

Game folder: `japanese`. Names in `code` are keys: upper-case, `concept_*` and similar ones are the game's, dotted ones are the app's.
One translation per term and sense. If a term is missing here, look it up in the game before inventing one.

## 1. スタイル

**文体.** Decided by where the text stands:

| Where                                                                             | Style                                                                                 | Example                                    |
| --------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------- | ------------------------------------------ |
| Buttons, menu items, tool names                                                   | Noun for Sino-Japanese and katakana verbs (no する), dictionary form for native verbs | 保存, 星系を追加, 開く…, 閉じる, 元に戻す  |
| Headings, labels, states, chips                                                   | Noun or noun-ending                                                                   | 軌道半径, 未領有, 固定済み, {what}を選択中 |
| Hints, tooltips, help, notes, warnings, issues (`.why`, `.fix`, `.note`, `.hint`) | です・ます                                                                            | 星系同士の間隔をそろえます。               |
| Confirmations                                                                     | …しますか？                                                                           | 未保存の変更を破棄しますか？               |
| Errors and refusals (`errors.*`, `validation.*`, `*.refused`)                     | です・ます, also when the English is a lower-case fragment                            | 惑星 {body}には植民地がありません          |
| Undo history (`ops.*`) and its clauses                                            | 体言止め                                                                              | 惑星 #99を削除                             |
| Status line key hints                                                             | 体言止め, short                                                                       | Escでキャンセル                            |

The game's own tooltips use the plain form (セーブできない), but its dialogs and launcher errors use です・ます (`OVERWRITE_SAVEGAME_DESC`: 上書きしますか？), and desktop apps do too. Never mix である/だ into the app's text. Action tooltips ("Set how wide the brush is.") are 〜します/〜を設定します, not 〜してください.

**呼びかけ.** Leave out "you" and "your". When needed: プレイヤー (who plays), 自分の帝国 / 自国 (your empire), 使用中のプレイセット. あなた is not used; the game keeps it for characters speaking. No 我々. Instructions to act: 〜してください. "Galaxy Forge can't…" → Galaxy Forgeでは…できません.

**トーン.** Short, level sentences. No ！, no さん/様, no ございます. Avoid することができます (→ できます), を行う (→ the verb itself), による/において in strings. Passive only where nobody acts.

**空白（ゲームに合わせて確定）.** No space between Japanese and Latin letters, digits or placeholders: Steamで開く, 3ジャンプ以内, {systems}を選択中, Stellaris 4.5のセーブデータ.

- Evidence in the install: digits are tight about 4,400 times and spaced 400; Latin words 1,700 to 230; `$VAR$` 6,100 to 450. The spaced ones are mostly numbered labels.
- The game's files put a space after 、 and 。 to help its line breaking. Don't copy it.
- Keep spaces inside English names (Galaxy Forge, Paint a Galaxy, Stellaris 4.5) and around `·`, `—`, `→`, `<->`, `/`, `×`.
- One space before `#`, none after the number: 惑星 #99と衛星2個, {name} #{id}. `{kind} {id}` → 惑星 {id} with the space.
- No space between two sentences or before a placeholder that holds one: `{placed} This is…` → {placed}これは…. `validation.recompute` starts with a space; drop it.

**記号.** 、。：？ are full width. Brackets are **half width with a space outside**, as in both the game and Windows: 元に戻す (Ctrl+Z), {name} ({key}). No space between the closing bracket and 。、 or a particle: Kel (帝国)の首都.

- 「」 for quotes, 『』 inside them. Use them where the English quotes, and around button, menu and option names in running text: 「ゾーンを配置…」を押します。 Don't quote {placeholders} otherwise.
- 省略記号: one … on commands and search boxes (開く…, 検索…); …… for work in progress, as in the game's ロード中…… (`LOADING_LOCAL_SAVE`): 惑星を読み込み中……
- ダッシュ: don't use ―― or —; use 、 or ： or split the sentence. Keep `—` only in "name — kind" lines.
- 範囲: ～ (レベル1～2, `{min} to {max}` → {min}～{max}).
- 中黒 ・ only inside the game's own names and for "A・B" pairs. Katakana compounds have none: ハイパーレーン, ゲームデータ.
- Half width stays in coordinates ({x}, {y}), versions, code, %, °, + and ×.
- 。 ends a full sentence where the English has a full stop. Nothing after labels, noun endings, or where the English has none.

**数字と単位.** Half-width digits; {percent}%, {angle}° tight; KB/MB with a space: {size} KB. "half", "a third" → 半分, 3分の1.

**カタカナの長音.** Keep the final ー: フォルダー, フィルター, エディター, レイヤー, ブラウザー, イニシャライザー, プレイヤー.

**長さ.** Buttons and menu rows: up to about 10 full-width characters; tool names up to 8; hints one or two sentences of at most 45 characters. Kana is wide: if a row is long, drop を or する before shortening a term. ハイパーレーン may become レーン (section 3); never shorten 没落した帝国 to 没落帝国 or 星系 to 系.

## 2. 差し込みと文法

**複数形.** Japanese uses only `other`. It must read right for 1 too, and keeps `{n}` even where the English `one` drops it:

```json
"prepare.ordinary_systems.keep": { "other": "この星系{n}個は、現在の惑星をそのまま保ちます。" }
```

"One per galaxy / Up to {n} per galaxy" → 銀河ごとに{n}個まで. Ordinals keep `"type": "ordinal"` with `other` only: {bounds}個ある同種の惑星の{n}番目.

**数え方の原則.** Noun first, then number and counter, with nothing between: 星系6個, not 6個の星系. This fits both a chip by itself and the middle of a sentence (星系6個とそのレーン12本を削除しますか？). Use the same order in plural messages that count inline ("Moved {n} planets" → 惑星{n}個を…). **Never use つ** (it breaks from 10 on), although the game writes it.

**counts.\*** — exactly this, no 計 or 合計:

- 個: 星系{n}個 system · 追加した星系 added_system · 惑星 planet · 衛星 moon · 恒星 star · 小惑星 asteroid · 天体 body · 小惑星帯 belt · 星雲 nebula · 銀河 galaxy · 開発特性 deposit · 障害物 blocker · 区域 district · 建造物 building · 植民地 colony · POPグループ pop_group · 補正 modifier · 惑星の特徴 planet_feature · 効果 effect · 手掛かり clue · カウンター counter · フラグ flag · MOD mod · セーブデータ save · フォルダー folder · コピー copy · ゾーン zone · 没落した帝国のゾーン fallen_empire_zone · マローダー氏族 marauder_clan · 開始枠 seat · 島 island · 連結グループ component · 区画 section (損傷した区画 damaged_, 完成した区画 finished_, フレーム区画 frame_, 荒廃した区画 ruined_) · ヘッダーキー header_key · ステートメント statement
- 基: 星系基地 starbase · 巨大構造物 megastructure · ゲートウェイ gateway · Lゲート l_gate · リングワールド ring_world · 軌道環状施設 orbital_ring (the game: ハイパーリレイ…1基)
- 本: レーン lane · シュラウド・トンネル shroud_tunnel ｜ 組: ワームホール{n}組 wormhole_pair ｜ 隊: 艦隊 fleet · 地上軍 army (the game's counter for both) ｜ 隻: 艦船
- ヵ国: 帝国 empire · 没落した帝国 fallen_empire · 前FTL国家 pre_ftl_country · 所有者 owner (owners are empires)
- か所: 考古学調査地点 dig_site · 氏族の本拠地 clan_home · 中継所 station ｜ 件: 問題 issue · エラー error · 警告 warning · アノマリー anomaly · 項目 entry ｜ 行: {n}行 line
- 種類: 資源{n}種類 resource · 恒星{n}種類 star_class · {n}種類 class, kind and type · 内部用の{n}種類 internal_class
- Number alone with its unit: {n}POP pop · {n}日 day · {n}回 time · {n}ジャンプ jump · {n}段階 stage · レーンの長さ{n}件 lane_length

**操作履歴（ops.\*）.** History rows, also embedded in others (元に戻す：{edit}). End in a Sino-Japanese noun: 追加, 削除, 変更, 移動, 設定. No した, no 。:

| English                                                                           | 訳                                              | 表示例                                      |
| --------------------------------------------------------------------------------- | ----------------------------------------------- | ------------------------------------------- |
| `ops.renamed` Renamed {old} to {new}                                              | {old}の名前を{new}に変更                        | Ferragon #489の名前をKelに変更              |
| `ops.deleted` Deleted {what} + `ops.and_its_moons` {subject} and its {n} moons    | {what}を削除 ＋ {subject}と衛星{n}個            | 惑星 #99と衛星2個を削除                     |
| `status.remove.many_with_lanes` Delete {systems} and their {lanes}?               | {systems}とその{lanes}を削除しますか？          | 星系6個とそのレーン12本を削除しますか？     |
| `ops.moved_planet_to_system` Moved {planet} from {from} to {to}, at orbit {orbit} | {planet}を{from}から{to}へ移動、軌道半径{orbit} | 惑星 #99をソルからデネブへ移動、軌道半径120 |
| `ops.added_lane` Added lane {a} <-> {b} (length {length})                         | レーン {a} <-> {b} を追加 (長さ{length})        | レーン ソル <-> デネブ を追加 (長さ31)      |
| `chrome.edit.undo_named`                                                          | 元に戻す：{edit}                                | 元に戻す：惑星 #99を削除                    |

The pair {a} <-> {b} is the one place where a space stands before を, so the second name stays readable.

**つなぎの文.** `{edit}` is a whole line and may end in a bracket, so never hang の or a particle on it. Join with 、 and a part that ends in a noun itself:

- {edit}, with {what} → {edit}、{what}を含む · {edit} and {lanes} → {edit}、{lanes}を含む · {edit}, removing its {n} moons → {edit}、衛星{n}個を削除
- {edit} and made it {class} → {edit}、種類を{class}に変更 · {edit} for {n} days → {edit} ({n}日間) · {edit} in {place} → {edit} ({place}) · {edit}; {clause} → {edit}；{clause}
- `{subject}` is a noun and may take と, の, を: {subject}とそのステーション.

**助詞.** Names go in unchanged and take particles directly: {name}を, {name}の, {system}に. Lists in placeholders are joined by the app as A、B、C, so a particle after them is fine ({names}の植民地).

**理由の差し込み.** `{reason}` and `{why}` arrive as です・ます sentences without 。. Put them last, after ：, never before ため or ので: "{name} can't be removed, because {reason}." → {name}は削除できません：{reason}. "…cannot be moved: {reason}" is the same. So write every `errors.reason.*`, `errors.layout.*` as a clause that stands alone: 帝国の首都があります. Where the English goes on after it: `errors.at_byte` → {reason} (バイト位置{offset}); `errors.reason.untested` → {reason}。この操作はゲーム内で未検証です.

**errors.action / doing.** {action} can't inflect, so write each entry as a noun phrase: 軌道上居住地の追加; then `errors.no_game_data` "load game data to {action}" → {action}にはゲームデータの読み込みが必要です. "{op} is not supported for…" → この操作には対応していません：{op}.

**冠詞.** a/an have no equivalent. `shapes.noun.*` are bare nouns (a ring → 環): Placed {shape} of {systems} → {systems}を{shape}の形に配置.

## 3. 用語

### ゲーム

| English                                                | 訳                                                              | 備考                                                                                                          |
| ------------------------------------------------------ | --------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------- |
| system                                                 | 星系                                                            | `concept_system`, `SYSTEM`. システム is the chat channel                                                      |
| galaxy                                                 | 銀河                                                            | `ALL_GALAXY`                                                                                                  |
| galaxy map / system view                               | 銀河地図 / 星系ビュー                                           | `concept_galaxy_map`, `LEAVE_GALAXY` = 星系ビューを開く                                                       |
| galaxy core / plane                                    | 銀河の中心部 / 銀河面                                           | `GALAXY_SHAPE_RING_DESC`; core radius 中心部の半径                                                            |
| star / main star                                       | 恒星 / 主星                                                     | `concept_star`, `PLANET_IS_PRIMARY_STAR`                                                                      |
| star class                                             | 恒星種類                                                        | `PLANETVIEW_STAR_CLASS`: what the system is filed under (sc_…)                                                |
| star type                                              | 恒星タイプ                                                      | the class of one star body (pc_…). Keep apart from 恒星種類                                                   |
| planet class, Class                                    | 惑星種類, 種類                                                  | `PLANETVIEW_PLANET_CLASS`. Not クラス                                                                         |
| planet / moon / asteroid                               | 惑星 / 衛星 / 小惑星                                            | `PLANET`, `MOON`, `ASTEROID`                                                                                  |
| body                                                   | 天体                                                            | a star, planet, moon or asteroid                                                                              |
| asteroid belt, belt                                    | 小惑星帯                                                        | `asteroid_belt`. Not ベルト                                                                                   |
| ring (on a planet)                                     | 環                                                              | galaxy shape Ring is 環状銀河                                                                                 |
| orbit (path) / orbit + number                          | 軌道 / 軌道半径                                                 | see traps                                                                                                     |
| orbit line / inner radius                              | 軌道線 / 内側半径                                               |                                                                                                               |
| binary / trinary / companion                           | 連星 / 三重連星 / 伴星                                          | `sc_binary_1`, `sc_trinary_1`. Say 連星系 for the system                                                      |
| hyperlane                                              | ハイパーレーン                                                  | `concept_hyperlane`                                                                                           |
| lane                                                   | レーン                                                          | short form of the same thing, used where the English says lane                                                |
| bridge lane / hyperlane density                        | 橋渡しレーン / ハイパーレーン密度                               | `NUM_HYPERLANES`                                                                                              |
| bypass                                                 | バイパス                                                        | `effect_random_bypass`                                                                                        |
| wormhole / natural wormhole                            | ワームホール / 天然のワームホール                               | `concept_wormhole`, `NATURAL_WORMHOLE_GALACTIC`                                                               |
| wormhole pair                                          | ワームホールのペア                                              | the setting Wormhole Pairs is 「ワームホール」 in game (`NUM_WORMHOLES`)                                      |
| gateway                                                | ゲートウェイ                                                    | `concept_gateway`. Never ゲート alone. The new-game setting is 放棄されたゲートウェイ (`NUM_GATEWAYS`)        |
| hyper relay                                            | ハイパーリレイ                                                  | `hyper_relay`. Not リレー                                                                                     |
| L-Gate / L-Cluster                                     | Lゲート / Lクラスター                                           | `concept_l_gate`, `l_cluster_chain_title`; no hyphen                                                          |
| L-Gate outcome                                         | Lゲートの結果                                                   | グレイ・テンペスト, Lドレイク, デッサヌ協定機構                                                               |
| shroud tunnel                                          | シュラウド・トンネル                                            | `SHROUD_TUNNEL_GALACTIC`                                                                                      |
| wayline / waystation                                   | 中継ライン / 中継所                                             | `concept_wayline`, `OUTLINER_WAYSTATIONS`                                                                     |
| starbase / outpost                                     | 星系基地 / 前哨地                                               | `shipclass_starbase`, `starbase_outpost`                                                                      |
| station (orbital, mining, research)                    | ステーション, 採掘〜, 研究〜                                    | `STATION`, `mining_station`                                                                                   |
| shipyard, module, building                             | 造船所, モジュール, 建造物                                      | `STARBASE_SHIPYARD_TAB`, `BUILDING`. Not 建物                                                                 |
| megastructure / stage                                  | 巨大構造物 / 段階                                               | `MEGASTRUCTURE`. "Stage 2" → 第2段階. For dig sites: ステージ2 (`STAGE_TITLE`)                                |
| build chain / event chain                              | 建設段階の系列 / イベントチェイン                               | `concept_event_chain`                                                                                         |
| ring world / section, segment                          | リングワールド / 区画                                           | `col_ring_mix`, `ring_world_ruined`                                                                           |
| ring world site / frame / quadrant                     | 建設拠点 / フレーム / 象限                                      | `ring_world_1`, `ring_world_2`                                                                                |
| ruined / derelict / destroyed / damaged / restored     | 荒廃した / 遺棄された / 破壊された / 損傷した / 修復済みの      | `dyson_sphere_ruined`, `gateway_derelict`. As a tag: 荒廃, 遺棄, 破壊, 損傷, 修復済み                         |
| habitat                                                | 軌道上居住地                                                    | `habitat_0`. 軌道型 is only the preference trait                                                              |
| orbital / major orbital                                | 軌道施設 / 大軌道                                               | `habitat_major_orbital` is 大軌道; first mention 大軌道 (軌道施設)                                            |
| orbital ring                                           | 軌道環状施設                                                    | `orbital_ring`                                                                                                |
| ambient object                                         | 環境オブジェクト                                                | debris, wrecks and other scenery                                                                              |
| deposit                                                | 開発特性                                                        | `planet_deposits`, `HAS_DEPOSIT`. 鉱床 is only in single deposits' names, and energy is no 鉱床               |
| blocker                                                | 障害物                                                          | `concept_blocker`; clear one → 除去 (`CLEAR_BLOCKER`)                                                         |
| planet feature                                         | 惑星の特徴                                                      | a `pm_*` modifier. Not 惑星特性: the game uses that for deposits (`DEPOSITS_TITLE`)                           |
| modifier / timed modifier                              | 補正 / 期限付きの補正                                           | `concept_modifier`. Not 修正                                                                                  |
| district / zone (planet)                               | 区域 / 区域特化                                                 | `DISTRICT`, `planet_zone`                                                                                     |
| terraforming, candidate                                | テラフォーミング, テラフォーミング候補                          | `terraforming_candidate`                                                                                      |
| habitable / uninhabitable                              | 居住可能 / 居住不可能                                           | `concept_habitable_worlds`                                                                                    |
| guaranteed habitable worlds                            | 居住性保証惑星                                                  | `FE_GUARANTEED_COLONIES`                                                                                      |
| size (planet)                                          | 規模                                                            | `concept_planet_size`. Every other size is サイズ                                                             |
| anomaly / level                                        | アノマリー / レベル                                             | `concept_anomaly`                                                                                             |
| archaeological site, dig site                          | 考古学調査地点                                                  | `ARCHAEOLOGICAL_SITE`; both English words. 調査地点 in narrow rows                                            |
| excavating / clue / survey(ed)                         | 発掘中 / 手掛かり / 資源調査, 調査済み                          | `ARC_CLUES`, `SURVEY_ORDER`, `SURVEYED`                                                                       |
| nebula / turbulent / calm                              | 星雲 / 荒れ狂う / 穏やかな                                      | `requires_nebula`, `turbulent_nebula`. Not ネビュラ, though the `NEBULA` label has it. Tick box: 荒れ狂う星雲 |
| empire / country                                       | 帝国 / 国家                                                     | country only for the save's country entry                                                                     |
| AI empire, advanced start                              | AI帝国, 発展した開始状態のAI                                    | `NUM_EMPIRES`, `NUM_ADVANCED_EMPIRES`                                                                         |
| fallen / awakened empire                               | 没落した帝国 / 覚醒した帝国                                     | `concept_fallen_empire`, `COUNTRY_AWAKENED_FALLEN_EMPIRE`                                                     |
| fallen empire kinds                                    | 物質主義, 精神主義, 排他主義, 受容主義, 機械知性, 集合意識      | `ethic_*`, `machine_intelligence`, `hive_mind`                                                                |
| marauder / clan / clan home                            | マローダー / 氏族 / 氏族の本拠地                                | `concept_marauder_empire`, `gov_marauder_clans`. Not 略奪団                                                   |
| nomad empire / caravaneers                             | 放浪帝国 / キャラバン勢力                                       | `NUM_NOMAD_EMPIRES`, `CARAVANEERS_LABEL`                                                                      |
| pre-FTL (civilization), primitives                     | 前FTL (文明)                                                    | `PRIMITIVES`; both English words. Not 原始文明                                                                |
| enclave                                                | 中立機構                                                        | `sm_enclave_cat`. 交易〜, 学術〜, 工匠〜, シュラウドウォーカー〜, 回収者〜                                    |
| leviathan / guardian                                   | リヴァイアサン / 守護者                                         | `star_journal_progress_mighty_beasts`, `guardian_hard`                                                        |
| holy world / Holy Guardians                            | 神聖な惑星 / 聖地の守護者                                       | `holy_planet`, `personality_fallen_empire_spiritualist`                                                       |
| Horizon Signal / Contingency hub                       | ホライゾン・シグナル / コンティンジェンシーのハブ               | `akx.9000.name`, `CRISIS_TYPE_CONTINGENCY`                                                                    |
| Cutholoid, Voidworm, Kaleidoscope, cosmic storm        | カサロイド, ボイドワーム, カレイドスコープ, 宇宙嵐              | `default_storm`, `cutholoids_hatchling`, `voidworm_scaling`, `situation_kaleidoscope`                         |
| precursor / region                                     | 先駆種族 / 先駆種族の領域                                       | `GALAXY_SETTINGS_CATEGORY_PRECURSORS`. Not 先駆者, 先駆文明                                                   |
| capital / homeworld, home planet / home system         | 首都 / 母星 / 母星系                                            | `CAPITAL`, `TRIGGER_HOME_PLANET`, `HOME_SYSTEM`                                                               |
| colony / colonised                                     | 植民地 / 入植済み                                               | `COLONY`. コロニー only in コロニー船                                                                         |
| pops / pop group                                       | POP / POPグループ                                               | `concept_pops`, `POP_GROUP_DETAILS_TITLE`                                                                     |
| colony designation                                     | 開発構想                                                        | `concept_designation`                                                                                         |
| sector / border / territory                            | セクター / 国境 / 領土                                          | `concept_sector`; a map colour's Border → 国境の色                                                            |
| owner / controller / unowned, unclaimed                | 所有者 / 支配者 / 未領有                                        | `SYSTEM_VIEW_OWNER`, `TRIGGER_CONTROLLER`, `sys_unclaimed`                                                    |
| species / trait / origin / government                  | 種族 / 特性 / 起源 / 政府                                       | `SPECIES`, `TRAIT_TITLE`, `ORIGIN`                                                                            |
| fleet / ship / army / defence army                     | 艦隊 / 艦船 / 地上軍 / 防衛軍                                   | `concept_fleet`, `concept_army`, `defense_army`                                                               |
| science, construction, colony, transport ship          | 調査船, 建設船, コロニー船, 輸送艦                              | `shipclass_*`                                                                                                 |
| military power / hull / build queue                    | 軍事力 / 船体 / 建設キュー                                      | `MILITARY_POWER_TIP`, `HULL`, `QUEUE`                                                                         |
| **flag** (emblem)                                      | 国旗                                                            | `EMPIRE_FLAG`. Parts: 紋章 emblem, 背景, メインカラー / サブカラー; map colours 地図の色                      |
| Independent map colour                                 | 色の個別設定                                                    | `USE_MAP_COLOR`                                                                                               |
| **flag** (script)                                      | フラグ                                                          | star flag 星系フラグ, planet flag 惑星フラグ, global flag グローバルフラグ                                    |
| flag brush                                             | フラグブラシ                                                    | paints script flags, not 国旗                                                                                 |
| difficulty / crisis strength / scaling                 | 難易度 / 危機のレベル / 初期難易度抑制                          | `FE_DIFFICULTY`, `FE_CRISES`, `FE_SCALING_DIFFICULTY`                                                         |
| mid-game / end-game / victory year                     | ミッドゲーム開始年 / エンドゲーム開始年 / 勝利年                | `FE_MID_GAME`, `FE_END_GAME`, `FE_VICTORY`; in prose ゲーム中盤, 終盤                                         |
| galaxy shape / size                                    | 銀河の形状 / 銀河サイズ                                         | `GALAXY_SHAPE`, `GALAXY_SIZE`; 極小, 小, 中, 大, 極大                                                         |
| Elliptical, Spiral, Ring, Spoked                       | 楕円銀河, 渦巻銀河, 環状銀河, スポーク車輪銀河                  | `elliptical`, `spiral`, `ring`, `spoked`                                                                      |
| Sol / UNE / Commonwealth of Man                        | ソル / 国際地球連合 / 人類起源独立国                            | `NAME_Sol`, `EMPIRE_DESIGN_humans1`, `EMPIRE_DESIGN_humans2`. Earth → 地球                                    |
| Lost Colony, Broken Shackles, Deneb, Alpha Centauri    | 消えた移民団, 破られた手枷, デネブ, アルファ・ケンタウリ        | `origin_lost_colony`, `origin_broken_shackles`, `NAME_Alpha_Centauri`                                         |
| Ironman                                                | 鉄人モード                                                      | `FE_IRONMAN`                                                                                                  |
| mod / DLC / playset                                    | MOD / DLC / プレイセット                                        | `MATCHMAKING_SERVER_MOD`, `PDX_SDK_ERROR_86`                                                                  |
| Steam Workshop / Cloud / subscribe                     | Steamワークショップ / Steamクラウド / サブスクライブ            | `FE_IRONMAN_NOCLOUD`; the other two are Steam's words                                                         |
| save (noun) / save (verb)                              | セーブデータ / 保存                                             | `SAVED_GAMES`, `SAVE`; autosave オートセーブ. Not セーブファイル                                              |
| scenario / static galaxy scenario                      | シナリオ / 静的銀河シナリオ                                     | `CDV_SCENARIO`                                                                                                |
| new game / a game / campaign / day one / at game start | ニューゲーム / 1回のプレイ / キャンペーン / 初日 / ゲーム開始時 | `FRONT_START`                                                                                                 |
| leader / leader class / ruler / heir                   | リーダー / クラス / 統治者 / 後継者                             | `LEADER`, `RULER`, `HEIR`. Counter 人                                                                         |
| hire / dismiss (a leader); posting                     | 雇用 / 解雇; 配属先                                             | `LEADER_POOL_VIEW_TITLE`, `DISMISS_LEADER`. Dismiss a notice → 閉じる                                         |
| paragon / envoy / Gray                                 | パラゴン / 使節 / グレイ                                        | `CLASS_TIER_RENOWNED`, `concept_envoy`, `NAME_Gray`                                                           |
| civic / ethic / authority / council seat               | 国是 / 志向 / 統治形態 / 評議会職                               | `concept_civic`, `ETHIC`, `GOVERNMENT_AUTHORITY`. Ethics points: ポイント                                     |
| gestalt / machine empire / individualist machine       | ゲシュタルト / 機械帝国 / 個体的機械                            | `ethic_gestalt_consciousness`, `galcom_individual_machine`; Wilderness ウィルダネス                           |
| veteran class / veteran, destiny, negative trait       | 熟練クラス / 熟練特性, 運命の特性, ネガティブ特性               | `veteran_class`, `SPECIES_MOD_NEGATIVE_TRAITS`                                                                |
| founder species / subspecies / climate preference      | 創設種族 / 亜種 / 居住適性                                      | `FOUNDER_SPECIES`, `PLANET_CLASS_PREFERENCE_TRAITS`                                                           |
| tomb world / astral rift                               | 死の惑星 / 天体の裂け目                                         | `pc_nuked`, `ASTRAL_RIFT`. Counter か所 for rifts                                                             |
| age (pre-FTL)                                          | 時代                                                            | a person's age is 年齢, {n}歳                                                                                 |
| survey (as a state) / reveal                           | 調査済みにする, 未調査に戻す / 開示                             | the edits that set what an empire knows of the map                                                            |
| give away (a system)                                   | 譲渡                                                            | to an empire. Make unowned → 未領有に変更                                                                     |
| naval capacity / command limit                         | 宇宙軍許容量 / 指揮上限                                         | `NAVY_SIZE_TITLE`, `COMMAND_LIMIT`. Other settings as `FE_*` says them                                        |

### MODとスクリプト

| English                                                      | 訳                                                         | 備考                                                                                 |
| ------------------------------------------------------------ | ---------------------------------------------------------- | ------------------------------------------------------------------------------------ |
| initializer                                                  | イニシャライザー                                           | `solar_system_initializers`. Home initializer → 母星系イニシャライザー. Not 初期化子 |
| script / scripted effect / on action                         | スクリプト / スクリプト効果 / on_action                    | `on_action` stays as a key name                                                      |
| event / event target / condition / definition / localisation | イベント / イベントターゲット / 条件 / 定義 / ローカライズ |                                                                                      |
| key / value / header / block / statement                     | キー / 値 / ヘッダー / ブロック / ステートメント           | a keyboard key is also キー; write キーボードのキー where unclear                    |
| spawn (a thing appears)                                      | 出現                                                       | as the game's 次の逸脱艦隊が…出現する                                                |
| spawn (an empire starts)                                     | スポーン                                                   | スポーン地点 spawn point, スポーンマーカー, スポーンの種類                           |
| spawn weight / weighted                                      | スポーンの重み / 重み付け                                  | "Weighted for its empire" → 対象の帝国を優先                                         |
| seat                                                         | 開始枠                                                     | one place an empire can take. Not 席 or 座席                                         |
| reserved seat / 1st Player seat / Enabled / Sol seat         | 予約枠 / 1人目のプレイヤー枠 / 有効 / ソル枠               | "reserved A" → 予約 A                                                                |
| starting position / starting system                          | 開始位置 / 開始星系                                        | `STARTING_SYSTEM`                                                                    |
| usage odds, "How often"                                      | 使用確率 / 出現頻度                                        | the key `usage_odds` stays. Spawn chance 出現確率, Scaled chance 比例確率            |
| roll (the game picks at random)                              | ランダムに決定                                             | reroll, roll again → 再抽選. "Can roll" → 出現の可能性あり. Never ロール             |
| placer, placed by                                            | 配置元                                                     | who puts it there: ゲーム, MOD, Galaxy Forge                                         |
| fallen empire zone / fit zones                               | 没落した帝国のゾーン / ゾーンを配置                        | 区域 is taken by district                                                            |
| anchor                                                       | 基準星系 / 〜を基準にする                                  | not 錨 or アンカー                                                                   |
| link / unlink / connection                                   | リンク / リンクを解除 / 接続                               |                                                                                      |
| normal, ordinary, plain, regular system                      | 通常の星系                                                 | one word for all four                                                                |
| unique / special system / landmark                           | ユニークな星系 / 特殊な星系 / 銀河の名所                   | `galactic_landmark_progress`; layout → 配置                                          |
| entity / field / raw / validating                            | エンティティ / フィールド / 生データ / 検証中              |                                                                                      |

### アプリ

| English                                                | 訳                                                                          | 備考                                                                             |
| ------------------------------------------------------ | --------------------------------------------------------------------------- | -------------------------------------------------------------------------------- |
| File, Edit, View, Help                                 | ファイル, 編集, 表示, ヘルプ                                                | Windows                                                                          |
| Open, Open recent, Save, Save as                       | 開く, 最近使ったファイルを開く, 保存, 名前を付けて保存                      |                                                                                  |
| Close, Cancel, Apply, Continue, Done                   | 閉じる, キャンセル, 適用, 続ける, 完了                                      | `CLOSE`, `CANCEL`, `CONTINUE`                                                    |
| Undo, Redo, undo step                                  | 元に戻す, やり直し, 1回の「元に戻す」                                       | "One step to undo." → 1回で元に戻せます。                                        |
| Add, Remove, Delete                                    | 追加, 削除, 削除                                                            | `REMOVE` and `DELETE` are both 削除. Undoing a choice: 解除                      |
| Cut / Copy / Paste                                     | 切り取り / コピー / 貼り付け                                                | planets. Cut a lane → 切断                                                       |
| Discard, Overwrite, Reload                             | 破棄, 上書き, 再読み込み                                                    | `UNSAVED_CHANGES` = 未保存の変更                                                 |
| Load (the app reads) / load (the game)                 | 読み込む / ロード                                                           | ゲームデータを読み込む; セーブデータをロードするとクラッシュします               |
| Select, Deselect, Select all                           | 選択, 選択解除, すべて選択                                                  |                                                                                  |
| Inspector / dock / tool strip                          | インスペクター / サイドパネル / ツールバー                                  | tabs: 概要, スクリプト, 内容, レーン, データ, ソース                             |
| layer / overlay / brush / density / spacing / strength | レイヤー / オーバーレイ / ブラシ / 密度 / 間隔 / 強さ                       |                                                                                  |
| selection / lasso                                      | 選択範囲 / 投げ縄                                                           | "the selected systems" → 選択した星系                                            |
| shape tool / Arrange / outline                         | 図形ツール / 整列 / 輪郭                                                    | Galaxy shape stays 銀河の形状                                                    |
| symmetry / mirror / n-fold rotation / history          | 対称 / 鏡映 / {n}回対称 / 履歴                                              |                                                                                  |
| issue / error / warning / info                         | 問題 / エラー / 警告 / 情報                                                 | not 要求, which the game uses for faction issues                                 |
| user guide / preview / preset / backup, snapshot       | ユーザーガイド / プレビュー / プリセット / バックアップ                     |                                                                                  |
| points of interest                                     | 注目地点                                                                    | the game's 興味深い場所 (`curator_poi_title`) is too long for a tab              |
| pin / pinned search / unpin                            | ピン留め / ピン留めした検索 / ピン留めを外す                                | Windows                                                                          |
| Fit all, Fit selection                                 | 全体を表示, 選択範囲を表示                                                  |                                                                                  |
| height (of a system)                                   | 高さ                                                                        | ripple 波紋, dome ドーム, crater くぼみ, crest 山, trough 谷                     |
| Isolate                                                | 孤立させる; in history 孤立化                                               | take every lane off                                                              |
| Prevent / Allow (lane)                                 | 禁止 / 許可                                                                 | the game may not generate a lane there                                           |
| Prepare for a new game / Export as scenario            | ニューゲームの準備 / シナリオとして書き出し                                 | not carried over → 引き継がれなかった項目                                        |
| default                                                | 既定                                                                        | as Windows; not 標準 or デフォルト. `megastructures.standard` stays 標準         |
| arrangement (of a system's stars)                      | 配置パターン                                                                |                                                                                  |
| Fill (a shape)                                         | 塗りつぶし                                                                  | both labels of the shape tool                                                    |
| Ratling, Junk Ratlings                                 | ケットリング, ジャンク・ケットリング                                        | `NAME_Ketling`. Not ケトリング                                                   |
| ruin (a scenario's ruined megastructure)               | 廃墟                                                                        | not 遺跡                                                                         |
| give (a precursor)                                     | 付与                                                                        |                                                                                  |
| paint (a flag, systems)                                | ペイント                                                                    | not 塗る, 描く                                                                   |
| Renumber / Update counts                               | 番号を振り直す / 数を更新                                                   | quoted in issues; history 番号を振り直し                                         |
| marauder clan {clan}                                   | マローダー氏族{clan}                                                        | the number comes last and tight, as for 小惑星帯{n} and ワームホールのペア{pair} |
| component / island                                     | 連結グループ / 島                                                           | Join islands → 島をつなぐ                                                        |
| game data / install (noun)                             | ゲームデータ / Stellarisのインストール先                                    | "Locate Stellaris…" → Stellarisの場所を指定…                                     |
| click, right-click, drag, hover, tick                  | クリック, 右クリック, ドラッグ, ポインターを合わせる, チェックを入れる/外す |                                                                                  |
| look / model / landscape                               | 外観 / モデル / 景観                                                        | the landscape is the picture on a planet's screen                                |
| My systems                                             | マイ星系                                                                    | quoted 「マイ星系」; a saved system → 保存した星系                               |
| version of a file / restore                            | 版 / 復元                                                                   | for backups. A game or app version stays バージョン                              |
| mark (a system for the Territory tool)                 | マーク                                                                      | Confirm 確定, Clear 消去; the tool is 領土                                       |
| damaged (part of a save)                               | 破損した                                                                    | a megastructure is 損傷した                                                      |
| turned off (an edit)                                   | 無効                                                                        | A setting's On/Off → オン/オフ                                                   |
| report a bug / report                                  | バグを報告 / 報告                                                           |                                                                                  |

## 4. 訳さないもの

- 製品名とMOD名 as written: Stellaris, Galaxy Forge, Paint a Galaxy (PaG), Reserved Spawns, Steam, GitHub, Paradox. "the Paint a Galaxy mod" → Paint a Galaxy MOD, one space between the name and MOD; "submod" → サブMOD.
- The trait names `"Reserved Spawn: {trait}"` and `"Reserved Spawn Sol"` stay English in 「」, because the player looks for them in the empire designer (帝国設計画面). Seat letters A–Z and Alpha–Omega stay.
- ファイル名, paths, extensions: .sav, gameDataPath, map/setup_scenarios. Code in backticks keeps its backticks.
- Script keys, flag names, event ids (distar.8000), scopes (prev, from, this, root), and `yes`/`no` as file values (`galaxy.header.note_random_hyperlanes`). Yes/No as an answer is はい/いいえ.
- キー名: Ctrl, Shift, Alt, Enter, Esc, Tab, Home, WASD: Shift+クリック. Arrows → 矢印キー, Up/Down → ↑/↓, middle-drag → 中ボタンでドラッグ, wheel → ホイール. {key} goes in as it comes.
- Symbols ↑ ↗ ↕ ⚠ ✓ ☆ ✂ ⟳ stay. Phy/Soc/Eng → 物理/社会/工学.

## 5. 注意点

1. **orbit + 数字は半径.** "orbit 120 at 45°" → 軌道半径120、角度45°. 「軌道120」 or 「第120軌道」 reads as a numbered orbit.
2. **station は二つ.** `counts.station` is shown only for wayline networks: 中継所{n}か所. Elsewhere (`core.field.station`, `ops.and_its_station`) it is ステーション.
3. **+/− の付いた件数.** `tools.stroke.*` "+{systems} · +{lanes}" would give +星系6個. Write {systems}を追加 · {lanes}を追加, and −{systems} → {systems}を削除.
4. **draw は三つ.** "Draws the starting positions again" → 再抽選; "it draws its own [hyperlanes]" → ゲームが生成; "the map draws the middle" → 地図には…を表示.
5. **fit は三つ.** Fit all → 全体を表示; fit zones → 配置; a class that fits its orbit → 軌道に合う. "already stand as asked" → すでに指定どおりです.
6. **clear は三つ.** Clear a field, list or rings → 消去; clear a blocker → 除去; "move clear of the ring" → 円の外へ移動.
7. **cut は三つ.** A lane → 切断; a planet → 切り取り; "cuts {systems} off from the rest" → {systems}が切り離されます.
8. **claim.** `concept_claim` 請求権 is the diplomatic claim. "Day-one claims" and "claimed on day one" are systems that scripts hand out: 初日の領有. "assumed" → 推定.
9. **home.** 母星系 for an empire, 本拠地 for a marauder clan, the Home key in `galaxy.next.fit`. "no home" in the empire list → 母星系なし.
10. **ring は四つ.** 環 (planet), リングワールド (ring world), 丸印 (highlight: "{n} ringed on the map" → 地図上の{n}個に丸印), 円 (a zone's ring, a system's ring: 円周からドラッグ).
11. **Star が図形.** In `shapes.*` Star → 星形, points → 頂点, Band → 帯, Swirl → 渦巻き, Hollow → 中抜き. In `shapes.option.stars` it is 恒星.
12. **"some games".** One playthrough: "Some games have this planet and some don't." → この惑星は、出現するプレイと出現しないプレイがあります。 "The game places…" is Stellaris: ゲームは….
13. **leave / left.** "{n} left out" → {n}個を除外; "{systems} left" (a nebula) → {systems}が離脱; "{n} days left" → 残り{n}日. `ops.clause.joined` → 星系{n}個が加入.
14. **open の Lゲート.** "a gate has opened" is the L-Gate in the game: Lゲートがすでに開通しています. 開く is for files.
15. **plain text** in `fields.edit_key.text` is text without a box: 枠のない文字は情報, not プレーンテキスト.
16. **Set / Clear as a height mode.** `tools.height_mode.set` → 指定, not セット or 設定; Raise → 上げる; Smooth → なめらかに.
17. **advanced, fallen, scaling** in `file.details` are cut-down labels: 発展AI, 没落した帝国, 初期難易度抑制.
18. **in space.** "goes in empty space" → 天体のない場所; "Empty space" on the map menu → 何もない場所. 宇宙空間 says nothing here.
