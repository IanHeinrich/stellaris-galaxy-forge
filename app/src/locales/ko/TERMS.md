# 한국어(ko) 용어집과 문체 규칙

Game folder: `korean`. Names in `code` are keys: upper-case, `concept_*` and similar ones are the game's, dotted ones are the app's.
One translation per term and sense. If a term is missing here, look it up in the game before inventing one.

## 1. 문체

**어미 (settled from the installed game).** The game's interface text ends in -습니다/-합니다, and its instructions in -하십시오: about 320 interface entries use 십시오 and 32 use 세요, most of those being event replies. -세요 belongs to events and characters, so the app never uses it.

| Text                                          | Ending                      | Example                                              |
| --------------------------------------------- | --------------------------- | ---------------------------------------------------- |
| 버튼, 메뉴, 제목                              | 명사형, 마침표 없음         | 저장 · 행성 삭제 · 초공간 항로 추가 · 성계 선택      |
| 설명, 도움말 (`.hint`, `.title`, `.why`)      | 합니다체                    | 선택한 천체의 크기를 변경합니다.                     |
| 사용자가 할 일 (`.fix`, "Load game data to…") | -하십시오                   | 항로를 끊고 다시 그리십시오.                         |
| 경고, 거부 (완전한 문장)                      | 합니다체, "-할 수 없습니다" | 이 성계에는 링 월드를 배치할 수 없습니다.            |
| 확인 질문                                     | -하시겠습니까?              | 저장하지 않은 변경 사항을 버리시겠습니까?            |
| 상태, 칩, 콜론 뒤의 이유                      | 명사 또는 -음/-임/-함       | 불러오는 중 · 변경 사항 없음 · 이미 이상 현상이 있음 |
| 실행 취소 기록 (`ops.*`)                      | 동작 명사로 끝냄            | 성계 3개 삭제                                        |

**호칭.** No 당신, no 귀하. Drop "you/your": "your playset" → 플레이 세트, "your capital" → 수도. Say 플레이어 only where the person must be told apart from the AI or the host. "I/we" does not occur; Galaxy Forge는 … 수 없습니다.

**말투.** Short written sentences. Prefer active verbs; avoid -되어지다, ~에 대한 chains, ~을 통해, 해당, 진행하다 where a plain verb does. No exclamation marks. No plural 들 after a number or for things (성계들 → 성계).

**구두점.**

- 마침표: where the English has one, and nowhere else. An `errors.*` line that is a whole sentence has one: 합니다체 with a full stop. A fragment without one (`errors.reason.*` and `errors.layout.*` in lower case) ends in a noun or -음/-임. Never put a full stop after a line that ends in a noun: `core.sentence` → `{text}`, `edits.bodies.done_skipped` → {done}, 건너뜀: {skipped}
- 줄임표: three dots `...`, as in the game (불러오는 중...) and Windows. Not `…`.
- 따옴표: straight `"` where the English quotes something. A button or menu name in running text takes straight `'`: '영역 맞추기...'를 누르십시오.
- 범위: `~` without spaces: 레벨 1~2, {min} to {max} → {min}~{max}.
- 줄표: avoid in sentences; use a comma, a colon or a new sentence. Keep `—` where the message is just "name — kind". `·` keeps a space on each side.
- 세미콜론: not used. `ops.clause` → {edit}, {clause}
- 괄호: attached to the word before it: 닫기({key}), 성계 삭제({count}).

**띄어쓰기.**

- A counter is attached to the number or placeholder: 3개, {n}일, {n}회 (the game has no spaced one).
- A particle is attached to whatever it follows, Latin and placeholders included: Stellaris를, {system}에, {name}의.
- Other words take a normal space, also beside Latin: Steam 창작마당, Paint a Galaxy 모드, 행성 #99, {name} #{id}.
- 보조 용언 is spaced: 저장할 수 없습니다, 찾지 못했습니다. Compound game terms keep the game's spacing: 항성 기지, 거대 구조물, 고고학 현장.

**숫자와 단위.** {percent}%, {angle}°, {size} KB. × for multiplication. {n} is always a digit; 한/두 only in fixed text (입구 두 개).

**길이.** Buttons and menu rows 2~8 syllables, 14 at most. Tool names 2~5. Hints one or two sentences. Use 항로 for 초공간 항로 where it is narrow.

## 2. 자리 표시자와 문법

**조사.** A name can end in a vowel or a consonant, in Latin or in a digit, so the particle after it can't be known. In this order:

1. Leave it out and end in a noun: {planet} 삭제, {name} 없음.
2. Use a particle that never changes: **의, 에, 에서, 에게, 부터, 까지, 도, 만**, and 및 or a comma for "and".
3. Put a known noun after the name and let the particle follow the noun: {name} 성계**를** 선택합니다, {name} 행성**은** 개척되었습니다. Best for full sentences, when the kind is known.
4. Use a colon or an arrow: 이름 변경: {old} → {new}. This replaces (으)로 in every "from … to …".
5. Only when the rest read badly: **(은)는, (이)가, (을)를, (과)와, (으)로**. This is the game's spelling, 5,700 times against twice for 은(는)/이(가). Never 을(를). Expect it mainly in delete questions and "{name} is …".

After {n} plus a counter the particle is certain: {n}개를/가/는/로, {n}일을/이/은/로, {n}회를, {n}팝을. A placeholder that holds a whole `counts.*` text ({systems}, {lanes}) may elsewhere hold names, so treat it as unknown unless the key's own English shows a number.

Fixed names, read aloud: Stellaris, Galaxy Forge, Paint a Galaxy, GitHub, DLC, ID, 모드, L-게이트 take 는/가/를/로. Steam takes 은/이/을/으로. 성계, 궤도, 항로 take 는/가/를/로; 행성, 위성, 항성, 제국, 웜홀 take 은/이/을, and 웜홀 takes 로.

**복수.** Korean uses only `other`, and it must read right for 1 as well. Keep {n} even where the English `one` drops it:

```json
"prepare.fallen_empires.keep": { "other": "몰락한 제국이 이 영역 {n}개에 생성됩니다. 몇 개가 생성될지는 게임의 '몰락한 제국' 설정으로 정해집니다." }
```

Ordinals keep `"type": "ordinal"` with `other` only: 이와 같은 행성 {bounds}개 중 {n}번째.

**실행 취소 기록 (`ops.*`).** These lines are shown in the history and embedded in others, so they end in an action noun: object first, then 추가, 삭제, 제거, 이동, 변경, 설정. No -함, no -했습니다, no full stop.

| English                                                                           | 번역                                        | Shows as                                  |
| --------------------------------------------------------------------------------- | ------------------------------------------- | ----------------------------------------- |
| `ops.renamed` Renamed {old} to {new}                                              | 이름 변경: {old} → {new}                    | 이름 변경: Ferragon #489 → Kel            |
| `ops.deleted` + `ops.and_its_moons` Deleted {what}; {subject} and its {n} moons   | {what} 삭제; {subject} 및 위성 {n}개        | 행성 #99 및 위성 2개 삭제                 |
| `status.remove.many_with_lanes` Delete {systems} and their {n} lanes?             | {systems} 및 항로 {n}개를 삭제하시겠습니까? | 성계 6개 및 항로 12개를 삭제하시겠습니까? |
| `status.remove.one` Delete {name}?                                                | {name}(을)를 삭제하시겠습니까?              | 데네브(을)를 삭제하시겠습니까?            |
| `ops.moved_planet_to_system` Moved {planet} from {from} to {to}, at orbit {orbit} | {planet} 이동: {from} → {to}, 궤도 {orbit}  | 행성 #99 이동: 태양 → 데네브, 궤도 120    |
| `ops.added_lane` Added lane {a} <-> {b} (length {length})                         | 항로 {a} <-> {b} 추가(길이 {length})        | 항로 태양 <-> 데네브 추가(길이 31)        |
| `ops.added_anomaly` Added anomaly {anomaly} to {planet}                           | {planet}에 이상 현상 {anomaly} 추가         |                                           |
| `ops.made_moon_of` Made {body} a moon of {parent}                                 | {body} 변경: {parent}의 위성                |                                           |
| `chrome.edit.undo_named`                                                          | 실행 취소: {edit}                           | 실행 취소: 성계 3개 삭제                  |

`ops.delete` is {what} 삭제 and `ops.delete_question` stays {what}?, because {what} there is a whole line with more text after it.

**이어 붙이는 문장.** {edit} is a whole line and may end in anything, so never hang a particle or -하고 on it. Start the added part with a comma:

- {edit} and {lanes} → {edit}, {lanes} 포함 · {edit}, with {what} → {edit}, {what} 포함 · {edit} for {n} days → {edit}, {n}일간
- {edit} and changed its class to {class} → {edit}, 유형 변경: {class} · {edit} in {place} → {edit}({place})
- {edit} and removed its initializer → {edit}, 이니셜라이저 제거

**목록.** The app joins lists itself, the Korean way (A, B 및 C). Use 및 yourself too, never 과/와 after a placeholder.
**관사.** `shapes.noun.*` and `errors.what.*` are bare nouns: a ring → 고리.
**번호.** {kind} {id} → {kind} {id}; {kind} #{id} → {kind} #{id}.
**errors.action / errors.doing.** Both are the same noun phrase (거주지 추가), so that `errors.no_game_data` → {action} 작업을 하려면 게임 데이터를 불러오십시오. and `errors.op.unsupported.*` → 저장 게임에서 지원하지 않는 작업: {op} both work.
**errors.reason, errors.layout, edits.bodies.why** follow a colon: 명사 or -음/-임. "{name} can't be removed, because {reason}." → {name} 제거 불가: {reason}
**errors.op.\* and errors.unchanged.\*.** {body}, {system}, {fleet}, {leader}, {megastructure} and {country} already say what they are ("행성 Kel #99") or are a name, so add no noun: "There's no colony on {body}." → {body}에 식민지가 없습니다. Only where the English writes "planet #{body}" does the noun belong to the line: 행성 #{body}(은)는 존재하지 않습니다. "Can't … , because …" → …(이)므로 … 수 없습니다, and with {reason} → {body}(을)를 삭제할 수 없습니다: {reason}.

**counts.\*.** Noun first, then the number with its counter, nothing else (no 총, no 들): `counts.system` → 성계 {n}개. This is the game's order (행성 3개 테라포밍). The counter is 개 for everything but the last group:

- {명사} {n}개: 성계 system · 추가한 성계 added_system · 천체 body · 항성 star · 행성 planet · 위성 moon · 소행성 asteroid · 소행성대 belt · 성운 nebula · 은하 galaxy · 항로 lane · 항로 길이 lane_length · 제국 empire · 몰락한 제국 fallen_empire · 몰락한 제국 영역 fallen_empire_zone · 영역 zone · 약탈자 씨족 marauder_clan · 씨족 본거지 clan_home · 초광속 이전 국가 pre_ftl_country · 소유자 owner · 자리 seat · 아스트랄 균열 astral_rift · 배경 물체 ambient_object
- 식민지 colony · 팝 그룹 pop_group · 함대 fleet · 지상군 army · 항성 기지 starbase · 기지 station · 건물 building · 지구 district · 거대 구조물 megastructure · 링 월드 ring_world · 오비탈 링 orbital_ring · 게이트웨이 gateway · L-게이트 l_gate · 장막 터널 shroud_tunnel · 구획 section · 완공된 구획 finished_section · 뼈대 구획 frame_section · 폐허가 된 구획 ruined_section · 손상된 구획 damaged_section · 거주지 habitat · 아종 subspecies
- 매장지 deposit · 차단물 blocker · 행성 특징 planet_feature · 보정치 modifier · 이상 현상 anomaly · 고고학 현장 dig_site · 단서 clue · 단계 stage · 자원 resource · 효과 effect · 유형 class, type · 항성 유형 star_class · 내부 유형 internal_class · 종류 kind · 플래그 flag
- 모드 mod · 저장 게임 save · 폴더 folder · 검색 search · 사본 copy · 카운터 counter · 항목 entry · 구문 statement · 행 row · 헤더 키 header_key · 문제 issue · 오류 error · 경고 warning · 연결 그룹 component · 분리된 그룹 island
- 다른 단위: {n}일 day · {n}팝 pop · {n}줄 line · {n}회 time · 도약 {n}회 jump · 웜홀 {n}쌍 wormhole_pair. 함선 {n}척 ship · 지도자 {n}명 leader.

## 3. 용어

### 게임

| English                                             | 번역                                                               | 참고                                                                                               |
| --------------------------------------------------- | ------------------------------------------------------------------ | -------------------------------------------------------------------------------------------------- |
| system                                              | 성계                                                               | `concept_system`. Never 시스템, except "the system ({language})" = 운영 체제                       |
| galaxy                                              | 은하                                                               | `GALAXY_SETTINGS`. Not 갤럭시                                                                      |
| galaxy map / system view                            | 은하 지도 / 성계 지도                                              | `concept_galaxy_map`, `concept_system_map`                                                         |
| star / main star                                    | 항성 / 주 항성                                                     | `concept_star`. 별 is only the shape                                                               |
| star class                                          | 항성 유형                                                          | `PLANETVIEW_STAR_CLASS`. What the system is filed under                                            |
| star type                                           | 항성 종류                                                          | the class of one star body; keep apart from 항성 유형                                              |
| planet class, Class field                           | 행성 유형 / 유형                                                   | `PLANETVIEW_PLANET_CLASS`. Not 등급                                                                |
| planet / moon / asteroid / belt                     | 행성 / 위성 / 소행성 / 소행성대                                    | `concept_planet`, `MOON`, `ASTEROID`, `asteroid_belt`                                              |
| body                                                | 천체                                                               | `FE_RESOURCE_ABUNDANCE_TOOLTIP`. Never 신체                                                        |
| orbit / orbit line / ring (planet)                  | 궤도 / 궤도선 / 고리                                               | see traps                                                                                          |
| radius / inner / outer / core radius                | 반경 / 안쪽 반경 / 바깥쪽 반경 / 중심부 반경                       | `IS_INNER_RADIUS`; not 반지름                                                                      |
| binary / trinary / multi-star                       | 쌍성 / 삼중성 / 다중성                                             | `sc_binary_1`, `sc_trinary_1`, `requires_no_binary_trinary`                                        |
| hyperlane                                           | 초공간 항로                                                        | `concept_hyperlane`                                                                                |
| lane                                                | 항로                                                               | the short form of the same thing. Write 초공간 항로 where a 중계 항로 is near                      |
| bridge lane / bypass                                | 브리지 항로 / 우회로                                               | `any_bypass_trigger`                                                                               |
| wormhole / natural wormhole                         | 웜홀 / 자연 웜홀                                                   | `concept_wormhole`, `NATURAL_WORMHOLE_GALACTIC`                                                    |
| wormhole pair / mouth, end                          | 웜홀 쌍 / 웜홀 입구                                                | `concept_wormhole_pairs`; far end, partner → 반대쪽 입구                                           |
| gateway / hyper relay                               | 게이트웨이 / 초공간 중계기                                         | `concept_gateway`, `hyper_relay`; the setting is 버려진 게이트웨이 (`NUM_GATEWAYS`)                |
| L-Gate / L-Cluster                                  | L-게이트 / L-성단                                                  | `concept_l_gate`, `l_cluster_chain_title`                                                          |
| L-Gate outcome                                      | L-게이트 결과                                                      | 그레이 템페스트, L-드레이크, 데사누 조화체 (`NAME_Gray_Goo`, `NAME_Dessanu_Consonance`)            |
| shroud tunnel                                       | 장막 터널                                                          | `SHROUD_TUNNEL_GALACTIC`                                                                           |
| wayline / waystation / network                      | 중계 항로 / 중계 기지 / 중계 항로망                                | `concept_wayline`, `OUTLINER_WAYSTATIONS`                                                          |
| starbase / outpost / station                        | 항성 기지 / 전초 기지 / 기지                                       | `shipclass_starbase`, `starbase_outpost`, `STATION`; 채굴 기지, 연구 기지, 궤도 기지               |
| shipyard, module, building                          | 조선소, 모듈, 건물                                                 | `concept_shipyard`, `BUILDING`                                                                     |
| megastructure / stage                               | 거대 구조물 / 단계                                                 | `MEGASTRUCTURE`; "Stage 2" → 2단계, as `STAGE_TITLE`                                               |
| ring world / section, segment / quadrant / frame    | 링 월드 / 구획 / 사분면 / 뼈대                                     | `ring_world_2`, `ring_world_2_intermediate`                                                        |
| ruined, derelict, destroyed, damaged, restored      | 폐허가 된, 버려진, 파괴된, 손상된, 복구된                          | `ring_world_ruined`, `apoc.1.name`, `distar.158.name`; chips: 폐허, 버려짐, 파괴됨, 손상됨, 복구됨 |
| finished, complete (structure) / under construction | 완공 / 건설 중                                                     | `DISTRICT_UNDER_CONSTRUCTION`                                                                      |
| habitat / orbital / major orbital                   | 거주지 / 궤도 시설 / 대형 궤도 시설                                | `concept_habitat`, `habitat_major_orbital`                                                         |
| orbital ring                                        | 오비탈 링                                                          | `orbital_ring`                                                                                     |
| ambient object                                      | 배경 물체                                                          | debris, wrecks and other scenery. Not 환경                                                         |
| deposit / planet feature / blocker                  | 매장지 / 행성 특징 / 차단물                                        | `NUM_DEPOSITS_TRIGGER`, `DEPOSITS_TITLE`, `concept_blocker`; clear a blocker → 제거                |
| modifier / timed modifier                           | 보정치 / 기간제 보정치                                             | `concept_modifier`. Not 수정자                                                                     |
| district / district specialization                  | 지구 / 지구 특성화                                                 | `DISTRICT`. Earth is also 지구, see traps                                                          |
| terraforming, candidate                             | 테라포밍, 테라포밍 후보지                                          | `terraforming_candidate`                                                                           |
| habitable / uninhabitable                           | 거주 가능 / 거주 부적합                                            | `concept_habitable_world`, `UNINHABITABLE`                                                         |
| guaranteed habitable worlds                         | 거주 가능 행성 보장                                                | `FE_GUARANTEED_COLONIES`; in a sentence 보장된 거주 가능 행성                                      |
| anomaly / level                                     | 이상 현상 / 레벨                                                   | `concept_anomaly`                                                                                  |
| archaeological site, dig site                       | 고고학 현장                                                        | `ARCHAEOLOGICAL_SITE`; both English words                                                          |
| excavating / clue / survey                          | 발굴 중 / 단서 / 탐사                                              | `STAGE_IN_PROGRESS`, `ARC_CLUES`, `SURVEYED` = 탐사 완료                                           |
| nebula / turbulent / calm / cosmic storm            | 성운 / 격동하는 / 잔잔한 / 우주 폭풍                               | `turbulent_nebula`, `default_storm`; labels 격동, 잔잔함; storm devastation 폭풍 황폐도            |
| empire / country                                    | 제국 / 국가                                                        | `concept_empire`; 국가 only where the app means the save's `country` entry                         |
| AI empire, advanced start                           | AI 제국, 진보된 AI 제국                                            | `NUM_EMPIRES`, `NUM_ADVANCED_EMPIRES`                                                              |
| fallen / awakened empire                            | 몰락한 제국 / 각성한 제국                                          | `concept_fallen_empire`, `concept_awakened_empires`                                                |
| fallen empire kinds                                 | 물질주의, 정신주의, 외계종 혐오, 외계종 선호, 기계 지능, 군체 의식 | `ethic_*`, `machine_intelligence`, `hive_mind`                                                     |
| Holy Guardians                                      | 신성한 수호자                                                      | `personality_fallen_empire_spiritualist`                                                           |
| marauder / clan / clan home                         | 약탈자 / 씨족 / 씨족 본거지                                        | `gov_marauder_clans` = 약탈자 씨족; settings name 약탈자 제국                                      |
| nomad empire / caravaneers                          | 유랑 제국 / 대상단                                                 | `NUM_NOMAD_EMPIRES`, `caravaneers`                                                                 |
| pre-FTL (civilization), primitives                  | 초광속 이전 (문명)                                                 | `PRIMITIVES`; both English words, not 원시                                                         |
| enclave                                             | 엔클레이브                                                         | `sm_enclave_cat`; 무역상, 예술가, 큐레이터, 장막을 걷는 자, 인양단                                 |
| leviathan / guardian                                | 레비아탄 / 수호자                                                  | lair → 레비아탄 서식지                                                                             |
| holy world / Horizon Signal                         | 성지 행성 / 지평 신호                                              | `holy_planet`, akx.9000.name                                                                       |
| Contingency hub                                     | 컨틴전시 박멸 허브                                                 | `CRISIS_TYPE_CONTINGENCY`, `NAME_Sterilization_Hub_1`                                              |
| Cutholoid, Voidworm, Kaleidoscope                   | 쿠톨로이드, 공허충, 만화경                                         | `cutholoids_plural`, `voidworms_plural`, `situation_kaleidoscope`                                  |
| Junk Ratlings / Ratling / Legendary Leader          | 고철 케틀링 / 케틀링 / 전설적 지도자                               | `NAME_Ketlings`; the other two have no game text                                                   |
| precursor / region / event chain                    | 선구자 / 선구자 지역 / 이벤트 연쇄                                 | `precursors`, `concept_event_chain`                                                                |
| capital / home planet / home system                 | 수도 / 모성 / 모성계                                               | `CAPITAL`, `TRIGGER_HOME_PLANET`, precursor.100.name                                               |
| colony / colonised / pops / pop group               | 식민지 / 개척됨 / 팝 / 팝 그룹                                     | `COLONY`, `concept_pops`, `POP_GROUP_DETAILS_TITLE`                                                |
| colony designation                                  | 식민지 특화                                                        | `COLONY_DESIGNATION`. Not 지정 유형                                                                |
| age (pre-FTL)                                       | 시대                                                               | `stone_age` = 석기 시대. Not 연령                                                                  |
| sector / border / territory                         | 구역 / 국경 / 영토                                                 | `concept_sector`. 구역 is never "zone"; the map's border colour is 테두리                          |
| claim (a script gives a system)                     | 소유권                                                             | 영유권 (`concept_claims`) is the diplomatic claim; don't use it here                               |
| owner / controller / unowned                        | 소유자 / 통제자 / 소유자 없음                                      | `OWNER`, `TRIGGER_CONTROLLER`                                                                      |
| species / trait / origin                            | 종족 / 특성 / 기원                                                 | `concept_species`, `TRAIT_TITLE`, `ORIGIN`                                                         |
| fleet / ship / army / defence army                  | 함대 / 함선 / 지상군 / 방위군                                      | `concept_fleet`, `concept_army`, `defense_armies`                                                  |
| science, construction, colony, transport ship       | 과학선, 건설선, 개척선, 수송선                                     | `SCIENCE_SHIP`, `shipclass_constructor`, `COLONIZER`                                               |
| military power / hull, hit points                   | 군사력 / 선체, 선체 내구도                                         | `MILITARY_POWER_TIP`, `HULL`, `HITPOINTS`                                                          |
| **flag** (emblem)                                   | 깃발                                                               | `EMPIRE_FLAG`; emblem 문양, background 배경, 1차/2차 색상, 독립 지도 색상 (`USE_MAP_COLOR`)        |
| **flag** (script)                                   | 플래그                                                             | 성계 플래그, 행성 플래그, 전역 플래그                                                              |
| difficulty, scaling, crisis strength                | 난이도, 비례 난이도, 위기 강도                                     | `FE_DIFFICULTY`, `FE_SCALING_DIFFICULTY`, `FE_CRISES`                                              |
| mid-game / end-game / victory year                  | 중반 / 종반 / 승리 연도                                            | `FE_MID_GAME`, `FE_END_GAME`, `FE_VICTORY`                                                         |
| galaxy shape / size                                 | 은하 형태 / 은하 크기                                              | 타원형, 나선형, 고리형, 바큇살형; 초소형, 소형, 중형, 대형, 초대형 (`tiny`…`huge`)                 |
| Sol / Earth / UNE / Commonwealth of Man             | 태양계 / 지구 / 지구 국제 연합 / 인류 연방                         | `sol_system_initializer_NAME`, `EMPIRE_DESIGN_humans1`, `…humans2`                                 |
| Lost Colony, Broken Shackles, Deneb, Alpha Centauri | 잃어버린 식민지, 부서진 족쇄, 데네브, 알파 센타우리                | `origin_lost_colony`, `origin_broken_shackles`                                                     |
| Ironman                                             | 철인 모드                                                          | `FE_IRONMAN`                                                                                       |
| mod / submod / DLC / playset                        | 모드 / 하위 모드 / DLC / 플레이 세트                               | `MATCHMAKING_SERVER_MOD`, `PDX_SDK_ERROR_86`                                                       |
| Steam Workshop / Steam Cloud                        | Steam 창작마당 / Steam 클라우드                                    | Steam's own name; `AUTOSAVE_TO_CLOUD_NOCLOUD`                                                      |
| save (noun) / save (verb) / autosave                | 저장 게임 / 저장 / 자동 저장                                       | `FRONT_SAVE_GAMES`, `SAVE`, `AUTOSAVE_LABEL`                                                       |
| scenario / static galaxy scenario                   | 시나리오 / 고정 은하 시나리오                                      | `FRONT_SCENARIOS`                                                                                  |
| new game / day one                                  | 새 게임 / 첫날                                                     | `FRONT_START`; the chip "day 1" → 1일 차                                                           |
| leader / ruler / heir / envoy                       | 지도자 / 통치자 / 후계자 / 사절                                    | `LEADER`, `ruler`, `HEIR`, `concept_envoy`                                                         |
| leader class / rank                                 | 지도자 등급 / 등급 이름 그대로                                     | `concept_leader_class`; the one class that is 등급. A leader's "class" alone is 등급 too           |
| leader trait: destiny, veteran, negative, positive  | 운명 특성, 베테랑 특성, 부정적 특성, 긍정적 특성                   | `paragon_leader_trait`, `SPECIES_MOD_NEGATIVE_TRAITS`; veteran class 베테랑 등급                   |
| hire / dismiss (a leader)                           | 고용 / 해임                                                        | `HIRE_LEADER`, `DISMISS_LEADER`. Dismiss on a notice is 닫기                                       |
| posting, post                                       | 배정                                                               | `ASSIGNMENT`; no posting 배정되지 않음                                                             |
| paragon / Gray                                      | 파라곤 / 그레이                                                    | `CLASS_TIER_RENOWNED`, `NAME_Gray`; the DLC stays Galactic Paragons                                |
| government / authority / civic / ethic              | 정부 / 정부 체제 / 사회 제도 / 윤리관                              | `GOVERNMENT`, `concept_authority`, `concept_civic`, `concept_ethics`                               |
| council seat, position / reform                     | 평의회 의석 / 개혁                                                 | `COUNCIL_VIEW_UNLOCK_COUNCILOR_HEADER`, `REFORM`                                                   |
| gestalt / Wilderness / individualist machine        | 게슈탈트 / 광야 공생군 / 개인주의 기계                             | `origin_wilderness`, `galcom_individual_machine`                                                   |
| subspecies / base species / founder species         | 아종 / 기본 종족 / 창립 종족                                       | `INHERITS_PARENT_RIGHTS`, `FOUNDER_SPECIES`                                                        |
| habitability / climate preference                   | 거주 적합도 / 기후 선호도                                          | `HABITABILITY`; not 거주 가능, which is habitable                                                  |
| tomb world / pre-sapient                            | 죽은 행성 / 준지성체                                               | `pc_nuked`, `PRESAPIENT`                                                                           |
| astral rift / psionic aura                          | 아스트랄 균열 / 사이오닉 오라                                      | `ASTRAL_RIFT`, `PSIONIC_AURA`                                                                      |
| zone (of a colony)                                  | 지구 특성화                                                        | the save's `zones`; the same thing as district specialization                                      |
| AI aggressiveness, naval capacity, command limit    | AI 호전성, 함대 수용력, 지휘 한계치                                | `FE_AGGRESSIVENESS`, `NAVY_SIZE_TITLE`, `COMMAND_LIMIT`                                            |
| early / mid / late (cosmic storms), cooldown        | 초반 / 중반 / 종반, 쿨다운                                         | `FE_COSMIC_STORM_LATE_GAME_SPAWN_MAX_CAP`; not 후반                                                |

### 모드와 스크립트

| English                                          | 번역                                           | 참고                                                                         |
| ------------------------------------------------ | ---------------------------------------------- | ---------------------------------------------------------------------------- |
| initializer                                      | 이니셜라이저                                   | no game word. Not 초기화, which is Reset. Initializer keys → 이니셜라이저 키 |
| script / scripted effect / on action             | 스크립트 / 스크립트 효과 / on_action           | keep `on_action`. Event 이벤트, event target 이벤트 대상, condition 조건     |
| shared script                                    | 공유 스크립트                                  | not 공용, which is the Enabled seat                                          |
| key / value / header / block / statement / entry | 키 / 값 / 헤더 / 블록 / 구문 / 항목            | keyboard key: 키 too; name it, as in Esc 키                                  |
| spawn (a thing appears)                          | 생성                                           | the game's settings tooltips; spawn chance 생성 확률                         |
| spawn (an empire starts)                         | 시작                                           | "An empire that spawns here" → 이곳에서 시작하는 제국                        |
| spawn point / spawn marker / spawn weight        | 시작 지점 / 시작 표식 / 시작 가중치            | weighted → 가중치 적용                                                       |
| seat                                             | 자리                                           | the same place as 시작 지점, seen as a slot for one empire. Not 좌석         |
| Sol seat / UNE seat                              | 태양계 자리 / 지구 국제 연합 자리              | the trait "Reserved Spawn Sol" stays English                                 |
| reserved seat / 1st Player / Enabled             | 예약 자리 / 1번 플레이어 / 공용                | Enabled means any empire may take it, so not 활성화                          |
| starting position / starting system              | 시작 위치 / 시작 성계                          | `STARTING_SYSTEM`                                                            |
| usage odds, "How often" / usage                  | 등장 빈도 / 용도                               | the key `usage_odds` stays; scaled chance 은하 크기 비례 확률                |
| roll (picked at random)                          | 무작위로 정하다                                | reroll, roll again → 다시 뽑기; "Can roll" → 나올 수 있음; shuffle → 섞기    |
| placer, placed by                                | 배치 주체                                      | the game, the mod, Galaxy Forge                                              |
| zone (fallen empire zone)                        | 몰락한 제국 영역                               | fit zones → 영역 맞추기                                                      |
| anchor                                           | 기준 성계                                      | the system a zone is measured from                                           |
| link / unlink / connection                       | 연결 / 연결 해제 / 연결                        | a web link is 링크                                                           |
| ordinary, plain, regular, normal system          | 일반 성계                                      | one Korean word for all four                                                 |
| unique / special system / layout                 | 고유 성계 / 특수 성계 / 배치                   | `PLANET_UNIQUE_BUILDING`, `FLAG_CATEGORY_paradox`                            |
| arrangement (of a system's stars)                | 항성 배치                                      | Arrange (the tool) is 배열                                                   |
| entity / field / raw / definition / localisation | 엔티티 / 필드 / 원본 값 / 정의 / 현지화 텍스트 | validator, validating → 검사, 검사 중                                        |

### 앱

| English                                         | 번역                                              | 참고                                                                                                       |
| ----------------------------------------------- | ------------------------------------------------- | ---------------------------------------------------------------------------------------------------------- |
| File, Edit, View, Help                          | 파일, 편집, 보기, 도움말                          | Windows                                                                                                    |
| Open, Open recent, Save, Save as                | 열기, 최근 파일 열기, 저장, 다른 이름으로 저장    |                                                                                                            |
| Close, Cancel, OK, Apply, Continue, Done        | 닫기, 취소, 확인, 적용, 계속, 완료                | `CLOSE`, `CANCEL`, `OK`                                                                                    |
| Undo, Redo, undo step                           | 실행 취소, 다시 실행, 실행 취소 단계              | "One step to undo." → 한 번에 실행 취소할 수 있습니다.                                                     |
| Add, Remove, Delete                             | 추가, 제거, 삭제                                  | `ADD`, `REMOVE`, `DELETE`; the English pair is deliberate                                                  |
| Cut / Copy / Paste                              | 잘라내기 / 복사 / 붙여넣기                        | for planets. Cut a lane → 끊기                                                                             |
| Discard, Overwrite, Load, Reload                | 버리기, 덮어쓰기, 불러오기, 다시 불러오기         | `OVERWRITE_DESIGN`, `MAIN_LOAD`. Not 로드                                                                  |
| Select, Deselect, Select all, Clear (selection) | 선택, 선택 해제, 모두 선택, 선택 해제             | `SELECT_ALL`, `DESELECT`                                                                                   |
| Reset, Default, Custom, Random, Show, Hide      | 초기화, 기본값, 사용자 지정, 무작위, 표시, 숨기기 | `SETTINGS_RESET`, `RANDOM`                                                                                 |
| Inspector / dock / tool strip                   | 인스펙터 / 사이드 패널 / 도구 모음                | tabs: 개요, 스크립트, 내용, 항로, 데이터, 소스                                                             |
| layer / overlay / legend                        | 레이어 / 오버레이 / 범례                          |                                                                                                            |
| brush / density / spacing / strength            | 브러시 / 밀도 / 간격 / 세기                       | sparse, dense → 낮음, 높음; Spread, gather → 벌리기, 모으기                                                |
| selection / lasso                               | 선택 항목 / 올가미                                | "the selected systems" → 선택한 성계                                                                       |
| shape tool / Arrange / outline / preset         | 도형 도구 / 배열 / 윤곽 / 프리셋                  | galaxy shape is 형태, a drawn shape is 도형                                                                |
| symmetry / mirror / n-fold rotation             | 대칭 / 좌우·상하 대칭 / {n}방향 회전 대칭         |                                                                                                            |
| history / changes                               | 기록 / 변경 내역                                  | unsaved changes → 저장하지 않은 변경 사항                                                                  |
| issue / error / warning / info                  | 문제 / 오류 / 경고 / 정보                         | `ERROR`. Not 쟁점                                                                                          |
| user guide / preview / backup, snapshot         | 사용 설명서 / 미리 보기 / 백업                    |                                                                                                            |
| points of interest / landmark                   | 관심 지점 / 랜드마크                              | `curator_poi_title`, `NOMAD_EXPLORATION_GALACTIC_LANDMARK`                                                 |
| pin / pinned search / unpin                     | 고정 / 고정한 검색 / 고정 해제                    |                                                                                                            |
| height (system) / flat / tilt                   | 높이 / 평평함 / 기울이기                          | raise, lower, smooth 높이기, 낮추기, 다듬기; ripple, dome, crater 물결, 돔, 분화구; crest, trough 마루, 골 |
| Isolate / Prevent / Allow (lane)                | 고립 / 금지 / 허용                                | 항로 금지: the game may not make one there. Not 차단, which is the blocker's word                          |
| lock to (a body) / unlock                       | 고정 / 고정 해제                                  | not 잠금                                                                                                   |
| reset length, normalise                         | 길이 초기화                                       | one word for both                                                                                          |
| Prepare for a new game / Export as scenario     | 새 게임 준비 / 시나리오로 내보내기                | not carried over → 옮기지 못한 항목                                                                        |
| component, piece / island                       | 연결 그룹 / 분리된 그룹                           | Join islands → 분리된 그룹 잇기                                                                            |
| lanes out / in (Arrange's status line)          | 항로 제거 / 추가                                  | the lanes it cuts and adds, not a direction                                                                |
| game data / install (noun) / install (verb)     | 게임 데이터 / 설치 폴더 / 설치                    | "Locate Stellaris..." → Stellaris 위치 지정...; model 모델, look and skin 외형                             |
| click, right-click, double-click, drag, hover   | 클릭, 우클릭, 더블클릭, 드래그, 마우스를 올리다   | the game's words; tick/untick → 체크/체크 해제                                                             |
| My systems / saved system                       | 내 성계 / 저장한 성계                             | Save to My systems → 내 성계에 저장                                                                        |
| landscape (of a planet)                         | 풍경                                              | the picture on its screen; look is 외형                                                                    |
| override (game data)                            | 재정의                                            |                                                                                                            |
| Territory (the tool) / mark / Confirm           | 영토 / 표시 / 확정                                |                                                                                                            |
| give away, hand over (a system)                 | 넘기기 / 양도                                     | 양도 in the history                                                                                        |
| Survey, Unsurvey, Reveal (map knowledge)        | 탐사 처리, 탐사 취소, 공개                        | an edit to the save, so not bare 탐사                                                                      |
| restore / replaced (a backup)                   | 복원 / 교체됨                                     |                                                                                                            |
| turned off (an edit)                            | 꺼져 있음                                         |                                                                                                            |
| report a bug / bug report                       | 버그 신고 / 신고                                  | not 보고                                                                                                   |
| crash (the app / the game)                      | 비정상 종료 / 충돌                                |                                                                                                            |

## 4. 번역하지 않는 것

- 제품과 모드 이름: Stellaris, Galaxy Forge, Stellaris Galaxy Forge, Paint a Galaxy (PaG), Reserved Spawns, Local Cluster, Steam, GitHub, Paradox. "the Paint a Galaxy mod" → Paint a Galaxy 모드. Not 스텔라리스.
- The trait names "Reserved Spawn: {trait}" and "Reserved Spawn Sol" stay English in quotes, because the player must find them in the empire editor. Seat letters A~Z and Alpha~Omega stay too.
- DLC names stay English, as in the game's Korean text.
- The game's own settings named in a sentence take the game's Korean in single quotes: '몰락한 제국', '약탈자 제국', '초광속 이전 문명', '웜홀 쌍', '거주 가능 행성 보장', '위기 강도' 설정.
- 파일명, 경로, 확장자: .sav, gameDataPath, map/setup_scenarios. Code in backticks keeps its backticks.
- 스크립트 키, 플래그 이름, 이벤트 번호 (distar.8000), scopes (prev, from, this, root), and `yes`/`no` where the text describes the file (`galaxy.header.note_random_hyperlanes`). Yes/No as an answer is 예/아니요.
- 키보드: Ctrl, Shift, Alt, Enter, Esc, Tab, Home, WASD as written. Arrows → 방향키, Up/Down → 위/아래 방향키, wheel → 휠, middle-drag → 휠 버튼 드래그, Shift+click → Shift+클릭.
- Symbols ↑ ↗ ↕ ⚠ ✓ ☆ ✂ ⟳ stay. Phy/Soc/Eng → 물리/사회/공학.

## 5. 함정

1. **The glossary tool's suggestions.** It also matches ship names and event text: orbit 오빗, issue 쟁점, class 등급, body 신체, draw 무승부, strength 힘. Follow the tables above.
2. **orbit + number is a radius.** "orbit 120 at 45°" → 궤도 120, 각도 45°. Never 120번째 궤도 or 궤도 120개.
3. **지구 is both Earth and a district.** Write 행성 지구 where a district is also in play; "Blocks {n} districts" → 지구 {n}개 차단.
4. **station.** `counts.station` counts waystations on the map and mining or research stations when a planet moves, so it is 기지 {n}개, which fits both. Write 중계 기지 only where the key is about waylines alone.
5. **save.** The noun (`edits.documents.save_label`) is 저장 게임; the command is 저장. "Edit as save" → 저장 게임으로 편집.
6. **cut.** A lane 끊기, a planet 잘라내기. "cut {systems} off from the rest" → 나머지와 끊어짐.
7. **clear.** Clear the selection 선택 해제; the initializer or a list 지우기; a blocker 제거; a system 비우기; "keep the ring clear", "clear of the ring" → 고리 안을 비워 두다 / 고리 밖으로.
8. **draw.** "Draws the starting positions again" → 시작 위치를 다시 뽑습니다; "it draws its own" (hyperlanes) → 게임이 직접 생성; "the map draws" → 지도에 표시.
9. **fit.** Fit all → 전체 맞춤; Fit zones → 영역 맞추기; a class that fits its orbit → 궤도에 맞는 유형; "Only {fit} of {n} systems fit" → 들어갈 수 있는 수.
10. **drop, release, take.** "Esc drops it" → Esc로 취소; "release on a system" → 성계 위에서 놓기; "drop it on a planet" → 행성 위에 놓기. "takes no added planet" means it doesn't accept one.
11. **star and points as shapes.** In `shapes.*`, Star → 별, its points → 꼭짓점, Swirl → 소용돌이, Band → 두께, Arc → 호, Roundness → 둥근 정도, Hollow → 속이 빈. In `shapes.option.stars` it is 항성.
12. **ring.** 고리 (planet, shape), 링 월드, 고리형 (galaxy shape), 원 (highlight: "{n} ringed on the map" → 지도에 원으로 표시 {n}개), and the edge of a system you drag a lane from → 테두리.
13. **height.** Of a system 높이; of a rectangle 세로, with 가로 for width.
14. **home.** Home system 모성계; marauder home 본거지; Home in `galaxy.next.fit` is the key; "no home" in the empire list → 모성계 없음; `file.export.category_home` → 모성계.
15. **games.** "Some games have this planet and some don't." → 이 행성은 게임에 따라 있을 수도 있고 없을 수도 있습니다. "The game places" is Stellaris itself: 게임이 배치합니다.
16. **This one, these {n}** in `prepare.*.keep`: name the thing from the row's label (이 성계 {n}개는…), as bare 이것 reads badly.
17. **Cut-down labels** in `file.details`: Advanced → 진보된 AI 제국, Fallen → 몰락한 제국, Scaling → 비례 난이도, Habitable → 거주 가능 행성.
18. **plain.** `fields.edit_key.text` plain text means text without a box: 상자 없는 글자는 정보, not 일반 텍스트. "Plain" scenario → 일반 시나리오.
19. **left.** "{n} left out" → {n}개 제외; "{n} systems left" (a nebula) → 성계 {n}개 이탈; "{n} days left" → {n}일 남음; "90° left" → 왼쪽으로 90°.
20. **assumed** → 추정 (a guess the app makes), not 가정된. **level**: 레벨 for anomalies and starbases. **in use** → 사용 중. **reach** (scripts that reach this system) → 이 성계에 영향을 주는 스크립트.
