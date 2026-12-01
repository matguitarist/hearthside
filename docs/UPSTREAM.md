# Syncing the engine with benilla

The client crates (`crates/benilla-*`, `third_party/`, upstream's `tools/` scripts and docs) come
from [samwhosung/benilla](https://github.com/samwhosung/benilla), git remote `benilla`. Upstream
moves `main` only by squash-merged pull requests and does not build wasm. This fork is native
only (`AGENTS.md`), so nothing here carries a browser build any more.

Our own parts never come from upstream: the survivors mode (`crates/benilla-app/src/survivors/`)
and its hooks, `crates/warcraft-survivors`, `macos/`, `server/`, `addons/`, the Makefile,
`tools/fetch-data.sh`, `tools/macos-app.sh`, `tools/swift-kits.sh`, `.github/workflows/`,
`README.md`, `AGENTS.md` and `CLAUDE.md`.

## History

The tree first came squashed through [Arnesen/wenilla](https://github.com/Arnesen/wenilla) and
[OutThisLife/azeroth-survivors-re](https://github.com/OutThisLife/azeroth-survivors-re) (remote
`upstream`, frozen since 2026-10-26), with no history shared with benilla. Comparing trees matched
our engine to benilla `4fd0c643` (2026-10-02, v0.2.0): 1430 of 1637 crate files identical.

The first sync (branch `sync-benilla`, 2026-11-30) merged benilla `010f9e49` (2026-11-29, 0.3.1
and after, 661 commits) as a real merge commit whose second parent is `010f9e49`, computed as a
three-way merge against `4fd0c643` as the base (`git merge-tree --merge-base=4fd0c643`, then
`git commit-tree -p HEAD -p 010f9e49`), since our root commit has no benilla parent. From that
merge on, `git merge-base HEAD benilla/main` is a real commit and the next sync is an ordinary
merge.

## Procedure

```bash
git fetch benilla
git log --oneline HEAD..benilla/main        # what is new; empty means there is nothing to sync
git switch -c sync-benilla main
git merge benilla/main                      # conflicts are expected where our hooks sit
```

Pin the sha you merge (`git merge <sha>`) when `main` is moving. Merge with a merge commit,
never a squash: a squash forgets that upstream was merged and the next sync replays everything.

Upstream keeps its scripts in `scripts/`; ours are in `tools/`. Git's directory-rename detection
puts a new upstream script in `tools/`, but the paths inside it still say `scripts/`, so after a
merge run `grep -rn "scripts/" tools` and point them at `tools/`.

## Verify

All of these before the branch lands, one cargo command at a time (`-j 4` on a 16 GB Mac). The 1.12.1 data is `wow-data/Data` (`tools/fetch-data.sh`);
the data-gated tests read it through `WOW_DATA`.

```bash
cargo check --workspace --all-targets
cargo fmt --all -- --check                         # as ci.yml runs them
cargo clippy --workspace --all-targets -- -D warnings
CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true cargo test --release -p benilla-app survivors
WOW_DATA="$PWD/wow-data/Data" cargo test --workspace --no-fail-fast   # run it on main too, to tell new failures from old ones
cargo build --release -p warcraft-survivors
WOW_DATA="$PWD/wow-data/Data" WOW_SURVIVORS_AUTO=warrior:idle ./target/release/warcraft-survivors
```

Upstream's unit tests reach debug-only code (`script_calls::census`), so a release test run needs
`CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true`. The last command boots into a run on autopilot; watch its log for panics for half a minute. Then
`--classic` against a local server if the sync touched login, the realm list or the glue screens.

## Where the conflicts are

Generate the list rather than remember it:

```bash
git merge-tree --write-tree --name-only HEAD benilla/main | sed -n '2,/^$/p'
```

What the first sync met, and the rule for each:

| file | ours | resolution |
|---|---|---|
| `benilla-app/src/lib.rs` | `mod survivors`, `run_survivors`, the survivors branch in `launch` (start map, window title, `connect`, start state `InWorld`), `fps_cap`, `post_aa`, `render_budget` | upstream's file plus our lines |
| `benilla-app/src/loading_screen.rs`, `loading_screen/input.rs` | `set_quiet`, `set_wide_art`, `swallows_input`, the `LoadingWide` layer and `drive_wide_art` | upstream's file plus our carry, the wide layer spawned before upstream's fitted `LoadingArea` |
| `benilla-app/src/net/motion/facing.rs`, `net/motion.rs`, `net.rs` | `ScriptedFacing`, which `drive_display_facing` skips, and its re-exports | upstream's file plus the marker |
| `benilla-app/src/shaders.rs` | the survivors shaders, `ui_sweep`, `ui_add`, and the count in its test | upstream's file plus our `embedded_asset!` lines |
| `benilla-app/src/sound/mod.rs` | `pub(crate) mod click` (`GlueSound`, the mode's interface clicks) | one line; the rest is upstream's |
| `Cargo.toml` | `[workspace.package] version` (ours, the app's), the `smaa_luts` feature | ours for the version, upstream's for the rest |
| `crates/*/Cargo.toml` | `image`'s `jpeg` (`benilla-app`, postcards), `wgpu` (`benilla-world`, `metalfx`) | upstream's file plus those two lines |
| `Cargo.lock` | | take upstream's, then let cargo update it |
| native glue screens (`login/`, `realm_select/`, `char_select/`, `char_create/`, `glue/`, `glue_strings.rs`, `name_persist.rs`) | the survivors menus were built from `glue/` | upstream deleted them for the stock GlueXML screens; the survivors mode keeps its own copy of the widget kit in `survivors/glue/` |
| `third_party/lua-src` | | upstream replaced C Lua and mlua with `benilla-lua`; take the deletion |
| `tools/*` | `tools/` instead of `scripts/` | upstream's file, paths pointed at `tools/` |
| `docs/METHOD.md`, `MAP.md`, `CONTRIBUTING.md` | | upstream's |
| `AGENTS.md`, `README.md`, `.github/workflows/ci.yml` | the fork's map, front page and CI | ours |

The first sync also dropped every wenilla browser carry it met in a conflicted file (awaited
readers over `transport::Conn` in `benilla-protocol`, the Web Audio backend and `web_load`, the
sliced `ui_script` entry load, `local_state` twins, `webenv`, `webprogress`, `web_time` clocks,
browser shader workarounds) by taking upstream's file, and deleted the files those left orphaned.
A few `#[cfg(target_arch = "wasm32")]` arms remain in files that merged cleanly; drop them when a
later sync conflicts there.

## Is upstream's fix already in?

Compare the trees: `git diff benilla/main HEAD -- path/to/file`. Empty means identical; a diff of
only our hooks means current.
