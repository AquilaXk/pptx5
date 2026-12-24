# pptx5 순수 코어 엔진 100% 기능·렌더링·작성 패리티 및 72,275 LOC 마스터 플랜

`pptx5` 순수 코어 엔진(`crates/*/src/` 및 `web/*.ts`, 테스트·예제·문서 전면 제외)을 현재 실측 **43,275 LOC**에서 단일 최대 레퍼런스 코어 엔진인 `aiden0z/pptx-renderer` `src/`(**71,193 LOC**) 및 6대 퍼미시브 레퍼런스 엔진의 중복 제거 기능 합집합과 동일한 **72,275 순수 코어 LOC** 규모로 확장해 렌더링·DOM 읽기와 쓰기·차트·수식·SmartArt·3D·애니메이션·인터랙티브 에디터 전 영역 100% 패리티를 달성하는 10단계 원자적 PR 실행 계획이다.

## 1. 착지 순서 및 PR 의존성 그래프

전체 작업은 `CORE-PR-1`부터 `CORE-PR-10`까지 10개 원자적 PR로 구성한다. 하위 데이터 모델이나 코어 트레이트를 공유하지 않는 독립 렌더링·수식·애니메이션 슬라이스는 `trunk`에서 병렬 분기할 수 있으며 공개 API나 상위 익스포터가 하위 모델에 의존하는 슬라이스만 순차 적층한다.

1. **착지 순서**: `CORE-PR-1` -> `CORE-PR-2` -> `CORE-PR-3` -> `CORE-PR-4` -> `CORE-PR-5` -> `CORE-PR-6` (**리뷰 게이트**) -> `CORE-PR-7` (**리뷰 게이트**) -> `CORE-PR-8` -> `CORE-PR-9` -> `CORE-PR-10` (**리뷰 게이트**)
2. **trunk 독립 분기 가능 PR**: `CORE-PR-1`, `CORE-PR-2`, `CORE-PR-3`, `CORE-PR-4`, `CORE-PR-5`, `CORE-PR-6`, `CORE-PR-8` (각각 서로 다른 크레이트 서브모듈을 편집하거나 독립 파일로 분리되어 병렬 작업 후 순서대로 리베이스 가능)
3. **선행 PR 의존 적층 PR**:
   - `CORE-PR-7`은 `CORE-PR-5`(3D·복합 차트 모델) 및 `CORE-PR-6`(`SlideMasters`/`SlidePlaceholders`/`GroupShapes` DOM 계층)에 의존한다.
   - `CORE-PR-9`는 `CORE-PR-1`..`CORE-PR-5`(렌더링·벡터 경로) 및 `CORE-PR-8`(52종 전환·완전 SMIL 타임라인)에 의존한다.
   - `CORE-PR-10`은 `CORE-PR-6`, `CORE-PR-7`, `CORE-PR-8`, `CORE-PR-9`의 `pptx5-wasm` ABI 확장에 의존한다.

```mermaid
graph TD
  T["trunk (순수 코어 43,275 LOC / 평균 패리티 90.491%)"]
  P1["CORE-PR-1: 배경 FillStyle 셰이더 + 78종 내장 표 스타일 (+2,400 -> 45,675 LOC)"]
  P2["CORE-PR-2: 40종 WordArt 곡선 워프 + GPOS 커닝 + 1.19x 줄간격 (+2,800 -> 48,475 LOC)"]
  P3["CORE-PR-3: 62카메라·27조명 3D 투영·돌출 + 14종 Blip 픽셀 필터 (+2,900 -> 51,375 LOC)"]
  P4["CORE-PR-4: SmartArt layoutDef 제약 엔진 + 22종 OMML + EMF/WMF 완결 (+2,600 -> 53,975 LOC)"]
  P5["CORE-PR-5: 3D 차트 5종 + ofPie + dateAx + numFmt + 추세선·오차막대 (+3,600 -> 57,575 LOC)"]
  P6["CORE-PR-6 [리뷰 게이트]: python-pptx DOM 1부 Masters/Placeholders/Groups (+3,400 -> 60,975 LOC)"]
  P7["CORE-PR-7 [리뷰 게이트]: python-pptx·PptxGenJS 73종 차트·표·섹션·문서 파트 (+3,500 -> 64,475 LOC)"]
  P8["CORE-PR-8: PPTX2HTML 완전 SMIL 런타임 + 52종 전환 + Morph 단어/문자 (+2,700 -> 67,175 LOC)"]
  P9["CORE-PR-9: ODF 1.2 벡터 .odp + 독립 .html 플레이어 + 전문 검색 인덱스 (+2,300 -> 69,475 LOC)"]
  P10["CORE-PR-10 [리뷰 게이트]: PptxGenJS 호환 TS SDK + PPTXjs v2 에디터·어댑터 (+2,800 -> 72,275 LOC)"]

  T --> P1
  T --> P2
  T --> P3
  T --> P4
  T --> P5
  T --> P6
  T --> P8
  P5 --> P7
  P6 --> P7
  P1 --> P9
  P2 --> P9
  P3 --> P9
  P4 --> P9
  P5 --> P9
  P8 --> P9
  P7 --> P10
  P9 --> P10
```

## 2. 6대 레퍼런스 엔진 대 `pptx5` 순수 코어(`src/`) LOC 전수 실측 대조표

모든 수치는 `git clone --depth 1`로 가져온 최신 커밋에서 `tests/`, `spec/`, `demos/`, `examples/`, `docs/`, `dist/`, `legacy/`, 서드파티 벤더 번들(`jszip`, `d3`, `pptxjs-tinycolor` 등)을 완전히 걷어내고 측정한 1자(First-Party) 순수 코어 엔진 `src/` 라인 수다.

| 엔진 저장소 (라이선스·버전) | 순수 코어 경로 | 코어 파일 수 | 전체 코어 `src/` LOC | 수작업 코어 LOC (자동생성 테이블 제외) | 핵심 강점 및 `pptx5`가 흡수할 미구현 격차 |
| :--- | :--- | ---: | ---: | ---: | :--- |
| `aiden0z/pptx-renderer` (Apache-2.0, v1.4.0) | `src/` | 80 | **71,193** | 37,170 | 62종 카메라·27종 조명 `Shape3DRenderer`(`2,608` LOC), 78종 내장 `predefinedTableStyles`(`806` LOC), 차트 후처리·데이터표·복합 라벨(`5,728` LOC), `TextSearch`(`437` LOC) |
| `scanny/python-pptx` (MIT, v1.0.2) | `src/pptx/` | 101 | **27,830** | 27,830 | `SlideMasters`/`SlideLayouts`/`SlidePlaceholders` 상속·복제 DOM, `GroupShapes` 재귀 트리, 73종 `XL_CHART_TYPE` XML/XLSX 작성기, `ActionSetting`, BST `fit_text` |
| `meshesha/PPTXjs` (MIT, v2.0.0) | `src/` (`tinycolor`·`legacy` 제외) | 44 | **19,751** | 19,751 | 브라우저 인터랙티브 `PptxEditor`(`778` LOC, 드래그·8핸들 리사이즈·인라인 편집·z-order), `draw:custom-shape` 기반 완전 `.odp` 익스포터(`816` LOC), React/Vue/WebComponent 어댑터 |
| `g21589/PPTX2HTML` (MIT, HEAD) | `src/` | 47 | **14,830** | 14,830 | 네이티브 `dgm:layoutDef` SmartArt 제약·알고리즘 엔진(`1,066` LOC), 40종 `textwarps.js`, 35+ EMF / 25+ WMF 레코드(`797` LOC), 52종 전환·완전 SMIL·`#ppt_x` 수식 런타임(`2,285` LOC) |
| `gitbrent/PptxGenJS` (MIT, v4.0.1) | `src/` | 10 | **10,125** | 10,125 | 고수준 TypeScript 선언형 슬라이드·표·차트·미디어 작성 SDK, 다중 축 콤보 차트 작성기, HTML `tableToSlides` 파서, 마스터 플레이스홀더 자동 바인딩 |
| `pipipi-pikachu/pptxtojson` (MIT, v3.0.3) | `src/` | 21 | **10,114** | 5,584 | 16종 이상 OMML 2D 수식 조판(`limLow`, `limUpp`, `groupChr`, `eqArr`, `acc` 12종 발음 구별 기호, `borderBox`), 배경 `gradFill`/`pattFill` CSS/SVG 추출, 정밀 텍스트 인셋 보정 |
| **6대 레퍼런스 단순 합산 / 중복 제거 합집합** | `src/` 전체 | 303 | **153,843** | **115,290** | 중복된 ZIP/XML 파서 6벌과 187종 도형 테이블 4벌을 단일 소스로 통합한 순수 기능 합집합 규모는 **약 71,500~73,000 코어 LOC** |
| **`pptx5` 현재 베이스라인 (실측)** | `crates/*/src/` + `web/` | **49** | **43,275** | **43,275** | `cargo test` 1,579개 통과, 109슬라이드 LibreOffice 96 DPI 평균 **90.491%** / 중앙값 **95.000%**, 270.1 FPS WASM 증분 타일 렌더러 (`tests/`·`examples/` 35,536 LOC 별도) |
| **`pptx5` 목표 (`CORE-PR-1`..`10` 완료 시)** | `crates/*/src/` + `web/` | **86** | **72,275** | **72,275** | 테스트·주석 부풀리기 없이 순수 코어 `src/`만으로 **+29,000 LOC** 실구현 추가, `pptx-renderer`(71,193 LOC)와 동급 규모 및 109슬라이드 평균 **98.5% 이상** 픽셀 패리티 |

## 3. `pptx5` 크레이트별 순수 코어 `src/` LOC 배분 원장

| 크레이트 / 워크스페이스 경로 | 현재 파일 수 | 현재 코어 LOC | 추가 코어 LOC | 목표 파일 수 | 목표 코어 LOC | 새로 들어가는 핵심 코어 서브시스템 |
| :--- | ---: | ---: | ---: | ---: | ---: | :--- |
| `crates/pptx5-opc/src/` | 2 | 1,316 | +350 | 3 | **1,666** | 암호화되지 않은 OLE 컴파운드 스트림(`EmbeddedPackagePart`) 리더·라이터, 미디어 MIME 매니페스트 확장 |
| `crates/pptx5-xml/src/` | 2 | 782 | +450 | 3 | **1,232** | ECMA-376 전체 파트(`tableStyles`, `dgm:*`, `p14:*`, `p15:*`, `cmLst`, `custShowLst`) 스키마 시퀀스 직렬화 테이블 |
| `crates/pptx5-model/src/` | 8 | 7,770 | +4,100 | 13 | **11,870** | 78종 내장 Office 표 스타일 레지스트리, 62종 3D 카메라·27종 조명·12종 베벨 모델, 22종 OMML AST, 73종 `XlChartType`·`numFmt`·추세선·오차막대, 섹션·댓글·액션 모델 |
| `crates/pptx5-geom/src/` | 8 | 3,784 | +2,500 | 11 | **6,284** | 40종 ECMA-376 WordArt `a:prstTxWarp` 베지어 엔벨로프·이중 가이드 경로 평가기, 3D 돌출 측면 폴리곤 메시 생성기 |
| `crates/pptx5-layout/src/` | 10 | 6,999 | +3,900 | 14 | **10,899** | SFNT `kern` 및 OpenType `GPOS` 페어 커닝, Office `1.19x` 폰트 메트릭 줄간격·수직 인셋 축소기, 곡선 경로 글리프 워핑 배치기, 22종 OMML 수식 조판 완결, BST `fit_text`, 네이티브 SmartArt `dgm:layoutDef` 제약·알고리즘 엔진 |
| `crates/pptx5-query/src/` | 3 | 5,362 | +2,800 | 6 | **8,162** | 등각·원근 3D 차트 5종(`bar3D`, `line3D`, `area3D`, `pie3D`, `surface3D`), `ofPieChart`, `dateAx` 달력 축, Excel `numFmt` 포매터, `c:dTable` 데이터표, 다항·지수·로그·이동평균 추세선 솔버, 전문 검색 인덱스(`TextSearch`) |
| `crates/pptx5-raster/src/` | 5 | 5,907 | +3,600 | 9 | **9,507** | 슬라이드 배경 `FillStyle` 셰이더(`gradFill`/`pattFill`/`blipFill`), 48종 패턴 비트보드 DPI 보정, 3D 법선 맵 람베르트·스페큘러 조명 래스터라이저, 14종 `a:blip` 픽셀 필터 파이프라인, EMF 35+ / WMF 25+ GDI 레코드(`WMFC` 포함) 완결 |
| `crates/pptx5-engine/src/` | 9 | 9,805 | +8,100 | 18 | **17,905** | `python-pptx` 100% 호환 DOM 컬렉션(`SlideMasters`, `SlideLayouts`, `SlidePlaceholders`, `GroupShapes`, `Table` 행·열 CRUD, 73종 차트·다중 시트 `.xlsx` 동기화, HTML 표 파서), 52종 전환·완전 SMIL 런타임, ODF 1.2 벡터 `.odp` 및 독립 `.html` 플레이어 |
| `crates/pptx5-wasm/src/` | 1 | 891 | +700 | 2 | **1,591** | DOM 읽기·쓰기·에디터 히트테스트·변형·검색·애니메이션 시크 C-ABI 및 바이너리 커맨드 브리지 |
| `web/` | 1 | 659 | +2,500 | 7 | **3,159** | `PptxGenJS` 1대1 호환 TypeScript 작성 SDK(`pptx5-sdk.ts`), `PPTXjs` v2 인터랙티브 캔버스·DOM 에디터(`pptx5-editor.ts`), Web Component / React / Vue 어댑터 |
| **순수 코어 합계** | **49** | **43,275** | **+29,000** | **86** | **72,275** | `tests/` 및 `examples/` 라인 수 0줄 산입, 주석 부풀리기 0줄(`no-comments` 강제) |

## 4. 최저 패리티 슬라이드 실측 병목 진단 및 PR 매핑

109개 LibreOffice 96 DPI 벤치마크 슬라이드 중 `within16` 일치율이 85% 미만인 슬라이드의 원본 XML을 전수 대조한 결과 근본 원인은 다음 6가지로 귀결되며 `CORE-PR-1`..`CORE-PR-5`에서 직접 해결한다.

1. **`Sample_12#slide4`(`15.66%`), `objects#slide9`(`35.63%`), `objects#slide8`(`63.28%`), `Sample_12#slide5`(`67.46%`)**: `crates/pptx5-engine/src/lib.rs:312`의 `ResolvedSlide.background`가 `RgbColor` 단일 색상으로 축소되어 `<p:bg>` 내부의 `<a:gradFill>`(선형·원형 경로 그라데이션)과 `<a:pattFill>` 배경이 단색으로 뭉개진다 -> **`CORE-PR-1`**에서 `SlideBackgroundShader(FillStyle)`로 전면 교체.
2. **`drawing#slide8`(`59.79%`)**: 48종 `<a:pattFill>` 타일의 96 DPI 전경·배경 비트 극성 및 8×8 비트보드 스케일링 오차 -> **`CORE-PR-1`**에서 LibreOffice·Office 레퍼런스 비트마스크와 1대1 정렬.
3. **`Sample_12#slide11`(`59.40%`)**: 비디오 프레임(`media2.mp4` + `image16.png`)의 `noChangeAspect="1"` 및 `a:srcRect` 크롭·종횡비 박스 매핑 오차 -> **`CORE-PR-3`**에서 미디어·이미지 종횡비 크롭 파이프라인 정밀 보정.
4. **`Sample_12#slide5`·`#slide6`(`67.46%`, `67.11%`)**: `ppt/tableStyles.xml`에 인라인 정의 없이 내장 GUID만 참조하는 표 스타일 폴백 누락 + `<a:scene3d>` 카메라 원근 투영 및 `<a:sp3d>` 3D 베벨 조명 부재 -> **`CORE-PR-1`**(78종 내장 표 스타일) 및 **`CORE-PR-3`**(3D 카메라·조명 메시)에서 해결.
5. **`text#slide7`(`78.33%`)**: `"WordArt warps"` 40종 `<a:prstTxWarp>` 곡선 텍스트 변형 미적용 -> **`CORE-PR-2`**에서 40종 베지어 워프 엔진으로 해결.
6. **`sample#slide11..17`(`74.03%..87.41%`), `chart-and-complex#slide1`(`86.33%`)**: 3D 차트 돌출(`bar3D`, `pie3D`, `line3D`, `surface3D`), `ofPieChart`, Excel `numFmt` 숫자 서식(`#,##0`, `0.0%`), `c:dTable` 데이터표, `<a:fld>` 슬라이드 번호·날짜 치환 및 `1.19x` 메트릭 줄간격 격차 -> **`CORE-PR-2`** 및 **`CORE-PR-5`**에서 완결.

## 5. 원자적 PR 상세 실행 체크리스트 (`CORE-PR-1` .. `CORE-PR-10`)

### CORE-PR-1. 슬라이드 배경 `FillStyle` 셰이더, 48종 패턴 DPI 보정, 78종 내장 Office 표 스타일 레지스트리 (+2,400 코어 LOC -> 누적 45,675 LOC)

- [ ] **선행 의존성 (`Depends on`)**: `trunk` (독립 분기 가능)
- [ ] **편집 대상 코어 파일 (`Files edited`)**:
  - `crates/pptx5-model/src/predefined_table_styles.rs` (신규, 약 1,150 LOC)
  - `crates/pptx5-model/src/table_smartart.rs`
  - `crates/pptx5-model/src/fills_strokes.rs`
  - `crates/pptx5-raster/src/background_shader.rs` (신규, 약 750 LOC)
  - `crates/pptx5-raster/src/lib.rs`
  - `crates/pptx5-engine/src/lib.rs`
  - `crates/pptx5-engine/src/svg_writer.rs`
- [ ] **구현할 단일 핵심 변경 (`One change built`)**: `ResolvedSlide.background`와 `SlideContextData`를 단일 `RgbColor`에서 완전한 `FillStyle`(`Solid`, `LinearGradient`, `PathGradient` circle/rect/shape, `Pattern` 48종, `Blip` stretch/tile/srcRect, `GroupInherited`)로 승격하고 `BackgroundShader::rasterize_slide_bg` 및 SVG `<linearGradient>`/`<radialGradient>`/`<pattern>` 배경 출력기를 연결한다. 동시에 48종 `PresetPattern` 8×8/16×16 비트마스크의 96 DPI 타일 스케일과 전경·배경 극성을 교정하고 `ppt/tableStyles.xml`이 비어 있거나 GUID만 있을 때 즉시 해석되는 Office 표준 78종 내장 `PredefinedTableStyleRegistry`(`ThemedStyle1Accent1`..`DarkStyle2Accent5Accent6`)를 내장한다.
- [ ] **관찰 가능한 결과 (`Result you see`)**: 그라데이션·패턴 슬라이드 배경과 내장 GUID 표가 단색 폴백 없이 원본 색상·줄무늬·헤더 강조 그대로 렌더링되어 `Sample_12#slide4`(`15.66%`), `objects#slide9`(`35.63%`), `drawing#slide8`(`59.79%`)의 대형 오차가 사라진다.
- [ ] **단위 검증 (`Unit verification`)**: `cargo test --release -p pptx5-model -p pptx5-raster`에서 78종 내장 표 스타일 GUID 전체 조회, 48종 패턴 비트마스크 픽셀 밀도, 슬라이드·레이아웃·마스터 3단계 `p:bg` 및 `p:bgRef` 상속 테스트 통과.
- [ ] **라이브 검증 (`Live verification`)**: LibreOffice 96 DPI 래퍼런스 대조 시 `Sample_12#slide4` `within16` 95.0% 이상(현재 15.66%), `objects#slide8`·`#slide9` 96.0% 이상(현재 63.28%, 35.63%), `drawing#slide8` 95.0% 이상(현재 59.79%) 달성 및 `cleanroom_audit.py` 위반 0건 확인.
- [ ] **성능 검증 (`Perf verification`)**: 960×720 선형 그라데이션 배경 전체 프레임 래스터 시간 측정. `trunk` 단색 배경 기준선 58,413.5 µs(240도형 슬라이드), 실패 임계치 62,000 µs 초과 시 SIMD 스팬 보간으로 최적화(증분 타일 갱신 기준선 892.3 µs 대비 실패 임계치 1,100 µs).

### CORE-PR-2. 40종 WordArt `a:prstTxWarp` 곡선 텍스트 워프, SFNT `kern`/`GPOS` 커닝, `1.19x` 메트릭 줄간격, `<a:fld>`·`p:hf` 완결 (+2,800 코어 LOC -> 누적 48,475 LOC)

- [ ] **선행 의존성 (`Depends on`)**: `trunk` (독립 분기 가능, `CORE-PR-1` 이후 착지)
- [ ] **편집 대상 코어 파일 (`Files edited`)**:
  - `crates/pptx5-geom/src/text_warps.rs` (신규, 약 1,250 LOC)
  - `crates/pptx5-geom/src/lib.rs`
  - `crates/pptx5-layout/src/gpos_kern.rs` (신규, 약 750 LOC)
  - `crates/pptx5-layout/src/warp_layout.rs` (신규, 약 500 LOC)
  - `crates/pptx5-layout/src/lib.rs`
  - `crates/pptx5-layout/src/sfnt.rs`
  - `crates/pptx5-model/src/text_style.rs`
  - `crates/pptx5-engine/src/lib.rs`
- [ ] **구현할 단일 핵심 변경 (`One change built`)**: ECMA-376의 40종 `ST_TextShapeType`(`textPlain`, `textStop`, `textTriangle`, `textChevron`, `textRingInside`, `textArchUp`, `textCircle`, `textButton`, `textCanUp`, `textWave1..4`, `textInflate`, `textDeflate`, `textCurveUp`, `textSlantUp`, `textCascadeUp` 등) 상·하단 가이드 베지어 곡선 및 아크 길이 매개변수화 엔진 `PresetTextWarp::map_glyph_outline`을 구현한다. 또한 TrueType `kern`(format 0/2) 및 OpenType `GPOS`(PairPos format 1/2 클래스 커닝) 파서, PowerPoint 고유 `1.19x` 폰트 메트릭 줄간격 스케일러와 `lnSpcReduction` 감쇠, 박스 높이 초과 시 상하 인셋 대칭 축소, `<a:fld>`(`slidenum`, `datetime1..13`, `header`, `footer`) 동적 치환 및 `p:hf` 표시 플래그 상속을 완결한다.
- [ ] **관찰 가능한 결과 (`Result you see`)**: 아치·물결·원형·원추형 WordArt 제목 글리프 외곽선이 실제 곡선 엔벨로프를 따라 매끄럽게 휘어지고 본문 줄바꿈 위치와 슬라이드 번호·머리글·바닥글이 PowerPoint·LibreOffice와 줄 단위로 일치한다.
- [ ] **단위 검증 (`Unit verification`)**: `cargo test --release -p pptx5-geom -p pptx5-layout`에서 40종 `TextWarpPreset` 전체 제어점(`avLst`) 변형 불변성, `AV`/`To`/`Wa` 영문 커닝 페어 오프셋, `slidenum` 및 13종 날짜 필드 치환 검증 통과.
- [ ] **라이브 검증 (`Live verification`)**: `text.pptx` Slide 8(`text#slide7`, WordArt warps) LibreOffice 96 DPI `within16` 패리티 94.5% 이상 달성(현재 78.33%) 및 전체 텍스트 코퍼스 회귀 0건 확인.
- [ ] **성능 검증 (`Perf verification`)**: 120글자 곡선 워프 슬라이드 레이아웃+래스터 지연 시간 측정. `trunk` 일반 텍스트 레이아웃 기준선 420 µs 대비 워프 글리프 베지어 재투영 포함 2,500 µs 이하 유지(실패 임계치 4,000 µs).

### CORE-PR-3. 62종 카메라·27종 조명 `a:scene3d` 3D 투영·베벨·돌출 렌더러 및 14종 `a:blip` 픽셀 필터 파이프라인 (+2,900 코어 LOC -> 누적 51,375 LOC)

- [ ] **선행 의존성 (`Depends on`)**: `trunk` (독립 분기 가능, `CORE-PR-2` 이후 착지)
- [ ] **편집 대상 코어 파일 (`Files edited`)**:
  - `crates/pptx5-model/src/scene3d.rs` (신규, 약 780 LOC)
  - `crates/pptx5-geom/src/extrusion3d.rs` (신규, 약 620 LOC)
  - `crates/pptx5-raster/src/shape3d_shader.rs` (신규, 약 950 LOC)
  - `crates/pptx5-raster/src/blip_filters.rs` (신규, 약 550 LOC)
  - `crates/pptx5-raster/src/lib.rs`
  - `crates/pptx5-engine/src/lib.rs`
- [ ] **구현할 단일 핵심 변경 (`One change built`)**: `a:scene3d`의 62종 `PresetCameraType`(직교·원근·경사 3×3 투영 행렬 및 `fov`/`lat`/`lon`/`rev` 구면 회전), 27종 `LightRigType`(주조명·보조조명·주변광 방향 벡터), `a:sp3d`의 12종 `BevelPresetType`(`circle`, `relaxedInset`, `cross`, `coolSlant`, `angle`, `softRound`, `convex`, `slope`, `divot`, `riblet`, `hardEdge`, `artDeco`) 및 `prstMaterial`(`matte`, `warmMatte`, `plastic`, `metal`, `dkEdge`, `softmetal`, `clear`, `flat`)을 결합한 거리장(Signed Distance Field) 법선 맵 스페큘러·람베르트 셰이더와 후면 정렬 돌출(`extrusionH`/`contourW`) 폴리곤 래스터라이저를 구축한다. 아울러 `a:blip` 이미지 픽셀 파이프라인에 `alphaModFix`, `clrChange`(from/to 허용 오차 치환), `clrRepl`, `tint`, `duotone`, `lum`, `hsl`, `gray`, `biLevel`, `alphaInv`, `fillOverlay`, 가우시안 `blur`, `noChangeAspect`+`srcRect` 정밀 크롭을 완결한다.
- [ ] **관찰 가능한 결과 (`Result you see`)**: 3D 회전 카드·돌출 블록·경사 베벨 도형이 실제 카메라 원근과 금속·플라스틱 하이라이트로 입체 렌더링되고 투명도·색상 치환·틴트가 걸린 사진과 비디오 포스터가 원본 비율 그대로 표시된다.
- [ ] **단위 검증 (`Unit verification`)**: `cargo test --release -p pptx5-model -p pptx5-geom -p pptx5-raster`에서 62종 카메라 행렬 행렬식·가시성, 12종 베벨 프로파일 높이 함수 연속성, 14종 `BlipFilter` 픽셀 정확도 검증 통과.
- [ ] **라이브 검증 (`Live verification`)**: `Sample_12#slide5`, `#slide6`, `#slide11` LibreOffice 96 DPI `within16` 패리티 각각 92.0% 이상 달성(현재 67.46%, 67.11%, 59.40%).
- [ ] **성능 검증 (`Perf verification`)**: 960×720 해상도에서 3D 베벨·돌출 도형 8개가 포함된 슬라이드 전체 프레임 래스터 지연 시간 측정. `trunk` 2D 도형 기준선 14.2 ms 대비 3D SDF 조명 포함 35.0 ms 이하 유지(실패 임계치 50.0 ms).

### CORE-PR-4. 네이티브 SmartArt `dgm:layoutDef` 제약·알고리즘 엔진, 22종 OMML 2D 수식 조판 완결, WMF/EMF 60+ GDI 레코드 완결 (+2,600 코어 LOC -> 누적 53,975 LOC)

- [ ] **선행 의존성 (`Depends on`)**: `trunk` (독립 분기 가능, `CORE-PR-3` 이후 착지)
- [ ] **편집 대상 코어 파일 (`Files edited`)**:
  - `crates/pptx5-layout/src/smartart_engine.rs` (신규, 약 1,180 LOC)
  - `crates/pptx5-layout/src/math_layout.rs` (확장, +520 LOC)
  - `crates/pptx5-model/src/omath.rs` (확장, +280 LOC)
  - `crates/pptx5-raster/src/vector_media.rs` (확장, +620 LOC)
  - `crates/pptx5-engine/src/lib.rs`
- [ ] **구현할 단일 핵심 변경 (`One change built`)**: 캐시된 `ppt/diagrams/drawing*.xml`(`dsp:drawing`)이 없는 SmartArt에서도 `dgm:dataModel`과 `dgm:layoutDef`의 `<dgm:forEach>`, `<dgm:choose>`/`<dgm:if>`, `<dgm:constrLst>` 제약 솔버 및 8대 레이아웃 알고리즘(`lin`, `snake`, `cycle`, `hierChild`/`hierRoot` 조직도, `pyra`, `matrix`, `venn`, `conn` 화살표 연결선)을 직접 실행해 도형 트리를 합성하는 `SmartArtLayoutEngine`을 구현한다. 동시에 OMML 수식 엔진에 `m:limLow`, `m:limUpp`, `m:groupChr`(상·하 중괄호), `m:eqArr`(다행 등호 정렬), `m:bar`, `m:acc`(12종 발음 기호), `m:borderBox`, `m:box`, `m:phant`, `m:sPre`(전첨자)를 추가해 22종 수식 요소를 완결하고 WMF/EMF 디코더에 WMF `ESCAPE 0x0626`(`WMFC` 내장 EMF 재조립), `EXTTEXTOUTW`/`TEXTOUTA`, `STRETCHDIBITS`/`BITBLT` 인라인 DIB 래스터, `SELECTCLIPPATH`, `GRADIENTFILL`, 해치 브러시를 완결한다.
- [ ] **관찰 가능한 결과 (`Result you see`)**: PowerPoint 외 도구로 생성되어 `drawing*.xml` 캐시가 빠진 SmartArt 다이어그램과 극한·중괄호·연립방정식 수식, 텍스트·비트맵 혼합 EMF/WMF 클립아트가 누락 없이 벡터로 그려진다.
- [ ] **단위 검증 (`Unit verification`)**: `cargo test --release -p pptx5-layout -p pptx5-raster`에서 `dsp:drawing`을 강제 제거한 8종 SmartArt 다이어그램 레이아웃 합성, 22종 OMML AST 조판 경계 상자, `WMFC` 멀티청크 EMF 추출 및 인라인 DIB 비트맵 디코딩 테스트 통과.
- [ ] **라이브 검증 (`Live verification`)**: `objects.pptx` SmartArt 슬라이드(`#slide16`, 현재 99.589% 유지 및 `drawing*.xml` 제거 폴백 시 95% 이상 레이아웃 유효성 확인)와 신규 22종 복합 수식·EMF 텍스트 슬라이드 LibreOffice 대조 `within16` 96.0% 이상 달성.
- [ ] **성능 검증 (`Perf verification`)**: 32노드 조직도 `dgm:layoutDef` 제약 풀이 시간 측정. 기준선 `n/a`(신규 경로, 캐시 파싱 기준선 310 µs), 32노드 제약 풀이 + 도형 합성 1,800 µs 이하 유지(실패 임계치 3,500 µs).

### CORE-PR-5. ChartML 100% 완결: 3D 차트 5종, `ofPieChart`, `dateAx`, Excel `numFmt`, `c:dTable`, 추세선·오차막대 (+3,600 코어 LOC -> 누적 57,575 LOC)

- [ ] **선행 의존성 (`Depends on`)**: `trunk` (독립 분기 가능, `CORE-PR-4` 이후 착지)
- [ ] **편집 대상 코어 파일 (`Files edited`)**:
  - `crates/pptx5-model/src/chart.rs` (확장, +650 LOC)
  - `crates/pptx5-model/src/numfmt.rs` (신규, 약 550 LOC)
  - `crates/pptx5-query/src/chart_3d.rs` (신규, 약 1,150 LOC)
  - `crates/pptx5-query/src/chart_analytics.rs` (신규, 약 750 LOC)
  - `crates/pptx5-query/src/chart_compile.rs` (확장, +500 LOC)
- [ ] **구현할 단일 핵심 변경 (`One change built`)**: `c:view3D`(`rotX`, `rotY`, `perspective`, `depthPercent`, `hPercent`, `rAngAx`) 등각·원근 투영 기반 3D 차트 5종(`bar3DChart` 직육면체·원기둥·원뿔·피라미드 셰이딩, `pie3DChart` 타원 측면 두께 및 깊이 정렬, `line3DChart` 3D 리본, `area3DChart`, `surfaceChart`/`surface3DChart` 등고선 메시)과 `ofPieChart`(원형 대 원형 / 원형 대 가로 막대 및 분할 연결선)를 구현한다. 아울러 `c:dateAx` 날짜 축(일·월·년 단위 눈금), Excel 호환 `NumFmtFormatter`(양수;음수;0;텍스트 4구획, 천 단위 `,`, `%`, 통화, 과학 표기, 1900 시리얼 날짜, `[Red]` 색상 조건), 복합 구분자 `c:dLbls`, 플롯 하단 `c:dTable` 데이터표 격자, `c:errBars`(고정·백분율·표준편차·커스텀), `c:trendline`(선형·다항식 QR 분해·지수·로그·거듭제곱·이동평균 + 회귀식·결정계수 R² 텍스트)을 완결한다.
- [ ] **관찰 가능한 결과 (`Result you see`)**: 3D 막대·3D 파이·표면형·원형 대 원형 차트와 데이터표·오차막대·추세선 회귀식·천 단위 통화/백분율 축 라벨이 데스크톱 Office와 동일한 기하 구조와 서식으로 출력된다.
- [ ] **단위 검증 (`Unit verification`)**: `cargo test --release -p pptx5-model -p pptx5-query`에서 Excel `numFmt` 45개 표준 포맷 문자열, 3차 다항 회귀 QR 솔버 R² 정확도, `bar3D`/`pie3D` 화가 알고리즘(Painter's Algorithm) 깊이 정렬 순서, `ofPieChart` 2차 플롯 합산 검증 통과.
- [ ] **라이브 검증 (`Live verification`)**: `sample.pptx` 차트 슬라이드 구간(`#slide11..17`) 및 `chart-and-complex#slide1` LibreOffice 96 DPI `within16` 평균 패리티 94.5% 이상 달성(현재 74.03%~87.41%).
- [ ] **성능 검증 (`Perf verification`)**: 2,400데이터점 산점도+추세선 전체 컴파일 지연 시간 측정. `trunk` 기준선 268.0 µs(뷰포트 타일 컬링 15.19 µs), `numFmt` 및 추세선 추가 후 전체 컴파일 340.0 µs 이하 및 타일 컬링 20.0 µs 이하 유지(실패 임계치 450.0 µs / 30.0 µs).

### CORE-PR-6 [리뷰 게이트]. `python-pptx` 100% DOM 읽기·쓰기 패리티 1부: `SlideMasters`, `SlideLayouts`, `SlidePlaceholders`, `GroupShapes`, `fit_text` (+3,400 코어 LOC -> 누적 60,975 LOC)

- [ ] **리뷰 게이트 (`Review-gated`)**: 공개 Rust DOM 타입(`SlideMasterRef`, `SlideLayoutRef`, `PlaceholderFormat`, `GroupShapeBuilder`, `PictureCrop`) 시그니처를 확정하므로 병합 전 운영자 API 리뷰를 거친다.
- [ ] **선행 의존성 (`Depends on`)**: `trunk` (독립 분기 가능, `CORE-PR-5` 이후 착지)
- [ ] **편집 대상 코어 파일 (`Files edited`)**:
  - `crates/pptx5-engine/src/dom_masters.rs` (신규, 약 1,100 LOC)
  - `crates/pptx5-engine/src/dom_placeholders.rs` (신규, 약 950 LOC)
  - `crates/pptx5-engine/src/dom_groups.rs` (신규, 약 850 LOC)
  - `crates/pptx5-layout/src/autofit_bst.rs` (신규, 약 500 LOC)
  - `crates/pptx5-engine/src/authoring.rs`
  - `crates/pptx5-engine/src/lib.rs`
  - `crates/pptx5-opc/src/ole_package.rs` (신규, `CORE-PR-6` 내 포함 시 약 350 LOC, `pptx5-opc` 총량 내 반영)
- [ ] **구현할 단일 핵심 변경 (`One change built`)**: `python-pptx`의 객체 모델을 Rust 타입 안전 DOM으로 1대1 대응시켜 `PresentationSession::slide_masters()`, `slide_layouts()`, `layout_by_name()`, `Slide::placeholders()`(`idx` 및 18종 `PlaceholderType` 조회, 레이아웃 플레이스홀더 암묵적 크기·위치 상속, `insert_picture`/`insert_table`/`insert_chart` 도형 치환), 재귀 `GroupShapes`(`add_group_shape`, 하위 도형 추가 시 `a:chOff`/`a:chExt` 경계 상자 자동 재계산, 중첩 그룹 내 도형·그림·커넥터 삽입), 사진 4방향 `crop_left/right/top/bottom`(`a:srcRect`) 및 마스크 도형 변경, OLE `add_ole_object` 내장 패키지 파트, 폰트 메트릭 기반 이진 탐색(BST) `fit_text(max_size_pt, font_data)`를 구현한다.
- [ ] **관찰 가능한 결과 (`Result you see`)**: 기존 기업 템플릿 `.pptx`를 열어 레이아웃 이름으로 슬라이드를 추가하고 플레이스홀더 `idx`에 표·차트·크롭 사진을 꽃아 넣거나 다중 중첩 그룹 도형과 자동 폰트 축소 텍스트를 코드 몇 줄로 조작한 뒤 무손실 저장할 수 있다.
- [ ] **단위 검증 (`Unit verification`)**: `cargo test --release -p pptx5-engine`에서 `python-pptx` 업스트림 `features/steps/` 시나리오와 동일한 플레이스홀더 상속·치환, 3단 중첩 그룹 `chExt` 재계산, BST `fit_text` 포인트 수렴(오차 0.5pt 이하) 테스트 통과.
- [ ] **라이브 검증 (`Live verification`)**: 템플릿 `.pptx`에서 마스터·레이아웃 조회 -> 플레이스홀더 3종(`title`, `pic`, `tbl`) 치환 -> 중첩 그룹 추가 -> `export_pptx()` 저장 후 LibreOffice 헤드리스 변환 시 경고·손상 0건 및 재로드 시 DOM 속성 100% 왕복 일치 확인.
- [ ] **성능 검증 (`Perf verification`)**: 50슬라이드 프레젠테이션 DOM 인덱스 구축 및 플레이스홀더 100개 일괄 바인딩 지연 시간 측정. `trunk` 세션 로드 기준선 4.8 ms 대비 DOM 인덱싱 포함 7.5 ms 이하 유지(실패 임계치 12.0 ms).

### CORE-PR-7 [리뷰 게이트]. `python-pptx`·`PptxGenJS` 100% 작성 패리티 2부: 73종 `XlChartType`·콤보 작성기, 표 CRUD·대각선 테두리·HTML 파서, 섹션·댓글·문서 파트 (+3,500 코어 LOC -> 누적 64,475 LOC)

- [ ] **리뷰 게이트 (`Review-gated`)**: 차트·표·문서 메타데이터 공개 빌더 API(`ChartBuilder73`, `TableEditor`, `SectionManager`, `CommentManager`, `ActionSetting`)를 확정하므로 병합 전 운영자 API 리뷰를 거친다.
- [ ] **선행 의존성 (`Depends on`)**: `CORE-PR-5` 및 `CORE-PR-6`
- [ ] **편집 대상 코어 파일 (`Files edited`)**:
  - `crates/pptx5-engine/src/chart_authoring.rs` (신규, 약 1,350 LOC)
  - `crates/pptx5-engine/src/table_authoring.rs` (신규, 약 850 LOC)
  - `crates/pptx5-engine/src/presentation_parts.rs` (신규, 약 850 LOC)
  - `crates/pptx5-engine/src/xlsx_sync.rs` (확장, +250 LOC)
  - `crates/pptx5-xml/src/schema_order.rs` (확장, +200 LOC)
  - `crates/pptx5-engine/src/authoring.rs`
- [ ] **구현할 단일 핵심 변경 (`One change built`)**: `python-pptx`의 73종 `XlChartType` 전체와 `PptxGenJS`의 다중 플롯·보조축 콤보 차트를 생성·수정하는 `ChartAuthoringEngine`을 구축하고 `CategoryChartData`(다단계 계층 카테고리 포함), `XyChartData`, `BubbleChartData`를 순수 Rust 내장 `.xlsx` 워크북 시트와 `'Sheet1'!$A$2:$D$10` `c:strRef`/`c:numRef` 수식 및 `c:pt` 캐시에 동시 기록한다. 또한 `TableEditor`(행·열 동적 추가·삭제·너비/높이 변경, 셀 병합·분할 `split()`, 상하좌우 및 `tl2br`/`bl2tr` 대각선 개별 테두리, HTML `<table>` 마크업 자동 파싱·다중 슬라이드 분할기), `p14:sectionLst` 슬라이드 섹션 CRUD, `ppt/comments/comment*.xml` + `commentAuthors.xml` 댓글 읽기·쓰기, `p:custShowLst` 재구성한 쇼, `NotesMaster`/`HandoutMaster`, `presProps.xml`/`viewProps.xml`, 15종 `ActionSetting`(클릭·마우스오버 슬라이드 점프·프로그램·매크로·하이라이트), `add_embedded_font`(`p:embeddedFontLst` + `.fntdata`/`.odttf` 패키징)를 완결한다.
- [ ] **관찰 가능한 결과 (`Result you see`)**: 73종 모든 차트 유형과 보조축 콤보 차트, 대각선 테두리 표, HTML 표 자동 슬라이드 변환, 슬라이드 섹션, 발표자 댓글, 내장 폰트 패키징까지 외부 의존성 0개로 생성해 PowerPoint에서 데이터 편집기(`Edit Data`)까지 완벽히 열 수 있다.
- [ ] **단위 검증 (`Unit verification`)**: `cargo test --release -p pptx5-engine -p pptx5-xml`에서 73종 `XlChartType` 전체 생성·재파싱 라운드트립, `.xlsx` ZIP/XML 스키마 정합성, 표 행·열 삽입·병합 해제 불변성, 섹션·댓글·커스텀 쇼 ECMA-376 태그 시퀀스 순서 검증 통과.
- [ ] **라이브 검증 (`Live verification`)**: 생성한 콤보 차트·대각선 표·섹션·내장 폰트 프레젠테이션을 LibreOffice로 렌더링해 `within16` 97.0% 이상 및 OPC 관계 무결성 오류 0건 확인.
- [ ] **성능 검증 (`Perf verification`)**: 4시리즈 × 200행 차트 생성 + 내장 `.xlsx` DEFLATE 패키징 지연 시간 측정. `trunk` 단순 `.xlsx` 동기화 기준선 610 µs 대비 다중 타입·수식 캐시 포함 1,500 µs 이하 유지(실패 임계치 3,000 µs).

### CORE-PR-8. `PPTX2HTML` 100% SMIL `<p:timing>` 런타임 및 52종 슬라이드 전환(`p14:`·`p15:`·단어/문자 Morph) + 사운드 액션 (+2,700 코어 LOC -> 누적 67,175 LOC)

- [ ] **선행 의존성 (`Depends on`)**: `trunk` (독립 분기 가능, `CORE-PR-7` 이후 착지)
- [ ] **편집 대상 코어 파일 (`Files edited`)**:
  - `crates/pptx5-engine/src/smil_runtime.rs` (신규, 약 1,450 LOC)
  - `crates/pptx5-engine/src/transitions_52.rs` (신규, 약 950 LOC)
  - `crates/pptx5-engine/src/animation_transition.rs` (리팩터·연동, +300 LOC 순증)
- [ ] **구현할 단일 핵심 변경 (`One change built`)**: `PPTX2HTML`의 SMIL 실행 모델을 능가하는 완전 결정론적 `<p:timing>` 엔진을 구현한다: `#ppt_x`, `#ppt_y`, `#ppt_w`, `#ppt_h`, `sin/cos/tan/min/max/pi/rand` 수식 평가기(`FormulaEvaluator`), 3차 베지어·폴리라인 `p:animMotion`(`M/L/C/Z` 상대·절대 경로 및 접선 회전 `rAng`), RGB/HSL 공간 보간 `p:animClr`, 속성 타겟팅(`style.opacity`, `style.color`, `fillcolor`, `stroke.on`, `ppt_x/y/w/h`, `r`), `p:bldP` 및 `p:iterate` 문단·단어·글자 단위 순차 지연 빌드, 도형 클릭 `p:interactiveSeq` 인터랙티브 트리거, 오디오·비디오 `p:cmd` 재생 제어, `accel`/`decel` 사인 곡선 가감속 및 `autoRev`/`repeatCount` 루프를 모두 지원한다. 동시에 ECMA-376 기본 전환 + Office 2010 `p14:`(`vortex`, `shred`, `switch`, `flip`, `gallery`, `conveyor`, `pan`, `glitter`, `honeycomb`, `flash`, `ripple`, `ferris`, `reveal`, `doors`, `window`, `prism`) + Office 2013+ `p15:prstTrans`(`prestige`, `origami`, `fracture`, `crush`, `peelOff`, `pageCurlDouble/Single`, `airplane`, `drape`, `curtains`, `wind`) + `p159:morph`(`byObject`, `byWord`, `byChar` 최적 매칭 보간) 총 52종 전환 셰이더와 `p:sndAc` 전환 오디오 추출을 완결한다.
- [ ] **관찰 가능한 결과 (`Result you see`)**: 곡선 이동 경로·색상 변화·글자 단위 순차 등장·도형 클릭 팝업 애니메이션과 `Honeycomb`·`Vortex`·`Origami`·단어 단위 `Morph` 전환이 임의 시각 `t_ms`에서 단일 프레임 오차 없이 재현된다.
- [ ] **단위 검증 (`Unit verification`)**: `cargo test --release -p pptx5-engine`에서 52종 전환 프리셋 전체 `progress in [0.0, 0.25, 0.5, 0.75, 1.0]` 알파·에너지 보존 불변성, `#ppt_x + 0.1 * sin(2 * pi * $)` 수식 평가, `byWord`/`byChar` Morph 매칭 정확도 검증 통과.
- [ ] **라이브 검증 (`Live verification`)**: 복합 애니메이션·전환 샘플 코퍼스(`Sample_12.pptx` 및 52종 전환 합성 덱)에서 모든 클릭 스텝 시크(`seek`) 및 전환 프리뷰 래스터화 프레임 무결성 100% 통과.
- [ ] **성능 검증 (`Perf verification`)**: 960×720 해상도 `Honeycomb`/`Morph` 전환 단일 중간 프레임 블렌딩 시간 측정. `trunk` 기본 전환 기준선 2.4 ms 대비 52종 고급 타일·메시 전환 8.0 ms(120 FPS 이상) 이하 유지(실패 임계치 14.0 ms).

### CORE-PR-9. ODF 1.2 벡터·표·노트·RTL `.odp` 익스포터, 독립 실행형 `.html` 플레이어 완결, 전문 검색 인덱스(`TextSearch`) (+2,300 코어 LOC -> 누적 69,475 LOC)

- [ ] **선행 의존성 (`Depends on`)**: `CORE-PR-1`..`CORE-PR-5` 및 `CORE-PR-8`
- [ ] **편집 대상 코어 파일 (`Files edited`)**:
  - `crates/pptx5-engine/src/odp_exporter.rs` (신규, 약 1,050 LOC)
  - `crates/pptx5-engine/src/html_player.rs` (신규, 약 800 LOC)
  - `crates/pptx5-query/src/text_search.rs` (신규, 약 450 LOC)
  - `crates/pptx5-engine/src/exporters.rs`
  - `crates/pptx5-query/src/lib.rs`
- [ ] **구현할 단일 핵심 변경 (`One change built`)**: `PPTXjs` v2의 `odp.ts`를 넘어서는 ODF 1.2 표준 `.odp` 벡터 익스포터(`META-INF/manifest.xml`, `styles.xml` 마스터 페이지·자동 스타일, `draw:custom-shape` + `draw:enhanced-geometry` SVG 경로 변환, `table:table` 및 `table:covered-table-cell` 병합 셀, `text:span` 런 서식, `style:writing-mode="rl-tb"` RTL 단락, `presentation:notes` 발표자 노트, 차트·수식 고해상도 벡터 SVG/PNG 내장)를 구축한다. 동시에 `PPTX2HTML` 런타임 기능을 모두 품은 단일 파일 `.html` 플레이어(키보드·터치 내비게이션, 클릭 스텝 애니메이션·52종 CSS/SVG 전환 재생, `?mode=list` 그리드 개요, `#slide-N` 딥링크, `?hidden` 숨김 슬라이드 토글, `B`/`W` 화면 암전, 발표자 노트 드로어, 오디오·비디오 컨트롤)와 슬라이드·도형·표 셀·노트 전체에서 정확한 글리프 경계 상자 좌표까지 반환하는 `TextSearchIndex`(`search`, `highlight_rects`, 정규식·대소문자·전체 단어 옵션)를 구현한다.
- [ ] **관찰 가능한 결과 (`Result you see`)**: 내보낸 `.odp` 파일을 LibreOffice Impress에서 열면 래스터 이미지가 아니라 편집 가능한 도형·표·텍스트·발표자 노트로 열리며 `.html` 단일 파일은 브라우저에서 발표용 슬라이드 쇼와 전문 검색 하이라이트를 즉시 제공한다.
- [ ] **단위 검증 (`Unit verification`)**: `cargo test --release -p pptx5-engine -p pptx5-query`에서 `.odp` ZIP 구조·ODF 1.2 XML 태그 유효성, 병합 표 `covered-table-cell` 행·열 합산 일치, 한·영·아랍어 `TextSearchIndex` 히트 박스와 실제 레이아웃 글리프 AABB 일치 검증 통과.
- [ ] **라이브 검증 (`Live verification`)**: 복합 표·도형·차트·노트 `.pptx`를 `export_odp()`로 내보낸 뒤 LibreOffice 헤드리스로 다시 PNG 렌더링해 원본 `.pptx` 렌더링과 `within16` 92.0% 이상 구조 일치 확인, 그리고 Node/DOM 하네스에서 `.html` 플레이어 스크립트 문법·탐색 동작 검증 통과.
- [ ] **성능 검증 (`Perf verification`)**: 100슬라이드 텍스트 전문 인덱싱 및 쿼리 시간 측정. 인덱싱 3.0 ms 이하, 단일 키워드 검색 + 하이라이트 AABB 추출 50 µs 이하 유지(실패 임계치 8.0 ms / 250 µs).

### CORE-PR-10 [리뷰 게이트]. `PptxGenJS` 1대1 호환 TypeScript SDK, `PPTXjs` v2 인터랙티브 브라우저 에디터, 프레임워크 어댑터 (+2,800 코어 LOC -> 최종 누적 72,275 LOC)

- [ ] **리뷰 게이트 (`Review-gated`)**: 외부 웹 개발자가 직접 호출하는 TypeScript 공개 클래스(`Pptx5Presentation`, `Pptx5Editor`, `<pptx5-viewer>`, React/Vue 어댑터)와 인터랙티브 마우스·키보드 편집 UX를 확정하므로 병합 전 운영자 리뷰를 거친다.
- [ ] **선행 의존성 (`Depends on`)**: `CORE-PR-6`, `CORE-PR-7`, `CORE-PR-8`, `CORE-PR-9`
- [ ] **편집 대상 코어 파일 (`Files edited`)**:
  - `crates/pptx5-wasm/src/lib.rs` (확장, +350 LOC)
  - `crates/pptx5-wasm/src/editor_abi.rs` (신규, 약 350 LOC)
  - `web/pptx5-bridge.ts` (확장, +200 LOC)
  - `web/pptx5-sdk.ts` (신규, 약 950 LOC)
  - `web/pptx5-editor.ts` (신규, 약 850 LOC)
  - `web/adapters/custom-element.ts` (신규, 약 200 LOC)
  - `web/adapters/react.ts` (신규, 약 150 LOC)
  - `web/adapters/vue.ts` (신규, 약 150 LOC)
- [ ] **구현할 단일 핵심 변경 (`One change built`)**: `pptx5-wasm` 위에 두 계층의 엄격한 TypeScript(`typescript-best-practices` 16개 규칙 100% 준수, `any` 및 비검증 `as` 캐스트 0건) 코어 레이어를 올린다. 첫째, `web/pptx5-sdk.ts`에서 `PptxGenJS` v4 사용자에게 익숙한 선언형 메서드(`defineSlideMaster`, `addSlide`, `addText`, `addShape`, `addTable`, `addChart`, `addImage`, `addMedia`, `addNotes`, `tableToSlides`, `writeFile`/`writeBuffer`)를 60 FPS WASM 프리뷰와 결합해 제공한다. 둘째, `web/pptx5-editor.ts`에서 `PPTXjs` v2 `editor.ts`를 넘어서는 인터랙티브 브라우저 에디터(WASD/포인터 히트테스트 선택, Shift 축 고정 드래그 이동, 8방향 핸들 종횡비 고정 리사이즈, 회전 핸들, 더블클릭 인라인 텍스트·서식 편집, 앞으로/뒤로 z-order 변경, 슬라이드 추가·복제·삭제·순서 변경 썸네일 바, 다단계 Undo/Redo, 64타일 더티 비트보드 실시간 캔버스 갱신, 무손실 `.pptx`/`.odp`/`.html` 즉시 저장)와 `<pptx5-viewer>` Custom Element, React 훅/컴포넌트, Vue 컴포저블 어댑터를 구현한다.
- [ ] **관찰 가능한 결과 (`Result you see`)**: 브라우저와 Node.js에서 `PptxGenJS` 스타일 코드로 프레젠테이션을 즉시 생성·렌더링할 수 있고 웹 캔버스 위에서 도형을 직접 클릭해 드래그·리사이즈·텍스트 수정·Undo 후 원본 테마·차트·스마트아트가 보존된 `.pptx`로 다시 내려받을 수 있다.
- [ ] **단위 검증 (`Unit verification`)**: `tsc --strict --noUncheckedIndexedAccess --exactOptionalPropertyTypes` 타입 검사 오류 0건 및 WASM C-ABI 메모리 해제(`pptx5_free_buf`) 누수 0건 단위 검증 통과.
- [ ] **라이브 검증 (`Live verification`)**: 로컬 Mac `node scripts/verify_wasm_runtime.mjs` 확장 하네스에서 (1) `pptx5-sdk.ts`로 마스터·표·차트·도형 슬라이드 작성 -> (2) `pptx5-editor.ts`로 도형 선택·드래그·8핸들 리사이즈·텍스트 편집·Undo/Redo -> (3) `.pptx`/`.odp`/`.html` 내보내기 및 재로드 픽셀 일치 100% 통과, 전체 워크스페이스 순수 코어 `src/` + `web/` 라인 수 **71,200~73,500 LOC**(목표 **72,275 LOC**) 및 `cleanroom_audit.py` 위반 0건 확인.
- [ ] **성능 검증 (`Perf verification`)**: 1280×720 해상도 인터랙티브 드래그 중 단일 프레임 WASM 증분 타일 렌더링 시간 측정. `trunk` 로컬 Mac 실측 기준선 3.702 ms(270.1 FPS, `12/64` 더티 타일), 에디터 선택 오버레이 및 히트테스트 포함 5.0 ms(200 FPS) 이하 유지(실패 임계치 8.33 ms = 120 FPS 미만 시 실패).

## 6. 의존성·리뷰 게이트·미증명 실측 항목 요약

1. **PR 의존성 요약**:
   - 독립 분기 가능: `CORE-PR-1`, `CORE-PR-2`, `CORE-PR-3`, `CORE-PR-4`, `CORE-PR-5`, `CORE-PR-6`, `CORE-PR-8`
   - 선행 적층 필수: `CORE-PR-7` (`CORE-PR-5` + `CORE-PR-6` 이후), `CORE-PR-9` (`CORE-PR-1..5` + `CORE-PR-8` 이후), `CORE-PR-10` (`CORE-PR-6..9` 이후)
2. **리뷰 게이트(`Review-gated`) 세트**:
   - `CORE-PR-6`: `SlideMasters` / `SlideLayouts` / `SlidePlaceholders` / `GroupShapes` 공개 Rust DOM API
   - `CORE-PR-7`: 73종 `XlChartType` / `TableEditor` / `SectionManager` / `CommentManager` 공개 작성 빌더 API
   - `CORE-PR-10`: `web/pptx5-sdk.ts` 공개 TypeScript SDK, `web/pptx5-editor.ts` 인터랙티브 편집 단축키·핸들 UX, 프레임워크 어댑터 인터페이스
3. **착수 시 실측으로 확정할 항목 (`Unproven / Empirical checks during execution`)**:
   - LibreOffice 96 DPI의 3D 베벨 스페큘러 지수(shininess) 및 주변광 감쇠 상수는 Office 데스크톱 렌더러와 미세한 톤 차이가 있으므로 `CORE-PR-3` 착수 시 `Sample_12#slide5`·`#slide6` 대조 프로브로 람베르트·퐁 가중치를 실측 보정한다 (`추론`).
   - 40종 WordArt 워프 중 이중 리본·원추 계열(`textCanUp`, `textCascadeUp`)의 글리프 수직 전단(shear) 대 법선 회전 비율은 `CORE-PR-2` 착수 시 `text#slide7` 픽셀 오차 최소화로 고정한다 (`추론`).
   - `dgm:layoutDef`의 순환 제약 그래프에서 언더컨스트레인드(자유도 남음) 분기가 있는 커스텀 다이어그램은 Office 기본 휴리스틱 비율 테이블을 `CORE-PR-4`에서 교차 검증한다 (`추론`).
