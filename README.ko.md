<h1 align="center">pptx5</h1>

<p align="center">
  외부 의존성 없이 순수 Rust로 구현한 ECMA-376 PresentationML(<code>.pptx</code>) 엔진, 4x4 MSAA 렌더러, WebAssembly SDK입니다.
</p>

<p align="center">
  <a href="https://github.com/AquilaXk/pptx5/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/AquilaXk/pptx5/actions/workflows/ci.yml/badge.svg?branch=main&style=flat-square"></a>
  <a href="https://github.com/AquilaXk/pptx5/actions/workflows/security.yml"><img alt="Security" src="https://github.com/AquilaXk/pptx5/actions/workflows/security.yml/badge.svg?branch=main&style=flat-square"></a>
  <a href="https://github.com/AquilaXk/pptx5/releases"><img alt="Release" src="https://img.shields.io/github/v/release/AquilaXk/pptx5?include_prereleases&style=flat-square"></a>
  <a href="https://www.npmjs.com/package/@aquilaxk/pptx5-wasm"><img alt="npm" src="https://img.shields.io/npm/v/%40aquilaxk%2Fpptx5-wasm?style=flat-square&logo=npm"></a>
  <a href="LICENSE"><img alt="License" src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue?style=flat-square"></a>
  <a href="https://github.com/sponsors/AquilaXk"><img alt="GitHub Sponsors" src="https://img.shields.io/github/sponsors/AquilaXk?style=flat-square&logo=githubsponsors&label=Sponsors"></a>
</p>

<p align="center">
  <a href="#빠른-시작"><b>빠른 시작</b></a> ·
  <a href="#npm--webassembly-sdk"><b>npm SDK</b></a> ·
  <a href="#아키텍처"><b>아키텍처</b></a> ·
  <a href="#개발"><b>개발</b></a> ·
  <a href="README.md">English</a> | 한국어
</p>

`pptx5`는 **외부 의존성 없는 11개 Rust 크레이트**와 무의존 **WebAssembly npm 패키지**(`@aquilaxk/pptx5-wasm`)로 ECMA-376 PresentationML(`.pptx`) 문서를 파싱, 조회, 편집, 렌더링, 내보내기합니다. 중복을 제거한 **208개 업스트림 `.pptx` 코퍼스**로 검증합니다.

## 주요 기능

- **외부 의존성 0개.** `Cargo.lock`에는 워크스페이스 크레이트 11개만 들어 있으며 `@aquilaxk/pptx5-wasm`도 외부 npm 런타임 의존성을 두지 않습니다.
- **메모리 안전성과 Fail-Closed 입력 방어.** 11개 크레이트 전체에 `#![forbid(unsafe_code)]`를 적용했고(`unsafe` 블록 `0`개, `allow(unsafe_code)` `0`개, 라이브러리 `.unwrap()`·`todo!()` `0`개) `ArchiveLimits`가 ZIP·XML·코덱 폭탄이나 손상된 입력을 거부합니다.
- **4x4 MSAA 벡터·래스터 엔진.** 순수 Rust 소프트웨어 래스터라이저와 SVG 내보내기를 갖추었습니다. 64비트 `DirtyTileBitboard` 증분 다시 그리기로 `1280x720` 편집을 중앙값 `1.340 ms`에 끝내며, 네이티브 `pptx5_cli` PNG와 브라우저 `wasm32` RGBA8 사이에서 **100.000% `0-LSB` 바이트 일치**를 확인합니다.
- **비용 기반 쿼리 옵티마이저.** `Balanced`, `LowLatency`, `LowMemory`, `InteractiveTile` 프로필을 고르는 슬라이드 쿼리 플래너와 `explain-query`, BM25 전문 검색, 의미 기반 문서 비교(`diff`), 접근성 점검을 제공합니다.
- **작성 SDK와 다중 포맷 내보내기.** 실행 취소·다시 실행, 차트, 표, 발표자 노트를 포함한 슬라이드를 작성·수정하고 `.pptx`, `.pdf`, `.odp`, 단독 실행 HTML 플레이어, SVG, Markdown, 스토리보드 JSON으로 내보냅니다.
- **브라우저 WebGPU/Canvas2D 런타임과 샌드박스 임베드.** WebGPU에서 Canvas2D로 자동 폴백하는 `createSlideRenderer`, React·Vue·CustomElement(`<pptx5-slide-surface>`) 어댑터, CSP 안전 Studio, **19/19 호스트 오피스 셸 `MessagePort` 임베드 규약**(`pptx5-connect`, `host-fonts-v1`, `document-change-events-v1`, 64 MiB transferable `ArrayBuffer` `loadFile`)을 포함합니다.

<details>
<summary>헤드리스 참조 렌더러 시각 일치율 (96 DPI, 비어 있지 않은 36개 슬라이드 / 23개 문서)</summary>

`.github/workflows/regression.yml`에서 양방향 대칭 `±1px`(`(our->ref) AND (ref->our)`) 지표와 CI 회귀 기준(`--min-w16 90.0 --min-fg-w16 55.0 --min-ssim 0.88`)으로 측정한 결과입니다.

| 지표 | 36슬라이드 / 23문서 평균 |
| :--- | ---: |
| 전체 슬라이드 정확 일치 (`0-LSB`) | **89.001%** |
| 전체 슬라이드 `within16` | **93.890%** |
| 전체 슬라이드 대칭 `±1px within16` | **94.377%** |
| **전경 영역 `within16`** | **61.118%** |
| **전경 영역 대칭 `±1px within16`** | **65.044%** |
| 평균 절대 오차 (`MAE`, 0–255) | **6.215** |
| 구조적 유사도 (`SSIM`) | **0.9080** |

주요 업스트림 슬라이드 결과:
- `shp-autoshape-adjustments.pptx#0`: `w16 99.96%`, `FG±1 93.97%`, `MAE 0.019`, `SSIM 0.9998`
- `SmartArt.pptx#0`: `w16 99.55%`, `FG_w16 98.27%`, `MAE 0.231`, `SSIM 0.9984`
- `dml-effect.pptx#0`: `w16 99.70%`, `FG±1 94.01%`, `MAE 0.169`, `SSIM 0.9969`
- `test.pptx#2`: `w16 99.28%`, `FG±1 99.33%`, `MAE 0.924`, `SSIM 0.9840`
- `objects.pptx#16` (SmartArt): `w16 98.90%`, `FG±1 90.90%`, `MAE 1.247`, `SSIM 0.9842`
- `docs__example__table-stale-frame__source.pptx#0`: `w16 99.02%`, `FG±1 95.50%`, `MAE 0.848`, `SSIM 0.9805`
- `pie-chart.pptx#0`: `w16 95.83%`, `FG_w16 73.58%`, `MAE 5.835`, `SSIM 0.9301`
- `docs__example__embedded-font__source.pptx#0`: `w16 96.07%`, `FG±1 96.04%`, `MAE 4.683`, `SSIM 0.9292`

</details>

## 빠른 시작

Rust 1.80 이상(WASM 빌드 시 `wasm32-unknown-unknown` 타깃 필요)과 Node.js 24 이상이 필요합니다.

### Rust CLI

```bash
git clone https://github.com/AquilaXk/pptx5.git
cd pptx5
cargo build --release -p pptx5-cli --bin pptx5_cli --locked

./target/release/pptx5_cli inspect deck.pptx
./target/release/pptx5_cli render deck.pptx 0 slide0.png slide0.svg 96
./target/release/pptx5_cli export-pdf deck.pptx deck.pdf
```

### npm SDK 및 대화형 Studio

```bash
npm install @aquilaxk/pptx5-wasm
```

소스 체크아웃에서 무의존 CSP 안전 대화형 Studio를 실행합니다.

```bash
npm run dev   # http://127.0.0.1:4175
```

## npm & WebAssembly SDK

`@aquilaxk/pptx5-wasm`은 컴파일된 ESM 모듈, TypeScript 타입 선언, `--remap-path-prefix`로 빌드한 결정적 `pptx5_wasm.wasm` 바이너리(**75개 export**, 호스트 경로 노출 `0`건), `HtmlCanvas2dSink`, `BrowserWebGpuSink`, React·Vue·CustomElement 어댑터, 호스트 오피스 셸 `MessagePort` 임베드 런타임을 함께 배포합니다. 하위 경로 export와 임베드 규약 상세는 [web/README.md](web/README.md)에 있습니다.

```ts
import {
  Pptx5PresentationBuilder,
  Pptx5WasmBridge,
  createSlideRenderer,
  instantiatePptx5Wasm,
} from "@aquilaxk/pptx5-wasm";

const wasm = await instantiatePptx5Wasm(new URL("./pptx5_wasm.wasm", import.meta.url));
const created = Pptx5WasmBridge.create(wasm);
if (!created.ok) throw new Error(created.reason);

const bridge = created.value;
const opened = bridge.openSession(pptxBytes);
if (!opened.ok) throw new Error(opened.reason);

const handle = opened.value;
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

## 아키텍처

`pptx5`는 엄격한 계층형 크레이트 의존 그래프를 유지합니다. `pptx5-raster`는 `pptx5-opc`, `pptx5-geom`, `pptx5-model`, `pptx5-layout`에만 의존하며(공유 컴파일 씬 타입은 `pptx5-layout::compiled_scene`에 두어 `pptx5-raster -> pptx5-query` 역의존을 차단) `pptx5-wasm`과 `pptx5-cli`는 `pptx5` 파사드 크레이트를 통해 진입합니다.

<details>
<summary>저장소 구조</summary>

```
pptx5/
├── crates/
│   ├── pptx5-opc/       # Fail-Closed ZIP/OPC 컨테이너 파서, 관계 해석 및 아카이브 한도
│   ├── pptx5-xml/       # SWAR XML 프리 스캐너, 제로카피 토크나이저 및 네임스페이스 해석기
│   ├── pptx5-geom/      # EMU 연산, 프리셋 도형 경로, 변환 행렬 및 2D/3D 프리미티브
│   ├── pptx5-model/     # PresentationML DOM, 테마, 표, 차트, SmartArt 및 텍스트 런
│   ├── pptx5-layout/    # 마스터·레이아웃 상속, 텍스트 줄바꿈 및 컴파일 씬 IR
│   ├── pptx5-query/     # 비용 기반 쿼리 플래너, BM25 검색, 의미 diff 및 접근성 점검
│   ├── pptx5-raster/    # 4x4 MSAA 소프트웨어 래스터라이저, DirtyTileBitboard 및 SVG/PDF 코덱
│   ├── pptx5-engine/    # PresentationSession, 증분 편집기, 실행 취소·다시 실행 및 내보내기
│   ├── pptx5/           # 통합 파사드 크레이트 및 작성 SDK
│   ├── pptx5-cli/       # 네이티브 CLI 바이너리 (pptx5_cli)
│   └── pptx5-wasm/      # 제로카피 wasm32-unknown-unknown cdylib (75개 export)
├── web/                 # @aquilaxk/pptx5-wasm ESM 런타임, WebGPU/Canvas2D, 임베드 및 Studio
├── benches/             # 순수 Rust 워크스페이스 벤치마크 (engine_benchmarks.rs)
├── docs/                # 아키텍처 및 엔진 동등성 계획 문서
├── scripts/             # 클린룸 감사, WASM 런타임 점검 및 시각 일치율 검증 스크립트
└── tests/               # SHA-256으로 검증된 208개 업스트림 .pptx 코퍼스 픽스처
```

</details>

### 검증된 11개 크레이트 지표

- **워크스페이스와 안전성:** 11개 워크스페이스 크레이트(`0.7.0`, MSRV `1.80`), `Cargo.lock` 외부 크레이트 `0`개, 전역 기본 Clippy 린트 억제 없는 중앙 `[workspace.lints]`, `11/11` 크레이트 `#![forbid(unsafe_code)]`, 확장 공개 오류·API 열거형에 `#[non_exhaustive]` 적용, 2,000줄 초과 소스 파일 `0`개(최대 `1,899` LOC), 공개 rustdoc 문서화율 `53.1%`(`886 / 1,670` 공개 항목).
- **코드 규모와 테스트:** 프로덕션 Rust `82,213` LOC, TypeScript 소스 `4,256` LOC, Rust 테스트 `11,663` LOC(Rust 테스트/프로덕션 비율 `14.19%`). 전체 코퍼스 왕복 + 실행 취소/다시 실행, `pptx5_cli` 바이너리 테스트 18건, 무의존 델타 디버깅 속성 축소기와 코퍼스 변이 퍼저(`crates/pptx5-engine/tests/proptest_and_fuzz.rs`)를 포함해 **Rust 테스트 297건 통과(`0`건 실패, `0`건 건너뜀)**, **npm E2E 테스트 10/10건 통과**(`0`건 건너뜀, 실제 업스트림 슬라이드 3건에서 네이티브==WASM 100.000% `0-LSB` 일치).
- **업스트림 코퍼스:** `tests/fixtures/upstream_samples/MANIFEST.sha256.tsv`에 SHA-256으로 고정한 중복 제거 `.pptx` 문서 `208`건(누락 `0`, 불일치 `0`, 중복 `0`). 업스트림 라이선스·출처 고지는 [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)에 있습니다.
- **순수 Rust 벤치마크 (`cargo bench --workspace --locked`):**
  - SWAR XML 프리 스캔 (`320 KiB`): 중앙값 `148.46 us`
  - `objects.pptx` 파싱·열기: 중앙값 `6.98 ms`
  - 레이아웃 해석 (`objects.pptx#3` 표): 중앙값 `194.75 us`
  - 비용 기반 옵티마이저 (`4`개 프로필): 중앙값 `4.04 us`
  - `1280x720` 전체 4x4 MSAA 소프트웨어 래스터: 중앙값 `2.210 ms`
  - 64비트 `DirtyTileBitboard` 증분 편집: 중앙값 `1.340 ms`

## 개발

```bash
# Rust 검사, 테스트, 문서 빌드, 벤치마크
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked
cargo test --release --workspace --locked
cargo bench --workspace --locked

# 결정적 WASM 빌드, 출처 증명 검증, npm 테스트, 패키지 점검
RUSTFLAGS="--remap-path-prefix=$PWD=/pptx5 --remap-path-prefix=$HOME=/home" \
  cargo build --release -p pptx5-wasm --target wasm32-unknown-unknown --locked
npm run build
npm run verify:provenance
npm test
npm run pack:check
node web/dev-server.mjs --check
node scripts/verify_wasm_runtime.mjs

# 클린룸·무의존·unsafe·코퍼스 SHA-256 감사
python3 scripts/cleanroom_audit.py
```

- **CI와 정적 분석.** `.github/workflows/ci.yml`이 클린룸 감사, 포맷 검사, 엄격 Clippy, 엄격 rustdoc, 벤치마크, MSRV(`1.80.0`), 다중 OS 테스트(Linux·macOS·Windows), 비순환 WASM 출처 증명 + npm E2E 테스트, SonarCloud(`sonar-project.properties`)를 실행합니다.
- **보안과 공급망.** `.github/workflows/security.yml`이 Trivy(`trivy.yaml` 기반 `vuln`·`secret`·`misconfig`)와 버전 고정 Semgrep(`p/default`, `p/rust`, `p/javascript`, `p/secrets`, `p/github-actions`)을 실행합니다. 릴리스 태그에서는 CycloneDX SBOM, `SHA256SUMS.txt`, Sigstore provenance를 포함한 npm OIDC Trusted Publishing을 수행합니다.
- **기여 및 변경 이력.** [CONTRIBUTING.md](CONTRIBUTING.md), [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md), [CHANGELOG.md](CHANGELOG.md)를 참고하십시오.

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
