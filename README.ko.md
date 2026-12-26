<p align="center">
  <img src="assets/pptx5-logo.svg" width="80" alt="pptx5">
</p>

<h1 align="center">pptx5</h1>

<p align="center">
  외부 의존성 없이 순수 Rust로 구현한 ECMA-376 PresentationML(<code>.pptx</code>) 엔진, 4x4 MSAA 렌더러, WebAssembly SDK입니다.
</p>

<p align="center">
  <a href="https://github.com/AquilaXk/pptx5/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/AquilaXk/pptx5/actions/workflows/ci.yml/badge.svg?branch=main&style=flat-square"></a>
  <a href="https://github.com/AquilaXk/pptx5/actions/workflows/security.yml"><img alt="Security" src="https://github.com/AquilaXk/pptx5/actions/workflows/security.yml/badge.svg?branch=main&style=flat-square"></a>
  <a href="https://github.com/AquilaXk/pptx5/releases"><img alt="Release" src="https://img.shields.io/github/v/release/AquilaXk/pptx5?include_prereleases&style=flat-square"></a>
  <a href="https://crates.io/crates/pptx5"><img alt="crates.io" src="https://img.shields.io/crates/v/pptx5?style=flat-square&logo=rust"></a>
  <a href="LICENSE"><img alt="License" src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue?style=flat-square"></a>
  <a href="https://github.com/sponsors/AquilaXk"><img alt="GitHub Sponsors" src="https://img.shields.io/github/sponsors/AquilaXk?style=flat-square&logo=githubsponsors&label=Sponsors"></a>
</p>

<p align="center">
  <a href="#빠른-시작"><b>빠른 시작</b></a> ·
  <a href="#api-및-cli"><b>API &amp; CLI</b></a> ·
  <a href="#벤치마크-및-시각-일치율"><b>벤치마크</b></a> ·
  <a href="#아키텍처"><b>아키텍처</b></a> ·
  <a href="#문서"><b>문서</b></a> ·
  <a href="README.md">English</a> | <b>한국어</b>
</p>

`pptx5`는 **외부 의존성 없는 11개 Rust 크레이트**와 비공개 무의존 **로컬 WebAssembly Studio 및 임베드 런타임**(`web/`)으로 ECMA-376 PresentationML(`.pptx`) 문서를 파싱, 조회, 편집, 렌더링, 내보내기합니다. SHA-256으로 검증된 **208개 업스트림 `.pptx` 코퍼스**와 희소 기능 보강용 **15개 타깃 픽스처**(`223`개 문서, `18`개 기능 태그 매트릭스: [docs/CORPUS_FEATURE_MATRIX.md](docs/CORPUS_FEATURE_MATRIX.md))로 검증합니다.

## 주요 기능

- **외부 의존성 0개.** `Cargo.lock`에는 워크스페이스 크레이트 11개만 들어 있으며 로컬 `web/` Studio 및 임베드 런타임도 외부 JS 런타임 의존성을 두지 않습니다.
- **메모리 안전성과 Fail-Closed 입력 방어.** 11개 크레이트 전체에 `#![forbid(unsafe_code)]`를 적용했고(`unsafe` 블록 `0`개, `allow(unsafe_code)` `0`개, 라이브러리 `.unwrap()`·`todo!()` `0`개) `ArchiveLimits`가 ZIP·XML·코덱 폭탄이나 손상된 입력을 거부합니다.
- **4x4 MSAA 벡터·래스터 엔진과 호스트 글꼴 독립성.** 64비트 `DirtyTileBitboard` 증분 다시 그리기로 `1280x720` 편집을 중앙값 `1.340 ms`에 끝내며, 번들 SIL OFL 1.1 `Carlito` 글꼴(`PPTX5_FONT_DIR`)을 지원하고 네이티브 `pptx5_cli` PNG와 브라우저 `wasm32` RGBA8 사이에서 **100.000% `0-LSB` 바이트 일치**를 보장합니다.
- **비용 기반 쿼리 옵티마이저.** `Balanced`, `LowLatency`, `LowMemory`, `InteractiveTile` 프로필을 고르는 슬라이드 쿼리 플래너와 `explain-query`, BM25 전문 검색, 의미 기반 비교(`diff`), 픽셀 비교(`render-diff`), WCAG 2.1 접근성 점검을 제공합니다.
- **작성 SDK와 다중 포맷 내보내기.** 실행 취소·다시 실행, 차트, 표, CJK 텍스트, 발표자 노트를 포함한 샘플(`init-sample` 및 WASM `createSample()`)을 작성·수정하고 `.pptx`, 결정적 `.pdf`, `.odp`, 단독 실행 HTML 플레이어, SVG, Markdown, 스토리보드 JSON으로 내보냅니다.
- **브라우저 WebGPU/Canvas2D 런타임과 샌드박스 임베드.** WebGPU에서 Canvas2D로 자동 폴백하는 `createSlideRenderer`, React·Vue·CustomElement(`<pptx5-slide-surface>`) 어댑터, CSP 안전 Studio, **19/19 호스트 오피스 셸 `MessagePort` 임베드 규약**(`pptx5-connect`, `host-fonts-v1`, `document-change-events-v1`, 64 MiB transferable `ArrayBuffer` `loadFile`)을 포함합니다.

## 지원 포맷 및 출력

| 포맷 / 출력 | 읽기 | 쓰기 | 렌더링 | 비고 / 표준 |
| :--- | :---: | :---: | :---: | :--- |
| **ECMA-376 PresentationML** (`.pptx`) | 지원 | 지원 | 지원 | 무손실 OPC ZIP/XML 왕복(주석·PI·CDATA·네임스페이스 URI 보존), 187개 프리셋 도형, `<a:custGeom>`, 41종 WordArt, 9단계 텍스트 캐스케이드, 문맥형 GSUB/GPOS 및 아랍어·인도계 셰이핑, 78개 표 스타일, 11-계열 비캐시 SmartArt 솔버, 73종 `XlChartType` 작성·파싱·컴파일 + 6종 ChartEx(`cx:chart`) 차트 + `c:dTable` + `.xlsx` 동기화, 22종 OMML 수식, 통합 SMIL `<p:timing>` 시크 런타임, 52종 화면 전환 + Morph |
| **PNG / RGBA8 / BGRA8** | 지원 | 지원 | 지원 | 순수 Rust 4x4 MSAA 래스터라이저, 64비트 `DirtyTileBitboard`, 제로카피 WASM 선형 메모리, `render-diff` 픽셀·MAE·RMSE·PSNR·SSIM 검증 |
| **SVG** (`.svg`) | 지원 | 지원 | 지원 | 벡터 슬라이드 내보내기(`pptx5_cli render` / `exportSlideSvg`) 및 `asvg:svgBlip` 디코딩 |
| **벡터 PDF 1.7** (`.pdf`) | — | 지원 | — | 검색 가능한 유니코드 텍스트 레이어(`Type0` `Identity-H` + `/ToUnicode` CMap)를 포함한 통합 결정적 다중 페이지 PDF 1.7 내보내기(`export-pdf` / `pptx5_export_pdf`) |
| **ODF 1.2 프레젠테이션** (`.odp`) | — | 지원 | — | 표, 그라데이션, 발표자 노트, 화면 전환을 포함한 벡터 ODF 1.2 내보내기 |
| **단독 실행 HTML5 플레이어** (`.html`) | — | 지원 | 지원 | CSS3 전환, 클릭 단계 SMIL, `?mode=list` 목록 보기, 실시간 검색 포함 단일 파일 플레이어 |
| **Markdown 및 스토리보드 JSON** | — | 지원 | — | 구조화 개요(`export_presentation_markdown_outline`) 및 발표 시간 추정 스토리보드 JSON |
| **내장 미디어 및 글꼴** | 지원 | 지원 | 지원 | PNG·JPEG·GIF·BMP·TIFF·WMF/EMF/EMF+, CFBF OLE10, SFNT TrueType/CFF + ODTTF 내장 글꼴, 번들 OFL `Carlito`(`PPTX5_FONT_DIR`). 오디오·비디오 프레임은 정적 래스터·SVG·PDF에서 내장 포스터 이미지를 렌더링하며(오디오·비디오 코덱 스트림 미디코딩) 왕복 저장 시 원본 미디어 파트를 무손실 보존하고 `export-html`에서 HTML5 `<video>`/`<audio>` 태그를 출력 |

## 빠른 시작

Rust 1.80 이상(WASM 빌드 시 `wasm32-unknown-unknown` 타깃 필요)과 Node.js 24 이상이 필요합니다.

### Rust 크레이트(`crates.io`) 및 CLI

Rust 프로젝트에 `pptx5`를 추가합니다.

```bash
cargo add pptx5
```

네이티브 CLI는 [GitHub Releases](https://github.com/AquilaXk/pptx5/releases)에서 사전 빌드된 바이너리를 받거나 Git에서 직접 설치(`cargo install --git https://github.com/AquilaXk/pptx5.git pptx5-cli`)할 수 있으며, 소스 체크아웃에서 바로 빌드해 실행할 수도 있습니다.

```bash
git clone https://github.com/AquilaXk/pptx5.git
cd pptx5
cargo build --release -p pptx5-cli --bin pptx5_cli --locked

export PPTX5_FONT_DIR="$PWD/assets/fonts"
./target/release/pptx5_cli init-sample -o sample.pptx
./target/release/pptx5_cli validate sample.pptx
./target/release/pptx5_cli inspect sample.pptx
./target/release/pptx5_cli render sample.pptx 0 slide0.png slide0.svg 96
./target/release/pptx5_cli export-pdf sample.pptx sample.pdf
```

### 로컬 WebAssembly Studio

소스 체크아웃에서 전체 빌드·검증 파이프라인을 실행하거나 CSP 안전 Studio를 띄울 수 있습니다.

```bash
./scripts/build_all.sh
npm run dev   # http://127.0.0.1:4175
```

## API 및 CLI

### Rust 파사드 (`pptx5`)

```rust
use pptx5::{
    build_sample_presentation, extract_pdf_searchable_text, inspect_presentation,
    validate_presentation,
};

let session = build_sample_presentation()?;
let report = inspect_presentation(&session)?;
assert_eq!(report.slide_count, 3);
assert!(validate_presentation(&session)?.valid);
let pdf = session.export_vector_pdf()?;
assert!(pdf.starts_with(b"%PDF-1.7"));
assert!(extract_pdf_searchable_text(&pdf).contains("Quarterly Metrics"));
```

실행 가능한 예제(`crates/pptx5/examples/`):

```bash
cargo run -p pptx5 --example quickstart_build_and_pdf
cargo run -p pptx5 --example query_and_search
cargo run -p pptx5 --example chart_and_table_authoring
cargo run -p pptx5 --example incremental_edit_and_render
```

### 로컬 WebAssembly 런타임 및 임베드 브리지 (`web/`)

`web/`(`pptx5-web`, 비공개 로컬 번들)은 컴파일된 ESM 모듈(12개 하위 경로 export), TypeScript 타입 선언, `--remap-path-prefix`로 빌드한 결정적 `pptx5_wasm.wasm` 바이너리(**76개 export**, 호스트 경로 노출 `0`건), `HtmlCanvas2dSink`, `BrowserWebGpuSink`, React·Vue·CustomElement 어댑터, 호스트 오피스 셸 `MessagePort` 임베드 런타임을 제공합니다. 자세한 사용법은 [web/README.md](web/README.md)에 있습니다.

```ts
import {
  Pptx5PresentationBuilder,
  Pptx5WasmBridge,
  createSlideRenderer,
  instantiatePptx5Wasm,
} from "./web/dist/index.js";

const wasm = await instantiatePptx5Wasm(new URL("./dist/pptx5_wasm.wasm", import.meta.url));
const created = Pptx5WasmBridge.create(wasm);
if (!created.ok) throw new Error(created.reason);

const bridge = created.value;
const sample = bridge.createSample();
if (!sample.ok) throw new Error(sample.reason);

const handle = sample.value;
const mounted = bridge.mountSlide({ handle, slideIndex: 0, dpi: 96 });
if (!mounted.ok) throw new Error(mounted.reason);

const renderer = await createSlideRenderer({ canvas, preferWebGpu: true });
renderer.presentFullFrame({
  rgbaView: bridge.zeroCopyRgbaView({ handle }),
  bgraWords: bridge.zeroCopyBgraWordsView({ handle }),
  width: mounted.value.width,
  height: mounted.value.height,
});

const pdfBytes = bridge.exportPdf({ handle });
bridge.closeSession(handle);

// 새 프레젠테이션을 작성하고 무손실 .pptx 바이트로 내보내기
const builder = Pptx5PresentationBuilder.create({ wasm });
if (builder.ok) {
  const slide = builder.value.addSlide();
  if (slide.ok) {
    slide.value.addText("Quarterly Review", { x: 0.8, y: 0.6, w: 8.4, h: 1.0 });
  }
  const outPptx = builder.value.writePptx();
  builder.value.dispose();
}
```

<details>
<summary>전체 CLI 하위 명령어 및 로컬 <code>web/</code> 하위 경로 export 목록</summary>

| CLI 명령어 | 용도 |
| :--- | :--- |
| `pptx5_cli init-sample -o <out.pptx>` | 제목·표·차트·도형·CJK 텍스트·발표자 노트를 포함한 3슬라이드 샘플 생성 |
| `pptx5_cli render <in.pptx> <slide> <out.png> <out.svg> [dpi]` | 슬라이드를 4x4 MSAA RGBA PNG와 벡터 SVG로 렌더링 |
| `pptx5_cli render-diff <a.png> <b.png> [--threshold <pct>] [--diff-out <out.png>]` | 픽셀·MAE·RMSE·PSNR·SSIM JSON 비교 및 차이 PNG 생성(임계값 초과 시 종료 코드 `2`) |
| `pptx5_cli inspect <in.pptx>` / `validate <in.pptx>` / `diff <a.pptx> <b.pptx>` | 구조 검사, OPC + PresentationML 검증, 의미 기반 슬라이드 비교 |
| `pptx5_cli explain-query <in.pptx> <slide> [profile] [vp...]` / `explain` | 비용 기반 쿼리 옵티마이저 실행 계획 확인 |
| `pptx5_cli export-pdf` / `export-html` / `export-odp` / `roundtrip` | 검색 가능한 결정적 PDF 1.7, 단독 실행 HTML5 플레이어, ODF 1.2 `.odp`, 무손실 왕복 저장 |
| `pptx5_cli bench [<in.pptx>] [iters] [--json]` / `bench_table` / `bench_chart` / `bench_dirty` / `bench-swar` | 구조화 JSON 및 텍스트 마이크로 벤치마크 |

**로컬 `web/` (`pptx5-web`) export (12개):** `.`, `./bridge`, `./sdk`, `./editor`, `./renderers`, `./embed/protocol`, `./embed/host-fonts`, `./adapters/react`, `./adapters/vue`, `./adapters/custom-element`, `./wasm`, `./provenance`.

</details>

## 벤치마크 및 시각 일치율

슬라이드별 상세 일치율 표, 오라클 출처, 런타임 간 결정성 검증, `PPTX5_FONT_DIR` 사용법은 [docs/PIXEL_PARITY_REPORT.md](docs/PIXEL_PARITY_REPORT.md)에, 하위 슬라이드 품질 개선 대기열은 [docs/QUALITY_QUEUE.md](docs/QUALITY_QUEUE.md)에 정리했습니다. 외부 시각 회귀 비교는 오픈소스 헤드리스 PDF-PNG 변환 파이프라인(`soffice` + `pdftoppm`)을 참조하며 상용 데스크톱 제품과의 완전 일치를 뜻하지 않습니다. `.github/workflows/regression.yml`은 **210슬라이드 / 103문서 기준 Linux CI 평균·슬라이드·문서별 최솟값 하한선과 단조 기준선 래칫**을 함께 강제합니다.

| 검증 지표 | Linux CI 강제 / 측정 (`210`슬라이드 / `103`문서) | macOS 측정 (`210`슬라이드 / `103`문서) |
| :--- | ---: | ---: |
| 네이티브 CLI PNG == 브라우저 WASM RGBA8 (업스트림 3슬라이드) | **100.000% `0-LSB`** (`0` 바이트 차이) | **100.000% `0-LSB`** (`0` 바이트 차이) |
| 커스텀 네임스페이스 접두사 패키지 렌더 (`5`개 `.pptx` 문서) | **100.000% `0-LSB`** (`0` 바이트 차이) | **100.000% `0-LSB`** (`0` 바이트 차이) |
| 편집 후 내보내기 + 헤드리스 재열기 (`verify_export_libreoffice.py`) | 왕복 `26`문서(`137`슬라이드), 시각 `8`건(`SSIM 1.0`), 편집 `6`문서 | 왕복 `26`문서(`137`슬라이드), 시각 `8`건(`SSIM 1.0`), 편집 `6`문서 |
| 비캐시 SmartArt 전체 `11`개 계열 외부 비교 | CI 게이트(`verify_smartart_11_families.py`) | **`11/11` 통과** (`SSIM 0.8272`, `IoU±1 76.73%`, `BBox 93.08%`) |
| 헤드리스 참조 전체 슬라이드 `within16` (`96 DPI`) | **`95.149%`** (`±1px` `95.665%`, 게이트 `>= 93.5%`) | **`95.346%`** (`±1px` **`95.865%`**) |
| 헤드리스 참조 전경 영역 `within16` | **`72.377%`** (`±1px` `76.346%`, 게이트 `>= 66.0%`) | **`72.661%`** (`±1px` **`77.225%`**) |
| 헤드리스 참조 Ink IoU / `±1px` Ink IoU | **`85.338%`** / **`92.749%`** (게이트 `>= 88.0%`) | **`85.757%`** / **`93.590%`** |
| 헤드리스 참조 평균 `MAE` (0–255) / `SSIM` | **`4.219`** / **`0.9365`** (게이트 `>= 0.92`) | **`3.911`** / **`0.9403`** |
| 슬라이드·문서별 CI 하한선 (`208`개 게이트 슬라이드 / `103`문서) | `슬라이드/문서 FG >= 9.5%` (최소 `10.12%`), `IoU±1 >= 35.0%` (최소 `36.86%`), `슬라이드 SSIM >= 0.38` (`0.3981`), `문서 SSIM >= 0.65` (`0.6817`) | `min_slide_ssim 0.3981`, `min_deck_ssim 0.6850`, `min_deck_fg 19.76%`, `min_slide_iou 55.55%` |

순수 Rust 벤치마크 (`cargo bench --workspace --locked`):

| 단계 | 중앙값 |
| :--- | ---: |
| SWAR XML 프리 스캔 (`320 KiB`) | `148.46 us` |
| `objects.pptx` 파싱·열기 | `6.98 ms` |
| 레이아웃 해석 (`objects.pptx#3` 표) | `194.75 us` |
| 비용 기반 옵티마이저 (`4`개 프로필) | `4.04 us` |
| `1280x720` 전체 4x4 MSAA 소프트웨어 래스터 | `2.210 ms` |
| 64비트 `DirtyTileBitboard` 증분 편집 | `1.340 ms` |

## 아키텍처

`pptx5`는 엄격한 계층형 크레이트 의존 그래프를 유지합니다. `pptx5-raster`는 `pptx5-opc`, `pptx5-geom`, `pptx5-model`, `pptx5-layout`에만 의존하며(공유 컴파일 씬 타입은 `pptx5-layout::compiled_scene`에 두어 `pptx5-raster -> pptx5-query` 역의존을 차단) `pptx5-wasm`과 `pptx5-cli`는 `pptx5` 파사드 크레이트를 통해 진입합니다. 자세한 구조는 [docs/ARCHITECTURE_SPEC.md](docs/ARCHITECTURE_SPEC.md)에 있습니다.

<details>
<summary>저장소 구조</summary>

```text
pptx5/
├── assets/
│   ├── pptx5-logo.svg   # 프로젝트 벡터 로고
│   └── fonts/           # 번들 SIL OFL 1.1 Carlito 참조 글꼴 (PPTX5_FONT_DIR)
├── crates/
│   ├── pptx5-opc/       # Fail-Closed ZIP/OPC 컨테이너 파서, 관계 해석 및 아카이브 한도
│   ├── pptx5-xml/       # SWAR XML 프리 스캐너, 제로카피 토크나이저 및 네임스페이스 해석기
│   ├── pptx5-geom/      # EMU 연산, 프리셋 도형 경로, 변환 행렬 및 2D/3D 프리미티브
│   ├── pptx5-model/     # PresentationML DOM, 테마, 표, 차트, SmartArt 및 텍스트 런
│   ├── pptx5-layout/    # 마스터·레이아웃 상속, 텍스트 줄바꿈, FontRegistry 및 컴파일 씬 IR
│   ├── pptx5-query/     # 비용 기반 쿼리 플래너, BM25 검색, 의미 diff 및 접근성 점검
│   ├── pptx5-raster/    # 4x4 MSAA 소프트웨어 래스터라이저, DirtyTileBitboard 및 SVG/PDF 코덱
│   ├── pptx5-engine/    # PresentationSession, 증분 편집기, 실행 취소·다시 실행 및 내보내기
│   ├── pptx5/           # 통합 파사드 크레이트, 작성 SDK 및 실행 가능한 doctest
│   ├── pptx5-cli/       # 네이티브 CLI 바이너리 (pptx5_cli)
│   └── pptx5-wasm/      # 제로카피 wasm32-unknown-unknown cdylib (76개 export)
├── web/                 # 비공개 로컬 pptx5-web ESM 런타임, WebGPU/Canvas2D, 임베드 및 Studio
├── benches/             # 순수 Rust 워크스페이스 벤치마크 (engine_benchmarks.rs)
├── docs/                # 아키텍처 명세, 픽셀 일치율 보고서 및 정책 결정 기록
├── scripts/             # 위생 감사, build_all.sh, WASM 런타임 점검 및 시각 일치율 스크립트
└── tests/               # SHA-256으로 검증된 208개 업스트림 .pptx 코퍼스 픽스처
```

</details>

## 개발

```bash
# 전체 로컬 빌드 및 검증 파이프라인
./scripts/build_all.sh

# 개별 검사
python3 scripts/hygiene_audit.py
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked
cargo test --workspace --all-targets --locked
cargo test --workspace --doc --locked
```

- **CI와 정적 분석.** `.github/workflows/ci.yml`이 위생 감사, 포맷 검사, 엄격 Clippy, 엄격 rustdoc, 공개 API 스냅샷 가드, 18개 기능 코퍼스 매트릭스 가드, 벤치마크 및 기준선 회귀 게이트(`benches/baseline.json`), MSRV(`1.80.0`), 다중 OS 테스트 및 실행 가능 `examples/`(Linux·macOS·Windows), 외부 토큰 없이 동작하는 라인 커버리지 하한선(`cargo-llvm-cov`), 자체 왕복 시각·PDF 결정성 게이트, 비순환 WASM 출처 증명 + 12개 ESM export 스모크 + Web Studio E2E 테스트, 선택적 SonarCloud(`sonar-project.properties`)를 실행합니다.
- **보안, 퍼징과 공급망.** `.github/workflows/security.yml`이 커밋 SHA로 고정된 Trivy(`trivy.yaml` 기반 `vuln`·`secret`·`misconfig`), 버전 고정 Semgrep(`p/default`, `p/rust`, `p/javascript`, `p/secrets`, `p/github-actions`), 그리고 격리된 `cargo-fuzz` 타깃 4종(`fuzz/fuzz_targets/`: OPC, XML, PPTX 디코드, 레이아웃·렌더)을 실행합니다. 릴리스 태그에서는 4개 타깃 네이티브 바이너리, `wasm32` Web Studio 번들, CycloneDX SBOM, `SHA256SUMS.txt`를 GitHub Releases에 배포합니다.

## 문서

- [docs/ARCHITECTURE_SPEC.md](docs/ARCHITECTURE_SPEC.md) — 11개 크레이트 계층 아키텍처와 보안 불변 조건
- [docs/PIXEL_PARITY_REPORT.md](docs/PIXEL_PARITY_REPORT.md) — 210슬라이드 / 103문서 Linux CI·macOS 시각 일치율 표, 오라클 출처, 하한선 및 `PPTX5_FONT_DIR`
- [docs/QUALITY_QUEUE.md](docs/QUALITY_QUEUE.md) — `< 30% FG` 하위 슬라이드 품질 개선 대기열, 원인 분석 및 단조 기준선 가드
- [docs/CORPUS_FEATURE_MATRIX.md](docs/CORPUS_FEATURE_MATRIX.md) — 223개 문서 × 18개 기능 코퍼스 커버리지 매트릭스
- [fuzz/README.md](fuzz/README.md) — 격리 `cargo-fuzz` 커버리지 기반 퍼징 타깃 안내
- [docs/policy-decisions.md](docs/policy-decisions.md) — 엔지니어링 정책 및 기본값 결정 기록
- [docs/01_MASTER_PLAN.md](docs/01_MASTER_PLAN.md), [docs/02_ECMA376_ARCHITECTURE.md](docs/02_ECMA376_ARCHITECTURE.md), [docs/03_CORE_ENGINE_100_PARITY_PLAN.md](docs/03_CORE_ENGINE_100_PARITY_PLAN.md) — 서브시스템 계획 문서
- [web/README.md](web/README.md) — 로컬 `pptx5-web` Studio 및 임베드 프로토콜 안내
- [CHANGELOG.md](CHANGELOG.md), [CONTRIBUTING.md](CONTRIBUTING.md), [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md), [SECURITY.md](SECURITY.md), [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)

## 피드백

버그나 렌더링 차이를 발견했다면 [이슈](https://github.com/AquilaXk/pptx5/issues/new/choose)를 남겨 주세요. 질문, 아이디어, 연동 사례는 [Discussions](https://github.com/AquilaXk/pptx5/discussions)에 올려 주세요.

## 후원

`pptx5`는 무료 오픈소스입니다. 후원금은 엔진 개발과 CI 유지 비용에 쓰입니다. 후원은 [github.com/sponsors/AquilaXk](https://github.com/sponsors/AquilaXk)에서 할 수 있습니다.

### 후원자

여러분의 이름을 기다립니다. [후원하기](https://github.com/sponsors/AquilaXk)

## 보안

취약점은 [SECURITY.md](SECURITY.md)에 적힌 방법으로 비공개 제보해 주십시오. 공개 이슈로 올리지 마십시오.

## 라이선스

`MIT OR Apache-2.0` 듀얼 라이선스로 배포합니다. 자세한 내용은 [LICENSE](LICENSE)와 [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)를 참고하십시오.
