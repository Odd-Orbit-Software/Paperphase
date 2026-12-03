# Component designer review — 15 November 2026

Two reviewers used separate browser sessions with local sample data.
One assessed task flow and usability. The other checked detector results, browser behavior, layout at different widths and whether controls received clicks.
They completed both assessments independently. The review covered the desktop fixture only.

The user approved the existing paper/green layout direction after viewing the
local designer. This extension preserves DESIGN.md and its token sidecar.

| Material finding | Change | Evidence |
| --- | --- | --- |
| Keyboard entry/add/close loses task focus | Name field receives entry focus. New item receives content focus. Close restores the initiating action | Both reviewers rechecked the complete keyboard transitions |
| Laptop canvas clips the item strip | Designer panel grows. Preview/dock do not shrink into clipping | B measured the entire 40 px Add control and a correct center hit at 1024×768 and 1366×768, including long error feedback |
| Saved designs buried beneath creation choices | A populated library puts saved designs first | A verified populated browser-local fixture ordering |
| Empty name exposes a renderer path | Field-associated guidance and stable label. Preview omits incomplete optional label | Both reviewers checked aria-invalid/describedby and retained pixels |
| Saved library does not update after save/close | Rebuild saved rows and counts before restoring return focus | Finish reviewer identified the return-path bug. Targeted new-save and rename coverage added |
| Minimum-area fitting produces extreme wrapping | Bounded wrapping penalty, preserving explicit widths and all content | Parent measured identical weather blocks at automatic 192×244 versus explicit 96×381. Font sizes stayed 14 px |

A's initial score was 27/40 before these corrections. Rechecks scored the named
fixes resolved, with A explicitly limiting its weather comparison because data
changed during that review. The later same-values parent measurement closes that
comparison gap. It does not establish that every future value fits.

The single deterministic source scan returned two advisory records and zero
non-advisory records. `repeating-stripes-gradient` refers to the functional
reserved data-status band. The `codex-grid-background` advisory refers to the opt-in geometry
canvas grid. Both remain documented functional exceptions. Existing file-scoped
image/padding/paper-palette exceptions were preserved. No new rules or files were
disabled. The attempted live overlay was blocked by the app's self-only script
CSP. Browser behavior, screenshots, geometry and hit testing supplied the fallback.
No visible detector overlay is claimed. The temporary overlay server was stopped.

Review evidence is in `.impeccable/review/component-designer` (local working
artifacts). Durable final screens are linked from [the design](component-designer.md).

A fresh source/screenshot finish reviewer initially returned FIX for the stale
library return and suggested friendlier field labels. After the correction and
recapture, it scored both named fixes resolved and returned SHIP within the
validated desktop scope. The verdict pass inspected the affected library,
weather and laptop captures. It did not repeat browser testing or certify Pi.

Validation: complete `sh scripts/check.sh` passed 173 Rust tests and host/Wasm
checks. A fresh sequential browser run passed all 34 tests. After the last narrow
fix, the expanded save/close/rename workflow and affected weather/RSS workflow
passed again. TypeScript/frontend build and embedded Rust build passed. Final
captures were checked for image loading, page errors and correct state. Temporary
overlay/browser scripts were cleaned up. Raw review artifacts and test logs are
retained locally. The synthetic preview remains running for owner review.

## Owner follow-up: saving, internal overlap and icons

The owner’s later screenshot showed Save disabled for a readable arranged
component. Their evidence superseded the earlier completion review. They also
confirmed that internal boxes may overlap. Only whole components need separation.
The follow-up corrected visible-ink clipping and allowed saves with a warning.
It repaired clipped boxes in place, refreshed numeric fields after Fit and preferred Icon key for weather bindings. Core/render tests check overlapping ink, retained
component boundaries and actual pixel clipping. Operator docs describe the icon
field path and its requirement for icon names rather than numeric readings.

Complete validation passed 176 Rust tests with host/Wasm checks and 36 browser
flows. Browser automation ran on a separate fixture/port from the owner’s active
preview. Five actual desktop/laptop reproductions used browser-local fixture
responses and read-only preview/fit requests. They are not exports of the owner’s
unsaved draft. Another reviewer inspected the captures, original owner image and source. The reviewer approved this desktop follow-up for release. No detector rerun or new suppression was
used. Pi, real Google and physical-panel behavior remain outside this verdict.
