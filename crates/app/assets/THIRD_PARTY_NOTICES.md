# Third-party assets and UI components

Vernier (微尔) is built on the open-source GPUI ecosystem:

| Dependency / asset | Project | License | Source |
|---|---|---|---|
| `gpui` 0.3.0 | GPUI | Apache-2.0 | https://github.com/zed-industries/gpui |
| `gpui-component` 1.2.0 | GPUI Kit / GPUI Component | Apache-2.0 | https://github.com/longbridge/gpui-kit |
| `gpui-kit-assets` 1.2.0 (Lucide SVG catalog) | GPUI Kit + Lucide Icons | Apache-2.0 / ISC | https://github.com/longbridge/gpui-kit · https://github.com/lucide-icons/lucide |
| `Manrope.ttf` | Manrope | SIL Open Font License 1.1 | https://github.com/google/fonts/tree/main/ofl/manrope |
| `JetBrainsMono.ttf` | JetBrains Mono | SIL Open Font License 1.1 | https://github.com/JetBrains/JetBrainsMono |

UI primitives used from GPUI Component: `Root`, `Button`, `Avatar`, `Tag`, `Kbd`, `Skeleton`, `Icon`, and tooltips. Icons are rendered from the bundled Lucide SVG catalog through `gpui-kit-assets`. Fonts are embedded via `include_bytes!`.
