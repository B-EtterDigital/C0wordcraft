# Patch debt: lines of ours inside upstream files

All substantive host code lives in new files. This table counts every modified upstream file,
including replacement lines, brace/indentation changes and Cargo's dependency bookkeeping.
The `Lines` column is the added column of
`git diff --numstat --diff-filter=M <upstream> HEAD -- . ':!c0'`, where `<upstream>` is the upstream
commit c0/main was last merged with (6ef13b2cc8a6 since the 20261119 pull). It is not a net line count.
New files and everything under `c0/` are excluded.

| File | Lines | What | Why | Offered upstream |
|---|---|---|---|---|
| `Cargo.lock` | 1 | Register the workspace base64 dependency for ui-egui (cargo names it `base64 0.23.1`, two versions are in the graph) | Keep locked builds reproducible | Not yet |
| `apps/wordcraft-web/Cargo.toml` | 3 | Default-off `page-control` feature enables rfd's file-handle-inner accessor; existing serde_json reused | Build the existing binary as an embeddable guest with bounded picker reads | Not yet (generic feature hook) |
| `apps/wordcraft-web/src/main.rs` | 2 | Declare `page_control` for wasm and native tests when the feature is enabled | Keep native feature tests compiled (K-41) | Not yet |
| `apps/wordcraft-web/src/web.rs` | 7 | Name/pass the WebRunner (4 added, 1 replaced); attach the bridge (2); expose the existing picker file-count cap to the page picker (1 replaced) | Answer requests without presentation and preserve the upstream count limit | Not yet (generic attachment seams) |
| `crates/ui-egui/Cargo.toml` | 1 | Existing workspace base64 dependency | Strict file payload validation in the host module | Not yet |
| `crates/ui-egui/src/app/commands.rs` | 5 | `ui_command` seam (3, moved from `lib.rs`); allow `ui.titleBar` and `ui.communityLinks` with no document (2, moved from `lib.rs`) | Host title/community switches through the existing command path | Not yet (generic embeddability switches/seam) |
| `crates/ui-egui/src/app/frame.rs` | 1 | The side-pane call goes through the host dock wrapper (1 replaced; moved from `lib.rs`) | Folded right dock in the host | Not yet (generic seam) |
| `crates/ui-egui/src/backstage.rs` | 1 | `bottom_links` leaves the existing Discord footer entry out when community links are hidden (1 replaced; upstream's scrolling menu reads the list, so the switch moved there) | Keep About while suppressing promotion | Not yet (generic switch) |
| `crates/ui-egui/src/chrome.rs` | 5 | Return when the title row is hidden (3); gate the Discord pill and its room in the title fit on Discord and community links (2 replaced; upstream moved the pill sizing into `TitleBarFit`) | The host owns its title and community chrome | Not yet (generic switches) |
| `crates/ui-egui/src/control/handler.rs` | 1 | One `c0.*` dispatch arm (moved from `control.rs` when upstream split it into a module) | All host requests use the real control queue | Not yet (fork namespace) |
| `crates/ui-egui/src/dialogs/dispatch.rs` | 3 | Delegate the existing promotional About block to the host helper (1 replaced, 5 removed; moved from `dialogs.rs`), and pass the community-links switch into upstream's new `about_dialog` (call site and signature, 2) | Retain WordCraft, authors and license while hiding promotion | Not yet (generic switch) |
| `crates/ui-egui/src/lib.rs` | 8 | Declare `c0_host` (1); two default-true, non-persisted UiState fields (5), their defaults (2) | Host title/community switches in the existing state | Not yet (generic embeddability switches) |
| `crates/ui-egui/src/ribbon.rs` | 3 | Hide the Zotero tab on the web build (1 replaced); the ribbon body is drawn in the host's float wrapper (1 added, 1 replaced) | Neither the Zotero desktop link works in a browser; the host can float the ribbon | Not yet (web-build guard is offerable as is) |
| `crates/ui-egui/src/ribbon/home.rs` | 6 | Voice group (Dictate) guarded off on the web build (comment, guard, brace, 3 re-indented) | No microphone path in the web build | Not yet (web-build guard is offerable as is) |
| `crates/ui-egui/src/ribbon/review.rs` | 3 | Guard the existing Help > Community Discord button (1 replaced, 2 braces) | Hide the entry without changing the Help tab | Not yet (generic switch) |
| `crates/ui-egui/src/ribbon_fit.rs` | 1 | The fit plan comes from the host helper (1 replaced; identical result at the default) | Compact-row tool mode forces every group to its compact level | Not yet (generic switch) |
| `crates/ui-egui/src/theme.rs` | 4 | Declare `theme::host` (2 including spacing), resolve the tokens at the single getter (1 replaced), reapply host widget visuals when upstream reapplies appearance (1) | Context-local palette overrides survive every frame and theme change | Not yet (generic theme seam) |
| `crates/ui-egui/src/window_ui.rs` | 2 | Two app-wide UiState fields listed in the exhaustive destructure (`title_bar: _`, `community_links: _`) | Forced: upstream destructures `UiState` exhaustively, so every new field must be named there | Not yet (forced by upstream's exhaustive pattern) |

Total: 184 added lines in 23 modified upstream files, including replacements.
Ratchet: 184 (2026-12-25: +127 in `crates/pdf`: an exported PDF keeps only the shown part of a photo and none of its data; to be offered upstream, gone when they take it; 57 before (58 before the 20261119 pull, less one: the Discord footer switch now sits in `bottom_links`, which upstream's scrolling menu reads; 56 before the 20261030 pull, plus 2 forced when upstream moved the About tab into `about_dialog`, which has no app handle; 54 before the 20261028 pull, plus the 2 `window_ui.rs` lines forced by upstream's
exhaustive `UiState` destructure; every other line moved with its upstream code, unchanged in count).

The About helper reduces the inherited patch by eight added lines; the lockfile adds one.

The final lane report records the committed measurement and all gate/build results. No upstream
roadmap or Word-parity score is changed: this integration adds an embedding transport and host chrome.

## New files: no upstream patch debt

- `crates/pdf/src/jpeg.rs`: of a JPEG only its picture and colour profile.
- `c0/wordcraft-host/`: the page, build configuration and handback documentation.
- `apps/wordcraft-web/src/page_control.rs` and `page_control/{bridge,files}.rs`.
- `crates/ui-egui/src/c0_host.rs` and `c0_host/c0_{files,panels,chrome,generative}.rs` (`c0.selection`, `c0.place`; no upstream line added).
- `crates/ui-egui/src/theme/host.rs`.
- `crates/ui-egui/tests/c0_{host_contract,chrome,control_passes,toolmodes}.rs`.

## Couplings without an edited line: re-check on every upstream pull

| Our code | Upstream coupling | Evidence |
|---|---|---|
| `page_control/bridge.rs` | WebRunner event listeners lend AppRunner and `logic()` runs an unpainted pass; the same runner must be passed before startup | Native feature source contract, wasm feature check and guest page build |
| `page_control.rs` | Which methods only read; WordCraft's `ui.text` and other synthetic input acknowledge queueing immediately, unlike PhotoCraft's delayed input protocol | Native feature tests and `c0_control_passes` |
| `c0_host` | `ControlRequest` and `WordApp::with_control`; `logic` drains requests in order | Every host request goes through `control::handle`; unpainted-pass tests use the real queue |
| `c0_host` | Body block indices, resolved paragraph styles, zero-based outline levels, Title style and `Session::rev()` | Outline, revision, hostile block and navigation tests |
| `c0_host` | `caret.set`, `nav_to_caret`, `scroll_to_caret` and `want_focus` | Same policy as the Navigation pane; caret/scroll contract test |
| `c0_host/c0_files.rs` | Upstream opens a file or new document beside unsaved work and only `file.close` is in `discards_document`; the host's Save / Don't Save / Cancel prompt is raised in c0 code (`save_changes_first`) | `open_and_new_preserve_unsaved_work_until_normal_prompt_is_answered` (c0_host_contract) |
| `c0_host/c0_files.rs` | `io::save_bytes_with`, `cmd::file::export_options`, Session password and immutable committed document | Read-only snapshot/reopen and encrypted snapshot tests |
| `page_control/files.rs` | Services inbox/open_async, upstream file filter registry and file count cap; an atomic pending flag makes late chooser answers inert | Native cancellation token test; wasm feature build |
| `c0_host/c0_panels.rs` | Existing view commands, ui.startScreen startup preference and toggle-only ui.collapseRibbon | Per-key report/idempotence tests and no-document mount test |
| `crates/pdf/src/exporter.rs` | 10 | The picture cache key carries the window the page shows (8 replaced); `Piece` instead of a bare krilla image | An exported PDF holds only the part of a photo the page shows | Yes, as is (a fault of upstream, not a host need) |
| `crates/pdf/src/exporter/draw.rs` | 9 | Draw the kept piece at its place inside the crop (6 replaced) | Same | Yes, as is (a fault of upstream, not a host need) |
| `crates/pdf/src/lib.rs` | 3 | Declare `jpeg`; two imports replaced | Same | Yes, as is (a fault of upstream, not a host need) |
| `crates/pdf/src/picture.rs` | 61 | `kept_pixels`, `photo_piece`, `load_image` with a window (10 replaced) | A cropped photo went into the PDF whole, and every photo with its place, names and small picture | Yes, as is (a fault of upstream, not a host need) |
| `crates/pdf/src/tests.rs` | 44 | Two tests of the above; the window argument in nine existing calls | Same | Yes, as is (a fault of upstream, not a host need) |
| `theme/host.rs` | Scalar Color32 token fields and parent's widget visuals derivation; WordCraft currently has no radius tokens | Palette apply/report/clear tests and wasm compile; removed token fields fail to compile |
| Chrome switches | All four promotional surfaces and ui.discord's latent Help KeyTip; license/authorship is separate from the promotional block | Rendered title-bar, Backstage, Help and About text tests, plus direct-command/KeyTip coverage |
| `c0_host/c0_chrome.rs` | `ribbon::show` panel call, `ribbon_fit::begin` plan, `panes::show` right-hand panels, `WordApp::session.view` pane flags and `restrict.open` | Rendered tests per mode; the folded dock hides the right panes by clearing their flags around `panes::show` and restoring them, so a new right pane must be added to `RIGHT` |
| `c0_host/c0_chrome.rs` | Upstream now docks each task pane left, right or floating (`ui.paneDock`, `pane_places`); `RIGHT` is a fixed list of six right-edge flags | Not yet tested against a left- or floating-docked pane. Navigation, Clipboard, FormatShape and SmartArt Text are not folded at all |

The optional page picker tracks only open-picker requests. A native browser-owned chooser cannot
be closed by the page; cancelling its request prevents any later answer from importing a file.
Browser save tickets and the Save Changes prompt keep their existing lifecycle.
