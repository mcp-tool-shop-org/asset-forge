<p align="center">
  <a href="README.ja.md" lang="ja">日本語</a> | <a href="README.zh.md" lang="zh">中文</a> | <a href="README.es.md" lang="es">Español</a> | <a href="README.fr.md" lang="fr">Français</a> | <a href="README.md" lang="en">English</a> | <a href="README.it.md" lang="it">Italiano</a> | <a href="README.pt-BR.md" lang="pt-BR">Português (BR)</a>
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

# एसेट फोर्ज

गेम एसेट पाइपलाइन के लिए प्रक्रियात्मक 3डी जहाज जनरेटर। यह जहाजों के प्रकारों को पैरामीटराइज़्ड विनिर्देशों के रूप में परिभाषित करता है, ज्यामिति (पतवार, डेक, रेलिंग, रिग, पाल, सुपरस्ट्रक्चर) उत्पन्न करता है, और नामित समूहों के साथ GLB फ़ाइलें निर्यात करता है।

---

## यह क्या करता है

- **6 जहाज प्रकार** — क्लासिक रनर, कूरियर, मछली पकड़ने वाला, व्यापारी (हल्का), गश्ती, तस्कर
- **पैरामीटराइज़्ड पीढ़ी** — पतवार वक्र, डेक ज्यामिति, रेलिंग/बुलवार्क शैलियाँ, रिग (मास्ट, बोस्प्रिट, बूम, गैफ), पाल (मेनसेल + जिब जिसमें कैम्बर/रीफ/फर्ल शामिल हैं), सुपरस्ट्रक्चर (कैबिन, हैच, हेल्म)
- **GLB निर्यात** — प्रत्येक घटक के लिए नामित मेश समूहों के साथ मान्य glTF बाइनरी
- **सामग्री रंग** — पतवार, डेक, पाल और धातु के रंग, जो जहाज के प्रकार के विनिर्देश से प्राप्त होते हैं
- **स्कीमा माइग्रेशन** — v1 → v2 विनिर्देश माइग्रेशन, सत्यापन के साथ

## क्रेेट

| क्रेेट | उद्देश्य |
|-------|---------|
| `ship-schema` | जहाज विनिर्देश प्रकार, प्रकार डिफ़ॉल्ट, सत्यापन, शैली प्रणाली, v1→v2 माइग्रेशन |
| `ship-hull` | ज्यामिति पीढ़ी — पतवार, डेक, रेलिंग, रिग, पाल, सुपरस्ट्रक्चर, कैप्स |
| `ship-export` | नामित समूहों के साथ GLB निर्यात और मैनिफेस्ट आउटपुट |
| `ship-testkit` | परीक्षण फिक्स्चर और ज्यामितीय अपरिवर्तनीय चेकर |

## शुरुआत कैसे करें

```bash
# Run all tests
cargo test

# Generate all archetypes
cargo run --example export_all
```

आउटपुट `output/` पर जाता है — प्रत्येक प्रकार के लिए एक `.glb` और एक `.json` मैनिफेस्ट।

## आवश्यकताएं

- Rust 1.75+
- serde/serde_json/thiserror से परे कोई रनटाइम निर्भरता नहीं

## सुरक्षा और डेटा दायरा

| पहलू | विवरण |
|--------|--------|
| **Data touched** | जहाज विनिर्देश JSON (पढ़ना), GLB + मैनिफेस्ट फ़ाइलें (`output/` पर लिखना) |
| **Data NOT touched** | कोई नेटवर्क नहीं, कोई उपयोगकर्ता डेटा नहीं, कोई क्रेडेंशियल नहीं, कोई डेटाबेस नहीं |
| **Telemetry** | कोई नहीं |

भेद्यता रिपोर्टिंग के लिए [SECURITY.md](SECURITY.md) देखें।

## लाइसेंस

[MIT](LICENSE)

---

<a href="https://mcp-tool-shop.github.io/">MCP Tool Shop</a> द्वारा निर्मित।
