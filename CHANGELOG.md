# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

<!-- next-header -->

## [Unreleased]

## [0.9.0] - 2026-12-21

### Added

- Select diagnostics scopes through AccessKit in consumer artifact plans.
- Assign stable file group keys independently of diagnostic labels. Retained roots preserve valid scope selections and collapsed groups across projection updates.

### Changed

- Use a dedicated dependency cache for trusted local Docker coverage builds.
- When constructing a DiagnosticLocation literal, supply the optional file_group_key field or use DiagnosticLocation::new. Exhaustive interaction matches must handle DiagnosticsScopeActivation.

## [0.8.5] - 2026-12-19

### Changed

- Separate UI state, rendering, input handling and contract tests into smaller modules while preserving the public API.
- Enforce the 200-line implementation limit on staged files, pull requests and release candidates.

## [0.8.4] - 2026-12-19

### Fixed

- Preserve an active group name, selection and pending rename when the host projects the same editor again. Invalidate stale edits on replacement and respect the host label after a combined rename and color change.
- Keep Unicode selection ranges valid during editing and clear invalid IME composition ranges.

### Changed

- Refresh transitive dependencies and use katana-ast-lint 0.6.0 for development checks.

## [0.8.3] - 2026-12-16

### Fixed

- Raster host で小数の論理Y座標にあるホバー背景をヒット領域の行境界に揃える。 (#237)

### Changed

- egui、eframe、egui-winit を 0.38.1 に更新した。

## [0.8.2] - 2026-12-15

### Fixed

- Raster host で Markdown の H1 を通常ウェイトで描画する。 (#233)
- 端末切断時に使用中の Cargo 一時出力を保護し、処理の終了後に回収する。 (#234)

### Changed

- ローカル共有依存キャッシュの上限を 4 GiB に揃えた。 (#234)
- 直接依存の最新安定版を確認し、推移依存を互換範囲内で更新した。

## [0.8.1] - 2026-12-14

### Added

- Expose grid cell line measurement through raster surface and storybook hosts.

## [0.8.0] - 2026-12-14

### Fixed

- Grid セルの折り返し描画と clip を修正し、フォントロール・折り返し方式・描画に一致する行数計測を追加した。 (#225, #226)
- テキストの行間と基準線の計測を実際のフォントと描画位置に合わせた。 (#224)
- hover 描画領域を自然な行高・通常の hit 判定・後続要素の配置から独立して指定できるようにした。 (#223)

### Changed

- `GridCellAppearance` に `font_role` と `wrap_mode` を追加した。Rust の構造体リテラルでこの型を構築している利用者は、新フィールドを指定するか `..Default::default()` を追加する必要がある。
- clean coverage の一時 target を実行ごとに分離し、証跡保存後の回収と容量確認を行う。 (#219)
- 依存ライブラリを最新の安定版に更新した。

## [0.7.12] - 2026-12-13

### Changed

- 全量検査の開始前に資源不足と重い検査の競合を検出する。 (#222)
- 依存ライブラリを最新の安定版に更新する。

## [0.7.11] - 2026-12-09

### Fixed

- Raster host の Grid で、端数スクロール時に親クリップの下端で罫線が欠ける問題を修正。 (#214)
- Grid の隣接列の共有縦罫線を1論理ピクセルに揃える。 (#215)
- 動画書き出しの子プロセスが無出力で失敗した際に終了状態を表示する。

### Changed

- README に公式製品ページへのリンクを追加。 (#216)
- 推移的依存を互換範囲内で更新。

## [0.7.10] - 2026-12-08

### Fixed

- Raster host の Grid で、隣接行の通常の横罫線を1論理ピクセルに揃える。 (#212)

## [0.7.9] - 2026-12-08

### Fixed

- FileTree のコンテキストメニューで、描画パスが破棄されても確定したキーボード選択を一度だけ配送する。 (#206)
- `KucOrderedHistoryPort::resolve_at_boundary` で、同じ入力内の Undo/Redo より前に受理した本文変更と選択を取得できる。 (#207)
- ポインタ操作から復元した本文選択を、入力のない次のフレームでも保持する。 (#208)
- 同じタブグループ改名要求を再投影した場合も、表示確定後に開始を一度だけ通知する。 (#209)
- 小数オフセットでスクロールするグリッドの罫線を、表示先の画素に揃える。 (#210)

### Changed

- `resvg` を 0.51、`serde_json` を 1.0.157、`sha2` を 0.11.3 に更新し、推移的依存を互換範囲内で更新した。

## [0.7.7] - 2026-12-03

- メタデータ限定 CI の各 OS 検査で検証済み証跡を正しく再利用。

## [0.7.6] - 2026-12-03

- メタデータ限定 CI で検証対象コミットの照合が失敗する問題を修正。

## [0.7.5] - 2026-12-03

- バージョンのみの変更で検証済み証跡を安全に再利用できるよう、公開前の判定を修正。

## [0.7.4] - 2026-12-03

- メタデータのみの公開候補に対する証跡探索と CI 判定を修正。

## [0.7.3] - 2026-12-03

- 公開証跡の安全な再利用と重複ガードを改善。
- カバレッジ性能計測のネットワーク条件を固定。
- egui / eframe を 0.38、windows-sys を 0.101 に更新。egui 専用接続口は egui 0.38 の型を使用。

## [0.7.2] - 2026-11-29

- 公開候補の検証と配布物作成を並行し、マージ後の重複作業を削減。
- CI のレビュー待機、Windows の検査とカバレッジ集計の判定を修正。

## [0.7.1] - 2026-11-29

- レビューと CI の開始競合、および版更新時のフック誤判定を修正。

## [0.7.0] - 2026-11-27

### Added

- 保持型ルートに階層パンくず、プレビュー操作・アウトラインとスクロール表示を投影する公開契約を追加。
- 診断一覧のグループ開閉、一括修正の確認・取消、行の補助操作と任意の行アクティベーション遷移を追加。
- ショートカット専用の全体操作、空白提出を拒否するソース入力ポリシー、検索artifactの再実行・キー操作を追加。
- coverage専用Dockerキャッシュの容量・参照状態表示、参照保護付き回収と実Docker回帰を追加。

### Fixed

- StatusBarのtone、ProgressBar・明示寸法のEntry・空Scroll・Filled Cardの描画とhit判定を修正。
- gutter、前方削除、IMEの文書切替、選択のviewport clipとキーボード修飾キーを修正。
- 同一タブのlease再同期時に確定名を改名draftへ反映し、操作を持たないサブメニュー親を展開可能化。

### Changed

- 公開KAL 0.5.4の検出範囲を既存の閾値で検証する。


## [0.6.0] - 2026-10-27

### Added

- Add opt-in group rename notifications, independent group colors, nearest ghost-center drop policy, and typed tab proposal origins (#114, #115, #116, #117).
- Add per-mode query history keyboard navigation with draft restoration and ordered IME-aware input (#120).
- Add host-defined global menu/shortcut actions with authenticated one-shot root delivery (#121).
- Project UTF-8 search matches to whole-grapheme display highlights while preserving logical ranges (#122).

### Fixed

- Delete the selected text range on Backspace, preserve pointer dismissal behavior, and exclude clipped tabs from nearest-drop candidates.

## [0.5.1] - 2026-10-27

### Changed

- Refresh GitHub Actions revisions and compatible Rust dependencies, retaining egui/eframe 0.36 public API compatibility.

## [0.4.2] - 2026-10-19

### Fixed

- Allow per-Card child indentation via `UiCommonProps::child_indent`, retaining the legacy 16px default across raster drawing, measurement, and hit testing (#83).

## [0.4.1] - 2026-10-02

### Added

- Added an opt-in native IME evidence verifier API and registry-installable `kuc-native-ime-verify` CLI, with independent run bindings and trusted artifact digests.
- Added a generic OS-event producer, root rendering observations, and three-platform compile/contract CI for Issue #81. Windows/Linux IME behavior remains a documented hypothesis; native IME artifacts have not been acquired.

## [0.4.0] - 2026-09-30

### Added

- Added `ConsumerArtifactPlanV2` and `ConsumerArtifactPlanIssuer::issue_v2` for arbitrary validated generic consumer-artifact stages while retaining the fixed v1 full-editor plan (Issue #79).

## [0.3.17] - 2026-09-26

### Fixed

- Kept the direct physical blit path for requests clipped by a source or destination canvas boundary (Issue #62).
- Added `just` and `cargo-llvm-cov` versions to reusable release-evidence identity checks.

## [0.3.16] - 2026-09-26

### Changed

- Updated the Storybook development dependency to `katana-markdown-model` 0.2.3 and refreshed compatible lockfile resolutions.

## [0.3.15] - 2026-09-24

- Corrective release; release evidence is recorded in `docs/release/v0.3.15.md`.

### Fixed

- Restored document-coordinate interaction-hit collection before viewport clipping so deeply scrolled accordion actions remain reachable (Issue #52).
- Corrected horizontal viewport-origin handling when `area.x` is nonzero (Issue #52).

## [0.3.13] - 2026-09-23

### Fixed

- Pinned the Linux emoji catalog and runtime font inputs so platform text rendering remains deterministic.

## [0.3.12] - 2026-09-22

### Fixed

- Corrected canvas blit boundaries and release evidence identity checks (Issue #62).
- Added `PlatformTextFaceSelection::CandidateChain` and deterministic font selection for public consumers.
- Restored viewport hit-collection cutoff and highlight alpha-compositing behavior.

## [0.3.11] - 2026-09-13

### Added

- Added an optional `text-highlight-background` theme token for document marks while preserving the existing default color (Issue #52).

- Added independent, opt-in typography overrides for `heading-4`, `heading-5`, and `heading-6`, preserving existing and unconfigured role metrics (Issue #52).
- Added `IssuedConsumerArtifactPlan::execute_next_with_evidence_error` and `ConsumerArtifactPlanExecutionError` so consumers can distinguish Unicode evidence failures by type while existing `execute_next` callers retain their error contract (Issue #57).

### Fixed

- Preserved the selected candidate font face across weight/style/stretch differences instead of silently using a system fallback (Issue #52).
- Kept wrapped link action regions on their displayed lines, including scrolled document and viewport coordinates (Issue #52).
- Included the fractional bottom edge in document text and button node/action hit regions without changing the logical layout cursor (Issue #52).
- Aligned fixed-height document rows and their hit regions using the same fractional vertical center offset (Issue #52).
- Preserved inline-code and monospace font selection from span measurement through rich-line rendering (Issue #52).
- Preserved fractional document row positions when the public hover helper wraps visible or scrolled text (Issue #52).
- Matched fractional scroll visibility between hover rendering and action hits, and retained later children in partially visible hover surfaces (Issue #52).
- Kept absolute media controls visible during partial scrolling and applied ScrollArea offsets once (Issue #52).

## [0.3.10] - 2026-09-13

### Fixed

- Corrected the legacy document-typography coordinate regression.
- Connected KUC's Unicode evidence pin resolver so consumer artifacts execute without host policy injection.

## [0.3.9] - 2026-09-12

- Published the corrective consumer-boundary release; public API and verification details are recorded in `docs/release/v0.3.9.md`.

## [0.3.8] - 2026-09-09

- Published the unified consumer-contract release; public scope and verification details are recorded in `docs/release/v0.3.8.md`.

## [0.3.7] - 2026-09-05

### Added

- Added role-specific document typography with renderer, Storybook-host, surface-host, measurement, and hit-geometry integration.

## [0.3.6] - 2026-09-05

### Added

- Added typed, opt-in canonical proportional and monospace face selection to the public raster host APIs: `UiTreeCanvasRenderer`, `UiTreeStorybookHost`, and `UiTreeSurfaceHost` (Issue #41).

### Fixed

- Preserved the existing `System` generic-family default and emoji contract while allowing registry-only consumers to reproduce their platform candidate policy without path or Git overrides.

### Changed

- Audited direct and transitive dependencies and updated compatible `Cargo.lock` resolutions before the release gate.

## [0.3.5] - 2026-09-04

### Added

- Published the additive, framework-neutral `raster_host` API required by registry consumers, including the `raster-host` feature for KDV document rendering (Issues #35 and #37).
- Published typed per-side custom grid borders and the ScrollArea/Grid atomic-layout contract through the public `katana-ui-core` crate.

### Fixed

- Restored registry-only KDV compatibility without path or Git dependency overrides, while preserving Storybook's legacy root facade compatibility.

## [0.3.4] - 2026-09-02

### Added

- Added an additive opaque writer for variable-viewport full-motion sequences that normalizes KUC-issued frames into one fixed-canvas GIF/MP4 artifact without exposing raster or paint-plan internals (Issue #34).
- Added a dedicated versioned manifest that binds source viewport dimensions and PNG hashes, normalized source/decode hashes, root provenance, and Unicode/IME/hit-test/AccessKit evidence.

### Changed

- Updated compatible transitive dependencies while preserving the complete release quality gates.

### Fixed

- Preserved the existing fixed-dimension `write_opaque` contract while allowing resize stages to use the new variable-viewport path without consumer-side compositing or input rewriting.

## [0.3.2] - 2026-08-30

### Added

- Added a generic typed pointer gesture contract for pan, smooth-scroll, pinch/trackpad zoom, and fullscreen state propagation through KUC-owned hit targets.
- Added the retained full-editor root projection and cross-platform text-raster evidence required by downstream editor hosts.
- Added issue-first dependency-evidence hooks and post-publication branch/worktree cleanup automation.

### Changed

- Consolidated all outstanding KUC release requirements into one patch release and updated compatible direct, transitive, and lockfile dependencies.
- Kept crates.io publication in GitHub Actions, including a tag-bound retry workflow; local registry login is not part of the release flow.

### Fixed

- Added real `egui::RawInput` pointer-resolution regressions and restored strict line/function coverage requirements without exclusions or threshold changes.
- Preserved legacy opaque host-token behavior while applying explicit command-family identities only through the versioned envelope.

## [0.3.1] - 2026-08-28

### Added

- Added framework-neutral platform text and SVG raster runtimes with deterministic layout, color emoji, grapheme hit-testing, and cache contracts.
- Added generic text-surface and command-chrome models plus the optional KUC-owned egui adapter for text, toolbar, floating toolbar, search, context-menu, IME, and accessibility integration.
- Added host-projected opaque command-family identities through a versioned token envelope without adding required fields to existing public presentation struct literals.

### Changed

- Updated compatible direct and transitive dependencies without changing release quality gates.
- Extended strict Linux coverage to all publishable runtime and adapter crates, including deterministic font and motion-artifact prerequisites.

### Fixed

- Preserved legacy host-token decoding and rendering behavior while rejecting duplicate explicitly projected command families and unknown envelope versions fail closed.

## [0.3.0] - 2026-08-02

### Fixed

- Preserved generic grid-line visibility through the public grid model and typed render props, including backward-compatible defaults for existing consumers.

## [0.2.0] - 2026-07-30

### Added

- Added a format-neutral, two-dimensional virtualized grid with fixed and variable tracks, frozen rows and columns, bounded visible-cell materialization, merged-cell spans, and typed cell appearance.
- Added typed pointer hit-testing, keyboard navigation, active-cell state, and range selection through the public KUC API.
- Added a public consumer contract for KDV `v0.4.0` without document-format semantics or framework-specific dependencies.

### Changed

- Updated compatible direct and transitive dependencies before the release gate.

## [0.1.2] - 2026-06-24

### Added

- Added a unified `UiTreeInteractionTarget` contract for host action, hover node, cursor, and node hit resolution.
- Extended the Storybook interaction surface so hosts can consume rendered KUC targets without reconstructing row or control geometry.

## [0.1.1] - 2026-06-24

### Added

- Added typed `UiContextMenuItem` host actions and task-state payloads so hosts can consume context-menu selections without parsing item ids.
- Added Storybook host query support for resolving rendered context-menu item hits to `UiHostActionPlan`.

### Fixed

- Kept the Storybook crate private/internal and restored release publishing to the public `katana-ui-core` crate only.

<!-- next-url -->
