# Third-party assets

atw bundles the following open-source assets to match the reference UI:

| Asset | Project | License | Source |
|---|---|---|---|
| `lucide.ttf` | Lucide Icons | ISC | https://github.com/lucide-icons/lucide |
| `Manrope.ttf` | Manrope (Mikhail Sharanda) | SIL Open Font License 1.1 | https://github.com/google/fonts/tree/main/ofl/manrope |
| `JetBrainsMono.ttf` | JetBrains Mono | SIL Open Font License 1.1 | https://github.com/JetBrains/JetBrainsMono |

The fonts are embedded into the desktop binary via `include_bytes!`.
Icons are rendered through the bundled Lucide icon font (24×24 grid, vector-clean at any DPI).
