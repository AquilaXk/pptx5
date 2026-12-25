# pptx5 순수 코어 엔진 100% 기능·렌더링·작성 패리티 마스터 플랜

`pptx5` 순수 코어 엔진(`crates/*/src/` 및 `web/*.ts`, 테스트·예제·문서 전면 제외)을 43,275 LOC 베이스라인에서 72,275+ 순수 코어 LOC 규모로 확장해 ECMA-376 PresentationML 렌더링·DOM 읽기와 쓰기·차트·수식·SmartArt·3D·애니메이션·인터랙티브 에디터 전 영역 100% 패리티를 달성하는 10단계 원자적 마일스톤 계획이다.

## 1. 착지 순서 및 마일스톤 의존성 그래프

전체 작업은 `CORE-PR-1`부터 `CORE-PR-10`까지 10개 원자적 마일스톤으로 구성한다. 하위 데이터 모델이나 코어 트레이트를 공유하지 않는 독립 렌더링·수식·애니메이션 슬라이스는 `main`에서 병렬 분기할 수 있으며 공개 API나 상위 익스포터가 하위 모델에 의존하는 슬라이스만 순차 적층한다.

1. **착지 순서**: `CORE-PR-1` -> `CORE-PR-2` -> `CORE-PR-3` -> `CORE-PR-4` -> `CORE-PR-5` -> `CORE-PR-6` (**리뷰 게이트**) -> `CORE-PR-7` (**리뷰 게이트**) -> `CORE-PR-8` -> `CORE-PR-9` -> `CORE-PR-10` (**리뷰 게이트**)
2. **독립 분기 가능**: `CORE-PR-1`, `CORE-PR-2`, `CORE-PR-3`, `CORE-PR-4`, `CORE-PR-5`, `CORE-PR-6`, `CORE-PR-8`
3. **선행 의존 적층**:
   - `CORE-PR-7`은 `CORE-PR-5`(3D·복합 차트 모델) 및 `CORE-PR-6`(`SlideMasters`/`SlidePlaceholders`/`GroupShapes` DOM 계층)에 의존한다.
   - `CORE-PR-9`는 `CORE-PR-1`..`CORE-PR-5`(렌더링·벡터 경로) 및 `CORE-PR-8`(52종 전환·완전 SMIL 타임라인)에 의존한다.
   - `CORE-PR-10`은 `CORE-PR-6`, `CORE-PR-7`, `CORE-PR-8`, `CORE-PR-9`의 `pptx5-wasm` ABI 확장에 의존한다.

```mermaid
graph TD
  T["baseline (순수 코어 43,275 LOC / 평균 패리티 90.491%)"]
  P1["CORE-PR-1: 배경 FillStyle 셰이더 + 78종 내장 표 스타일 (+2,400 -> 45,675 LOC)"]
  P2["CORE-PR-2: 40종 WordArt 곡선 워프 + GPOS 커닝 + 1.19x 줄간격 (+2,800 -> 48,475 LOC)"]
  P3["CORE-PR-3: 62카메라·27조명 3D 투영·돌출 + 14종 Blip 픽셀 필터 (+2,900 -> 51,375 LOC)"]
  P4["CORE-PR-4: SmartArt layoutDef 제약 엔진 + 22종 OMML + EMF/WMF 완결 (+2,600 -> 53,975 LOC)"]
  P5["CORE-PR-5: 3D 차트 5종 + ofPie + dateAx + numFmt + 추세선·오차막대 (+3,600 -> 57,575 LOC)"]
  P6["CORE-PR-6: PresentationML DOM 1부 Masters/Placeholders/Groups (+3,400 -> 60,975 LOC)"]
  P7["CORE-PR-7: 73종 차트·표·섹션·문서 파트 작성 API (+3,500 -> 64,475 LOC)"]
  P8["CORE-PR-8: 완전 SMIL 런타임 + 52종 전환 + Morph 단어/문자 (+2,700 -> 67,175 LOC)"]
  P9["CORE-PR-9: ODF 1.2 벡터 .odp + 독립 .html 플레이어 + 전문 검색 인덱스 (+2,300 -> 69,475 LOC)"]
  P10["CORE-PR-10: 선언형 TS SDK + 인터랙티브 에디터·프레임워크 어댑터 (+2,800 -> 72,275 LOC)"]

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

## 2. `pptx5` 크레이트별 순수 코어 `src/` LOC 배분 원장

| 크레이트 / 워크스페이스 경로 | 베이스라인 파일 수 | 베이스라인 LOC | 추가 LOC | 목표 파일 수 | 목표 코어 LOC | 핵심 코어 서브시스템 |
| :--- | ---: | ---: | ---: | ---: | ---: | :--- |
| `crates/pptx5-opc/src/` | 2 | 1,316 | +350 | 3 | **1,666** | 암호화되지 않은 OLE 컴파운드 스트림(`EmbeddedPackagePart`) 리더·라이터, 미디어 MIME 매니페스트 확장 |
| `crates/pptx5-xml/src/` | 2 | 782 | +450 | 3 | **1,232** | ECMA-376 전체 파트(`tableStyles`, `dgm:*`, `p14:*`, `p15:*`, `cmLst`, `custShowLst`) 스키마 시퀀스 직렬화 테이블 |
| `crates/pptx5-model/src/` | 8 | 7,770 | +4,100 | 13 | **11,870** | 78종 내장 표 스타일 레지스트리, 62종 3D 카메라·27종 조명·12종 베벨 모델, 22종 OMML AST, 73종 `XlChartType`·`numFmt`·추세선·오차막대, 섹션·댓글·액션 모델 |
| `crates/pptx5-geom/src/` | 8 | 3,784 | +2,500 | 11 | **6,284** | 40종 ECMA-376 WordArt `a:prstTxWarp` 베지어 엔벨로프·이중 가이드 경로 평가기, 3D 돌출 측면 폴리곤 메시 생성기 |
| `crates/pptx5-layout/src/` | 10 | 6,999 | +3,900 | 14 | **10,899** | SFNT `kern` 및 OpenType `GPOS` 페어 커닝, `1.19x` 폰트 메트릭 줄간격·수직 인셋 축소기, 곡선 경로 글리프 워핑 배치기, 22종 OMML 수식 조판 완결, BST `fit_text`, 네이티브 SmartArt `dgm:layoutDef` 제약·알고리즘 엔진 |
| `crates/pptx5-query/src/` | 3 | 5,362 | +2,800 | 6 | **8,162** | 등각·원근 3D 차트 5종(`bar3D`, `line3D`, `area3D`, `pie3D`, `surface3D`), `ofPieChart`, `dateAx` 달력 축, `numFmt` 포매터, `c:dTable` 데이터표, 다항·지수·로그·이동평균 추세선 솔버, 전문 검색 인덱스(`TextSearch`) |
| `crates/pptx5-raster/src/` | 5 | 5,907 | +3,600 | 9 | **9,507** | 슬라이드 배경 `FillStyle` 셰이더(`gradFill`/`pattFill`/`blipFill`), 48종 패턴 비트보드 DPI 보정, 3D 법선 맵 람베르트·스페큘러 조명 래스터라이저, 14종 `a:blip` 픽셀 필터 파이프라인, EMF 35+ / WMF 25+ GDI 레코드(`WMFC` 포함) 완결 |
| `crates/pptx5-engine/src/` | 9 | 9,805 | +8,100 | 18 | **17,905** | ECMA-376 PresentationML DOM 컬렉션(`SlideMasters`, `SlideLayouts`, `SlidePlaceholders`, `GroupShapes`, `Table` 행·열 CRUD, 73종 차트·다중 시트 `.xlsx` 동기화, HTML 표 파서), 52종 전환·완전 SMIL 런타임, ODF 1.2 벡터 `.odp` 및 독립 `.html` 플레이어 |
| `crates/pptx5-wasm/src/` | 1 | 891 | +700 | 2 | **1,591** | DOM 읽기·쓰기·에디터 히트테스트·변형·검색·애니메이션 시크 C-ABI 및 바이너리 커맨드 브리지 |
| `web/` | 1 | 659 | +2,500 | 7 | **3,159** | 선언형 TypeScript 작성 SDK(`pptx5-sdk.ts`), 인터랙티브 캔버스·DOM 에디터(`pptx5-editor.ts`), WebGPU/Canvas2D 렌더러, Web Component / React / Vue 어댑터 |
| **순수 코어 합계** | **49** | **43,275** | **+29,000** | **86** | **72,275** | 테스트·예제 라인 수 0줄 산입 |

## 3. 최저 패리티 슬라이드 실측 병목 진단 및 마일스톤 매핑

헤드리스 레퍼런스 렌더러 96 DPI 벤치마크 슬라이드 중 `within16` 일치율이 85% 미만인 슬라이드의 원본 XML을 대조한 결과 근본 원인은 다음 6가지로 귀결되며 `CORE-PR-1`..`CORE-PR-5`에서 해결한다.

1. **`Sample_12#slide4`, `objects#slide9`, `objects#slide8`, `Sample_12#slide5`**: `ResolvedSlide.background`가 단색으로 축소되던 문제를 **`CORE-PR-1`**에서 `SlideBackgroundShader(FillStyle)`로 전면 교체.
2. **`drawing#slide8`**: 48종 `<a:pattFill>` 타일의 96 DPI 전경·배경 비트 극성 및 8×8 비트보드 스케일링 오차 -> **`CORE-PR-1`**에서 헤드리스 레퍼런스 렌더러 비트마스크와 정렬.
3. **`Sample_12#slide11`**: 비디오 프레임(`noChangeAspect="1"` 및 `a:srcRect`) 크롭·종횡비 박스 매핑 오차 -> **`CORE-PR-3`**에서 정밀 보정.
4. **`Sample_12#slide5`·`#slide6`**: 내장 GUID 표 스타일 폴백 누락 + `<a:scene3d>` 카메라 원근 투영 및 `<a:sp3d>` 3D 베벨 조명 부재 -> **`CORE-PR-1`** 및 **`CORE-PR-3`**에서 해결.
5. **`text#slide7`**: `"WordArt warps"` 40종 `<a:prstTxWarp>` 곡선 텍스트 변형 미적용 -> **`CORE-PR-2`**에서 40종 베지어 워프 엔진으로 해결.
6. **`sample#slide11..17`, `chart-and-complex#slide1`**: 3D 차트 돌출, `ofPieChart`, `numFmt` 숫자 서식, `c:dTable` 데이터표, `<a:fld>` 필드 치환 및 `1.19x` 메트릭 줄간격 격차 -> **`CORE-PR-2`** 및 **`CORE-PR-5`**에서 완결.

## 4. 원자적 마일스톤 실행 요약 (`CORE-PR-1` .. `CORE-PR-10`)

- **CORE-PR-1**: 슬라이드 배경 `FillStyle` 셰이더, 48종 패턴 DPI 보정, 78종 내장 표 스타일 레지스트리 완료.
- **CORE-PR-2**: 41종 WordArt `a:prstTxWarp` 곡선 텍스트 워프, SFNT `kern`/`GPOS` 커닝, `1.19x` 메트릭 줄간격, `<a:fld>`·`p:hf` 완료.
- **CORE-PR-3**: 62종 카메라·27종 조명 `a:scene3d` 3D 투영·베벨·돌출 렌더러 및 15종 `a:blip` 픽셀 필터 파이프라인 완료.
- **CORE-PR-4**: 네이티브 SmartArt `dgm:layoutDef` 제약·알고리즘 엔진, 22종 OMML 2D 수식 조판, WMF/EMF 60+ GDI 레코드 완료.
- **CORE-PR-5**: ChartML 3D 차트 5종, `ofPieChart`, `dateAx`, `numFmt`, `c:dTable`, 추세선·오차막대 완료.
- **CORE-PR-6**: ECMA-376 PresentationML DOM 읽기·쓰기 1부(`SlideMasters`, `SlideLayouts`, `SlidePlaceholders`, `GroupShapes`, `fit_text`) 완료.
- **CORE-PR-7**: 73종 `XlChartType`·콤보 작성기, 표 CRUD·대각선 테두리·HTML 파서, 섹션·댓글·문서 파트 완료.
- **CORE-PR-8**: SMIL `<p:timing>` 런타임 및 52종 슬라이드 전환(`p14:`·`p15:`·단어/문자 Morph) + 사운드 액션 완료.
- **CORE-PR-9**: ODF 1.2 벡터·표·노트·RTL `.odp` 익스포터, 독립 실행형 `.html` 플레이어, 전문 검색 인덱스(`TextSearch`) 완료.
- **CORE-PR-10**: 선언형 TypeScript SDK(`web/pptx5-sdk.ts`), 인터랙티브 브라우저 에디터(`web/pptx5-editor.ts`), WebGPU/Canvas2D 렌더러, React/Vue/CustomElement 어댑터 및 호스트 오피스 셸 임베드 런타임 완료.
