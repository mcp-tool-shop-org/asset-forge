<p align="center">
  <a href="README.md" lang="en">English</a> | <a href="README.zh.md" lang="zh">中文</a> | <a href="README.es.md" lang="es">Español</a> | <a href="README.fr.md" lang="fr">Français</a> | <a href="README.hi.md" lang="hi">हिन्दी</a> | <a href="README.it.md" lang="it">Italiano</a> | <a href="README.pt-BR.md" lang="pt-BR">Português (BR)</a>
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

# 資産構築ツール

ゲームアセットのパイプラインで使用できる、プロシージャル3D船生成ツールです。船の基本モデルをパラメータ化された仕様として定義し、船体、甲板、手すり、マスト、帆、上部構造などの形状を生成し、名前付きグループを含むGLBファイルをエクスポートします。

---

## この機能の概要

- **6種類の船のタイプ**：クラシックなレーサー、輸送船、漁船、小型商船、巡回船、密輸船
- **パラメータ化された生成**：船体形状、甲板の構造、レール/舷側のスタイル、帆桁（マスト、ボウスプリット、ブーム、ガフ）、帆（メインセイル + ジブセイル。カンバー、リーフ、巻き取り機能付き）、上部構造（キャビン、ハッチ、舵）
- **GLB形式でのエクスポート**：各コンポーネントごとに名前付きのメッシュグループを持つ、有効なglTFバイナリデータ
- **マテリアルの色**：船体、甲板、帆、金属部分の色は、各タイプの仕様に基づいて決定
- **スキーマの移行**：v1からv2への仕様移行。検証機能付き。

## クレート

| クレート | 目的 |
|-------|---------|
| `ship-schema` | 船舶の仕様タイプ、アーキテクチャのデフォルト設定、検証、スタイルシステム、v1→v2への移行。 |
| `ship-hull` | 形状生成：船体、甲板、レール、マスト、帆、上部構造物、船首部分。 |
| `ship-export` | GLB形式でのエクスポート機能。グループ名付きで、マニフェストファイルを出力できます。 |
| `ship-testkit` | テスト治具および幾何学的特性検証装置。 |

## クイックスタートガイド

```bash
# Run all tests
cargo test

# Generate all archetypes
cargo run --example export_all
```

出力は`output/`に送信されます。各アーキタイプごとに、1つの`.glb`と1つの`.json`のデータが出力されます。

## 要件

- Rust 1.75 以降のバージョン
- serde、serde_json、thiserror 以外のランタイム依存関係はありません。

## セキュリティとデータ範囲について

| 項目 | 詳細 |
|--------|--------|
| **Data touched** | シップの仕様をJSON形式で読み込み、GLBファイルとマニフェストファイルを`output/`に書き込みます。 |
| **Data NOT touched** | ネットワーク接続は不要で、ユーザーデータ、認証情報、データベースも一切使用しません。 |
| **Telemetry** | なし。 |

脆弱性に関する報告は、[SECURITY.md](SECURITY.md) を参照してください。

## ライセンス

[MIT](LICENSE)

---

制作：<a href="https://mcp-tool-shop.github.io/">MCP Tool Shop</a>
