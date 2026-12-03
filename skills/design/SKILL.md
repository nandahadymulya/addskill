---
name: design
description: >-
  Designs and reviews banners and icons. Use this skill when the user asks for
  a README or product banner, an app icon, a navigation symbol, or a motion
  preview for one of those assets.
metadata:
  icon: palette
  author: nandahadymulya
  logo: assets/logo.svg
  logo-small: assets/logo-small.svg
---

# Design

Use this skill for banners and icons. Start with the intended surface, actual
display size, and any approved artwork or brand rules. Distinguish an opinion, a
preview, and a request to replace an asset. A preview does not authorize
changing the destination.

## Banners

- Decide what the reader should recognize first. For a README, let the image
  carry the identity and the Markdown carry the heading, links, and essential
  copy.
- Match the aspect ratio and visual weight to the destination. Keep the focal
  point clear at mobile widths and away from areas that can crop. Check the
  light and dark backgrounds the banner will actually sit on.
- Reuse approved files as-is when asked to swap in a selection. Use a standalone
  SVG for original vector artwork. Provide descriptive alt text for meaningful
  images.

## Icons

- Start with one silhouette. Check that an app or navigation mark still reads at
  its smallest target size. Use 24 px as a quick small-size check where
  appropriate.
- In a navigation set, keep stroke weight, optical size, and corner treatment
  consistent. Distinguish active states by fill or contrast, not just hue.
- For native Apple app icons, follow the platform's current layering and system
  masking guidance. Keep the foreground recognizable in light, dark, and tinted
  views where applicable. Do not assume a rounded README badge is a ready-to-
  ship App Store icon.

## Preview and handoff

Show the work at the intended size and on relevant backgrounds. If motion is
requested, animate one meaningful change, check the resting frame and loop, and
keep a static alternative. Verify links, file format, and any requested size
limit before handing off. Follow local repository rules when proposing a
replacement.

## References

- [Apple Human Interface Guidelines: App icons](https://developer.apple.com/design/human-interface-guidelines/app-icons/)
- [Apple Human Interface Guidelines: Icons](https://developer.apple.com/design/human-interface-guidelines/icons)
