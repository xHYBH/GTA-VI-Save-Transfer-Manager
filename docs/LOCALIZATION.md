# Localization

## Current status

- **English:** available; the shipped interface language in version `0.1.8`.
- **Arabic:** planned; not currently available in the released interface.
- **Right-to-left (RTL) layout:** planned; not currently implemented in the released interface.
- **Additional languages:** planned; no claim of availability is made until a translation is shipped and tested.

The previous application changelog records that the in-app localization system was removed in version `0.1.7`. This document describes a future direction, not a feature currently present in the executable.

## Intended design goals

A future localization implementation should:

1. Store translations in external locale files rather than hard-coding every language into application logic.
2. Use stable message keys and a documented fallback locale (English).
3. Detect missing or malformed translations safely and fall back to English.
4. Keep user save names, file names, paths, and game data unchanged; translate only application-owned UI text.
5. Support locale selection without requiring a code change for each additional translation.
6. Include a translation template and contribution guidance.
7. Support text direction at the layout level, including RTL mirroring where appropriate, not merely right-aligned strings.
8. Test long strings, plural forms, date/number formatting, font coverage, keyboard navigation, and mixed-direction text.

## Suggested rollout

- First, implement and test the locale-loading mechanism while retaining English as the default.
- Add complete Arabic translations and RTL layout support as a separate, verifiable milestone.
- Add further locale files after the mechanism and contribution process are stable.
- List a language as available only after the full UI has been translated and tested in a published build.

## Important limitation

This document does not mean that the current application can load external translation files. That capability requires implementation and testing in the application source before it can be advertised as a feature.
