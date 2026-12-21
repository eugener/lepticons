# Lepticons Strategy: Icon Toolkit for Leptos

## Position

Lepticons is a Lucide icon library for Leptos with ~1,900 crates.io downloads (as of 2026-08-11). The dominant competitor is `leptos_icons` + `icondata` (222K+ downloads, 18+ icon sets). `lucide-leptos` (26K downloads) covers Lucide specifically for Leptos/Dioxus/Yew.

Raw icon rendering is commoditized -- all approaches produce the same SVG output.

## Differentiation

What lepticons has that others don't:

- Built-in zero-allocation search index (name, tags, categories)
- Rich metadata: tags, categories, contributors as typed iterators
- Category-based feature gating (semantically meaningful)
- Single enum (`LucideGlyph`) that is Copy/Hash/Ord, usable as map keys and match arms
- A polished demo app with search, browse, preview, and export

## Strategic Direction: Icon Toolkit

Stop competing on "render an SVG." Reposition as an icon toolkit for Leptos apps.

**Before:** "Lepticons is another way to render Lucide icons in Leptos."

**After:** "Lepticons is an icon toolkit for Leptos -- searchable picker, SSR support, animations, and the best icon reference site for Rust developers."

## Phases

See individual phase documents:

- [Phase 1: Core Library Improvements](phase-1-core.md) -- COMPLETE
- [Phase 2: IconPicker Crate](phase-2-picker.md) -- COMPLETE
- [Phase 3: Demo App Refactor](phase-3-demo.md) -- COMPLETE
- [Phase 4: Animations](phase-4-animations.md) -- COMPLETE
- [Phase 5: Launch Foundation](phase-5-foundation.md) -- COMPLETE (`lepticons 0.11.0`)
- [Phase 6: Picker Polish](phase-6-picker-polish.md) -- COMPLETE (`lepticons-picker 0.3.0`)
- [Phase 7: Animations v2](phase-7-animations-v2.md) -- PLANNED (target `lepticons-animate 0.2.0`)
- [Phase 8: Data Extraction](phase-8-data-extraction.md) -- COMPLETE (`lepticons-data 0.1.0`, lepticons re-exports preserved)
- [Phase 9: Framework Adapters](phase-9-framework-adapters.md) -- SPECULATIVE (gated on user signal)
- [Phase 10: Adoption](phase-10-adoption.md) -- PLANNED (researched 2026-12-18; who uses the crate and why the renderer was refused)

## Current Versions

| Crate | Version |
|-------|---------|
| `lepticons` | 0.14.0 |
| `lepticons-data` | 0.2.0 |
| `lepticons-picker` | 0.5.0 |
| `lepticons-animate` | 0.2.0 |

## Discoverability

Ship quality, then promote. See `phase-5-foundation.md` for the launch plan.

Done:
1. PR to awesome-leptos (component libraries section) -- listed
2. crates.io keywords: `icon-picker`, `lucide` on picker crate
3. README badges: crates.io version, docs.rs, demo link
4. Custom canonical domain: `lepticons.9bits.dev` (`lepticons.9bits.cc` and `lepticons.vercel.app` 308 to it)
5. DrawIcon lead gif recorded: `docs/assets/drawicon.gif` (5s, 5 glyphs), embedded in the root README

Pending (Phase 5 launch):
1. Leptos Discord `#showcase` post (day 0)
2. r/rust showcase post (day 0, Tue/Wed ~10am ET, lead with DrawIcon gif)
3. dev.to follow-up technique post (week 2-3, evergreen SEO)

Skip:
- Hacker News -- too unforgiving for library showcase posts
- dev.to as primary launch venue -- audience misalignment (mostly JS/TS devs)

## Risk Assessment

| Risk | Mitigation |
|------|------------|
| `TextProp` changes break edge cases | `&str` auto-converts via `#[prop(into)]`; test all demo usages |
| `EnumString` + 700 variants = slow compile | Benchmark before/after; `EnumString` is a simple match |
| Picker CSS conflicts with user's Tailwind | All styles via CSS variables + `class` overrides; no global CSS |
| Popover positioning edge cases | CSS-only positioning in v0.1; add floating-ui in v0.2 if needed |
| Low adoption despite quality | Discoverability actions are the real lever |
