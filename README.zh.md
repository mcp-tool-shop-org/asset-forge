<p align="center">
  <a href="README.ja.md" lang="ja">日本語</a> | <a href="README.md" lang="en">English</a> | <a href="README.es.md" lang="es">Español</a> | <a href="README.fr.md" lang="fr">Français</a> | <a href="README.hi.md" lang="hi">हिन्दी</a> | <a href="README.it.md" lang="it">Italiano</a> | <a href="README.pt-BR.md" lang="pt-BR">Português (BR)</a>
</p>

<!-- polyglot:source-sha256=f4cbba0b1b190158db51f0730ad4d95ec285b36dad066c714663130a6d5aa36d -->

<p align="center">
  <img src="https://raw.githubusercontent.com/mcp-tool-shop-org/brand/main/logos/asset-forge/readme.png" width="400" alt="Asset Forge">
</p>

<p align="center">
  <a href="https://github.com/mcp-tool-shop-org/asset-forge/actions/workflows/ci.yml"><img src="https://github.com/mcp-tool-shop-org/asset-forge/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-yellow.svg" alt="License: MIT"></a>
  <a href="https://mcp-tool-shop-org.github.io/asset-forge/"><img src="https://img.shields.io/badge/Landing_Page-live-blue" alt="Landing Page"></a>
  <a href="https://scorecard.dev/viewer/?uri=github.com/mcp-tool-shop-org/asset-forge"><img src="https://api.scorecard.dev/projects/github.com/mcp-tool-shop-org/asset-forge/badge" alt="OpenSSF Scorecard"></a>
  <a href="https://www.bestpractices.dev/projects/17724"><img src="https://www.bestpractices.dev/projects/17724/badge" alt="OpenSSF Best Practices"></a>
</p>

# Asset Forge

用于游戏资源流水线的程序化3D船舶生成器。它将船舶原型定义为参数化的规格，生成几何体（船体、甲板、栏杆、桅杆、船帆、上层建筑），并导出带有命名组的GLB文件。

---

## 功能

- **6种船舶原型** — 经典跑船、快艇、渔船、轻型商船、巡逻船、走私船
- **参数化生成** — 船体曲线、甲板几何体、栏杆/船舷风格、桅杆（桅杆、龙骨、横杆、 Gaff）、船帆（主帆 + 迎风帆，带有 camber/reef/furl 功能）、上层建筑（船舱、舱口、舵）
- **GLB导出** — glTF 二进制文件，每个组件包含命名网格组
- **材质颜色** — 船体、甲板、船帆和金属色调，由原型规格定义
- **模式迁移** — v1 → v2 规格迁移，并进行验证

## 组件

| 组件 | 用途 |
|-------|---------|
| `ship-schema` | 船舶规格类型、原型默认值、验证、样式系统、v1→v2 迁移 |
| `ship-hull` | 几何体生成 — 船体轮廓、甲板、栏杆、桅杆、船帆、上层建筑、船盖 |
| `ship-export` | 带有命名组的GLB导出，以及清单输出 |
| `ship-testkit` | 测试工具和几何不变性检查器 |

## 快速开始

```bash
# Run all tests
cargo test

# Generate all archetypes
cargo run --example export_all
```

输出文件将写入到 `output/` — 每个原型生成一个 `.glb` 文件和一个 `.json` 清单文件。

## 要求

- Rust 1.75+
- 除了 serde/serde_json/thiserror 之外，没有运行时依赖项。

## 安全与数据范围

| 方面 | 详细信息 |
|--------|--------|
| **Data touched** | 船舶规格 JSON 文件（读取），GLB 文件和清单文件（写入到 `output/`） |
| **Data NOT touched** | 无网络连接，不涉及用户数据，不涉及凭据，不涉及数据库。 |
| **Telemetry** | 无 |

请参阅 [SECURITY.md](SECURITY.md) 以报告漏洞。

## 许可证

[MIT](LICENSE)

---

由 <a href="https://mcp-tool-shop.github.io/">MCP Tool Shop</a> 构建。
