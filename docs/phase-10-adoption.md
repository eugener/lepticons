# Phase 10: Adoption -- Close the Gap Between the Crate and Its Users

Researched 2026-12-18, just after v0.14.0 shipped. All figures are from that date and decay; re-measure before acting on them.

This phase exists because the download count was never adoption. Three releases of work (0.13.0 through 0.14.0) reached no user. The research below names who uses the crate, why the one serious user refused `lepticons` itself, and what to change.

## Who Uses It

Found by GitHub code search for `lepticons` in `Cargo.toml` and `.rs` files, plus crates.io reverse dependencies.

| Repo | Depends on | Pinned | Last push | Status |
|------|-----------|--------|-----------|--------|
| [nledford/Ladderback](https://github.com/nledford/Ladderback) | `lepticons-data` | 0.1.2 | 2026-12-19 | Active. Deep use across 25 files. |
| [WyattAu/Tachyon](https://github.com/WyattAu/Tachyon) | `lepticons` | 0.12.0 | 2026-12-14 | Active repo, stale pin. |
| [bchiappe/cloudlab](https://github.com/bchiappe/cloudlab) | `lepticons` | 0.8 | 2026-04-23 | Abandoned. |
| [WyattAu/ferro](https://github.com/WyattAu/ferro) | none | -- | -- | Copied the API, took no dependency. |

Facts that follow from this:

- **No user runs 0.13.x or 0.14.0.** The 337 icons added since v0.13.2 have reached nobody.
- **External crates.io dependents: zero.** The two reverse dependencies of `lepticons` are `lepticons-picker` and `lepticons-animate`, both ours. The one reverse dependency of `lepticons-data` is `lepticons`, also ours.
- **No external issue or pull request has ever been filed.** No user has reported anything, ever.
- `lepticons-picker` and `lepticons-animate` have no users at all: 137 and 177 lifetime downloads, 28 and 70 in 90 days, nothing transitive pulls them.

## Finding 1: The Renderer Adds No Value Over the Data Crate

Ladderback evaluated `lepticons` and rejected it. Their [decision 103](https://github.com/nledford/Ladderback/blob/main/docs/design/decisions/103-status-badge-icons.md) records why:

> `lepticons` adds only a Leptos `Icon` component the badge doesn't use, so it isn't a dependency.

They took `lepticons-data` and wrote their own `Icon` in about 30 lines. Theirs has what ours lacks:

| Their `Icon` | Our `Icon` |
|--------------|------------|
| `aria-hidden`, `role="img"`, `aria-label`, `focusable="false"`, chosen by a `Meaning` enum | none of these |
| `width="1em" height="1em"`, so the icon scales with text (WCAG 1.4.4) | pixel `size` prop |
| Size and tone as enums from a shared design vocabulary | raw `TextProp` values |

Our props are `glyph`, `class`, `size`, `fill`, `stroke`, `stroke_width`. No accessibility attributes are emitted at all. This is why the data crate outsells the renderer.

## Finding 2: Category Features Are Too Coarse

Ladderback measures release wasm bytes per category, to the byte, and publishes the numbers in [technology.md](https://github.com/nledford/Ladderback/blob/main/docs/design/technology.md).

| Icons they needed | Icons the category turns on | Added to wasm |
|-------------------|------------------------------|---------------|
| 1 (`Menu`) | 136 (`layout`) | +29,560 B |
| 2 (eye, eye-off) | 34 (`accessibility`) | +7,982 B |
| 7 (status badges) | 267 (5 categories) | +80,224 B, 2.7% |
| a few button icons | 713 (3 categories) | +127,262 B, 3.5% |

`CLAUDE.md` lists "Category features, not per-icon features" under "do not regress". That decision was taken at 42 categories against 1,694 icons. It now stands at 45 against 2,186, and a user is publishing the cost commit by commit. `ferro` mirroring the API instead of depending on it points the same way.

The decision is not automatically wrong, but it is now the crate's largest known cost to real users, and it should be re-argued against these numbers rather than inherited.

## Competitive Position

| Crate | Total | Last 90 days | Maintained |
|-------|-------|--------------|------------|
| `icondata` | 450,683 | 115,889 | stale, Jan 2026 |
| `leptos-icons` | 278,734 | 63,774 | stale, Jan 2026 |
| `lucide-leptos` | 52,432 | 16,525 | active |
| `lepticons` | 6,882 | 4,141 | active |

[RustForWeb/lucide](https://github.com/RustForWeb/lucide) is the direct competitor: 88 stars, Lucide for Dioxus, Leptos and Yew, pushed daily. It takes roughly 4x our recent downloads. It also uses 44 category features, so granularity is not its edge. Its edge is distribution:

- Its version tracks Lucide's own, so 3.63.0 means Lucide 3.63.0.
- It has a documentation site at lucide.rustforweb.org.
- It carries a multi-framework brand that also ports Radix and shadcn.

Both crates are listed in [awesome-leptos](https://github.com/leptos-rs/awesome-leptos). Ours still links `lepticons.vercel.app` rather than the current domain.

## Actions, In Order

Items 1, 2 and 4 answer recorded evidence. Item 3 is the open product question.

1. **Emit accessibility attributes from `Icon`.** Add a `Meaning`-style prop that selects between decorative (`aria-hidden="true"`) and labeled (`role="img"` with `aria-label`), and always set `focusable="false"`. This is the stated reason the one real user refused the crate, and it is the smallest change that justifies the renderer existing. Update the README props table (see `CLAUDE.md`).
2. **Support em-based sizing.** Both independent users hand-rolled `width="1em" height="1em"`. Either default to `1em` or offer a size scale that does.
3. **Re-argue per-icon tree-shaking against Finding 2.** A Cargo feature per icon stays unworkable at 2,186 icons. A build script or macro that emits only referenced glyphs does not. Decide deliberately, record the outcome here, and do not simply inherit the category decision.
4. **Fix the awesome-leptos link.** One pull request. It is the main discovery surface, and it points at the old host.
5. **Tell the existing users that 0.14.0 exists.** Tachyon is active and four minor versions behind. A short issue on each repo costs nothing and may produce the first real feedback the project has ever had.
6. **Decide what picker and animate are for.** Both have no users after 8 months. Either they serve the demo and should be described that way, or they need a reason to exist. Do not keep publishing them as products by default.

## What Was Not Found

No blog post, forum thread, or social mention of lepticons exists beyond our own repository and the awesome-leptos line. Searching surfaced only our docs.rs pages and our own pull requests. The r/rust launch of 2026-08-11 remains flat: that release carries the most downloads of any version and produced no stars and no issues, which is itself the clearest evidence that downloads here measure automated traffic.
