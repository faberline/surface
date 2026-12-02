# Material 3 Search scope

Search has a collapsed bar and an expanded view. Surface supports Contained
and Divided styles. Each style can use Docked or Full-screen placement. The
caller keeps the query, results, open state, and commands.
[Google Material Search](https://m3.material.io/components/search/overview) ·
[Compose Search bar](https://developer.android.com/develop/ui/compose/components/search-bar) ·
[Compose Material 3 release notes](https://developer.android.com/jetpack/androidx/releases/compose-material3)

The pinned Compose tokens define a 56 dp search bar and the normal text and
container roles. Surface uses its existing shared typography and shape
tokens. Its Gallery tests switch across 599 and 600 dp with the same
editor, draft, selection, and caret.
[Pinned Compose SearchBar tokens](https://android.googlesource.com/platform/frameworks/support/+/268d841a45644cadf438fc335c793869728449ec/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/SearchBarTokens.kt)

Forced colors give the results Canvas and CanvasText. The search field
uses Field and FieldText when present. Its focus edge uses the foreground
paired with its backing. The controls keep the Button pair. The caller
can use GrayText for text in disabled result rows. Result text follows the
reading direction.
[W3C system colors](https://www.w3.org/TR/css-color-4/#css-system-colors)

The Native witness uses distinct injected system colors in the wide
profile and the built-in dark preset in the compact profile. It records
original screenshots, stable results, and focus and scroll
behavior. The Chrome qualification uses forced-color media emulation and
browser-generated pointer events. The accessibility evidence records
roles, focus, and a polite results status. Spoken output and physical
device input remain outside these replays.

The rendered Google specs list one Search family with two styles and two
layouts. The Contained style keeps a shaped bar above the results. The
Divided style uses a separator. A docked panel may span 360–720 dp and
240 dp to two thirds of the window height. The compact panel fills the
safe area. The collapsed Contained bar is 56 dp high. Its 24 dp margins
reduce to 12 dp when it opens. A leading search icon appears in the
collapsed bar. Google shows enabled, hover, focus, and pressed ripple
states. An avatar and extra trailing icons are optional.
[Google Material Search specs](https://m3.material.io/components/search/specs) ·
[Google Material Search guidelines](https://m3.material.io/components/search/guidelines) ·
[Pinned Compose SearchView tokens](https://android.googlesource.com/platform/frameworks/support/+/268d841a45644cadf438fc335c793869728449ec/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/SearchViewTokens.kt)

The release uses one shared Rust runtime for desktop and web. Search
keeps the editor fixed while a touch drag moves a clipped results region.
Touch cancellation restores the original offset. A tap on an enabled
result sends one caller action. A disabled result can be the point
where a drag begins. The browser pictures and measurements warrant
only the cases described in their reports.
