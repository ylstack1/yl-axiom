# YL Axiom — UI Rules (binding for all UI work)

## Reuse, never reinvent
- Compose Foundation only. Compose Material is banned. No raw emoji.
- Icons: KissVectorIcon / KissIcon (ui/ParchmentIcons.kt, 24-unit grid) or
  ModelLabSvgIcon only. Never OS emoji, never new icon families.
- Every color, space, radius, stroke, icon size, control height and motion
  value comes from ui/DesignTokens.kt (Space, Radius, LineWidth, IconSize,
  ControlHeight, Elevation, Motion, Alpha, CategoryColor). No literal numbers.
- Colors come from ParchmentPalette via LocalParchmentPalette.current
  (canvasBg, sheetBg, cardBg, elevatedBg, border, primaryInk, dialogueInk,
  narrationInk, mutedInk, accent, accentSecondary, danger, success).
- Text styles come from the palette: uiBodyStyle, uiLabelStyle, uiHeaderStyle,
  monoStyle, proseStyle. Baseline 14sp.
- Reuse existing components instead of writing new ones:
  SepiaButton, SepiaChip, SepiaSectionCard, SepiaChoiceRow, SepiaTextField,
  SepiaToggleRow, SepiaToggleSwitch, SepiaDivider, SepiaAvatarCircle,
  SepiaConfirmationCard, SepiaAccentSwatch, KissStreamingPulseDot,
  SepiaAdaptiveRow, rubricMark, hint().
- Layout helpers: SepiaAdaptiveRow, LocalParchmentWindowSize (isCompact /
  isVeryNarrow), textScaledWidth, motionSpring / motionFadeEnter / motionPopEnter.

## Text
- All user-visible text goes in strings/Strings.kt (Kotlin) or
  desktop/src/strings.rs (Rust GPUI). Never inline text in a screen.
- Sentence case. No all-caps labels. No internal jargon (say "API format",
  not "wire dialect"; "Thinking", not "reasoning").
- docs/design.md owns the wording table.

## Accessibility and touch
- 48dp minimum touch target (ControlHeight.touch / Space.s48).
- Merged semantics; never put contentDescription on inputs.
- Contrast >= 4.5:1, using onFillInk for text on accent fills.
- Honor LocalReduceMotion for every animation.
- Wrapping notices with a 48dp dismiss.

## Hard bans
- No hardcoded model IDs, capabilities, pricing, device/brand notices, or
  volatile benchmark literals in code, comments or README (docs/ only).
- No hardcoded colors, dp values or font sizes in new UI.
- No Material components, no WebView, no Electron.
- No emoji as icons.

## Verification
- cargo xtask test UiGalleryTest renders the real app at phone and desktop
  sizes, light and dark, 200% text.
- ktlintCheck must pass; 4-space indent, no wildcard imports.

## VERIFIED: Axiom Coding UI branch (feat/axiom-coding-ui @ 0bc76f6)

CI run 45913618675 — all four jobs SUCCESS:
- Preflight Gates & Path Filter: success
- Rust Core (clippy, tests): success
- Kotlin Lint (ktlintCheck): success
- Build Android Debug APK (arm64-v8a + Rust JNI): success

Fixes that got CI green (each found by CI, not guessed):
1. Dead-code gate rejected 14 unused Strings entries -> removed, kept only
   the 14 the screen actually references.
2. ktlint function-signature rule: body must sit on the signature line when
   it fits -> collapsed axiomCodingChangedFileCount to one line.

Lesson: this repo's `cargo xtask review` enforces a Kotlin dead-code gate on
Strings.kt AND ktlint's function-signature rule. Add only strings you use,
and keep one-line function bodies on one line.
