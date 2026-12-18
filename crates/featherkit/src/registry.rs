//! Tool registry, categories, metadata table, and search.

use cpui::IconName;
use serde::{Deserialize, Serialize};

use crate::i18n;

/// Stable identifier for every built-in FeatherKit tool.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ToolId {
    // Converters
    JsonYaml,
    JsonToml,
    CsvJson,
    Timestamp,
    NumberBase,
    Cron,
    IpCidr,
    Chmod,
    QueryToJson,
    QrTemplate,
    // Encoders / Decoders
    Base64Text,
    Base64Image,
    Url,
    Html,
    Gzip,
    Jwt,
    CertInspector,
    Qr,
    Escape,
    // Formatters
    JsonFormatter,
    SqlFormatter,
    XmlFormatter,
    // Generators
    Hash,
    Uuid,
    Lorem,
    Password,
    JsonToCode,
    // Graphics
    Color,
    ColorBlindness,
    // Testers
    Regex,
    JsonPath,
    // Text
    TextUtils,
    TextDiff,
    ListCompare,
    Markdown,
}

impl ToolId {
    /// Returns the stable kebab-case key for this tool.
    pub const fn key(self) -> &'static str {
        match self {
            Self::JsonYaml => "json-yaml",
            Self::JsonToml => "json-toml",
            Self::CsvJson => "csv-json",
            Self::Timestamp => "timestamp",
            Self::NumberBase => "number-base",
            Self::Cron => "cron",
            Self::IpCidr => "ip-cidr",
            Self::Chmod => "chmod",
            Self::QueryToJson => "query-to-json",
            Self::QrTemplate => "qr-template",
            Self::Base64Text => "base64-text",
            Self::Base64Image => "base64-image",
            Self::Url => "url",
            Self::Html => "html",
            Self::Gzip => "gzip",
            Self::Jwt => "jwt",
            Self::CertInspector => "cert-inspector",
            Self::Qr => "qr",
            Self::Escape => "escape",
            Self::JsonFormatter => "json-formatter",
            Self::SqlFormatter => "sql-formatter",
            Self::XmlFormatter => "xml-formatter",
            Self::Hash => "hash",
            Self::Uuid => "uuid",
            Self::Lorem => "lorem",
            Self::Password => "password",
            Self::JsonToCode => "json-to-code",
            Self::Color => "color",
            Self::ColorBlindness => "color-blindness",
            Self::Regex => "regex",
            Self::JsonPath => "json-path",
            Self::TextUtils => "text-utils",
            Self::TextDiff => "text-diff",
            Self::ListCompare => "list-compare",
            Self::Markdown => "markdown",
        }
    }

    /// Parses a kebab-case tool key into a [`ToolId`].
    pub fn from_key(key: &str) -> Option<Self> {
        TOOLS.iter().find(|m| m.id.key() == key).map(|m| m.id)
    }
}

/// Top-level sidebar/home category.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Category {
    Converters,
    Encoders,
    Formatters,
    Generators,
    Graphics,
    Testers,
    Text,
}

impl Category {
    /// All categories in sidebar display order.
    pub const ALL: &'static [Category] = &[
        Category::Converters,
        Category::Encoders,
        Category::Formatters,
        Category::Generators,
        Category::Graphics,
        Category::Testers,
        Category::Text,
    ];

    /// Fluent message ID for this category's localized name.
    pub const fn label_id(self) -> &'static str {
        match self {
            Self::Converters => "cat-converters",
            Self::Encoders => "cat-encoders",
            Self::Formatters => "cat-formatters",
            Self::Generators => "cat-generators",
            Self::Graphics => "cat-graphics",
            Self::Testers => "cat-testers",
            Self::Text => "cat-text",
        }
    }
}

/// Static metadata describing a tool in the UI and search index.
#[derive(Debug, Clone, Copy)]
pub struct ToolMeta {
    pub id: ToolId,
    pub category: Category,
    pub icon: IconName,
    pub name_id: &'static str,
    pub desc_id: &'static str,
    pub keywords: &'static [&'static str],
}

/// Master catalog of all 33 built-in tools.
pub const TOOLS: &[ToolMeta] = &[
    // Converters
    ToolMeta {
        id: ToolId::JsonYaml,
        category: Category::Converters,
        icon: IconName::ArrowLeftRight,
        name_id: "tool-json-yaml",
        desc_id: "tool-json-yaml.desc",
        keywords: &["json", "yaml", "yml", "convert", "转换"],
    },
    ToolMeta {
        id: ToolId::JsonToml,
        category: Category::Converters,
        icon: IconName::FileData,
        name_id: "tool-json-toml",
        desc_id: "tool-json-toml.desc",
        keywords: &["json", "toml", "cargo", "config", "convert", "配置", "转换"],
    },
    ToolMeta {
        id: ToolId::CsvJson,
        category: Category::Converters,
        icon: IconName::Table,
        name_id: "tool-csv-json",
        desc_id: "tool-csv-json.desc",
        keywords: &["csv", "tsv", "json", "table", "spreadsheet", "表格", "转换"],
    },
    ToolMeta {
        id: ToolId::Timestamp,
        category: Category::Converters,
        icon: IconName::Clock,
        name_id: "tool-timestamp",
        desc_id: "tool-timestamp.desc",
        keywords: &[
            "timestamp",
            "unix",
            "epoch",
            "date",
            "time",
            "iso",
            "timezone",
            "时间戳",
            "日期",
        ],
    },
    ToolMeta {
        id: ToolId::NumberBase,
        category: Category::Converters,
        icon: IconName::Sigma,
        name_id: "tool-number-base",
        desc_id: "tool-number-base.desc",
        keywords: &[
            "base", "radix", "bin", "oct", "dec", "hex", "binary", "进制",
        ],
    },
    ToolMeta {
        id: ToolId::Cron,
        category: Category::Converters,
        icon: IconName::CalendarCheck,
        name_id: "tool-cron",
        desc_id: "tool-cron.desc",
        keywords: &["cron", "crontab", "schedule", "定时", "表达式"],
    },
    ToolMeta {
        id: ToolId::IpCidr,
        category: Category::Converters,
        icon: IconName::Globe,
        name_id: "tool-ip-cidr",
        desc_id: "tool-ip-cidr.desc",
        keywords: &[
            "ip", "ipv4", "ipv6", "cidr", "subnet", "netmask", "network", "子网", "掩码", "网段",
        ],
    },
    ToolMeta {
        id: ToolId::Chmod,
        category: Category::Converters,
        icon: IconName::FileShell,
        name_id: "tool-chmod",
        desc_id: "tool-chmod.desc",
        keywords: &[
            "chmod",
            "unix",
            "linux",
            "permission",
            "octal",
            "rwx",
            "755",
            "644",
            "权限",
        ],
    },
    ToolMeta {
        id: ToolId::QueryToJson,
        category: Category::Converters,
        icon: IconName::Braces,
        name_id: "tool-query-to-json",
        desc_id: "tool-query-to-json.desc",
        keywords: &[
            "query", "param", "params", "get", "url", "search", "查询", "参数",
        ],
    },
    ToolMeta {
        id: ToolId::QrTemplate,
        category: Category::Encoders,
        icon: IconName::Tag,
        name_id: "tool-qr-template",
        desc_id: "tool-qr-template.desc",
        keywords: &[
            "qr",
            "qrcode",
            "template",
            "batch",
            "label",
            "二维码",
            "模板",
        ],
    },
    // Encoders / Decoders
    ToolMeta {
        id: ToolId::Base64Text,
        category: Category::Encoders,
        icon: IconName::FileBinary,
        name_id: "tool-base64-text",
        desc_id: "tool-base64-text.desc",
        keywords: &["base64", "b64", "encode", "decode", "编码", "解码"],
    },
    ToolMeta {
        id: ToolId::Base64Image,
        category: Category::Encoders,
        icon: IconName::FileImage,
        name_id: "tool-base64-image",
        desc_id: "tool-base64-image.desc",
        keywords: &["base64", "image", "png", "jpeg", "datauri", "图片"],
    },
    ToolMeta {
        id: ToolId::Url,
        category: Category::Encoders,
        icon: IconName::Link,
        name_id: "tool-url",
        desc_id: "tool-url.desc",
        keywords: &["url", "uri", "percent", "query", "encode", "decode", "链接"],
    },
    ToolMeta {
        id: ToolId::Html,
        category: Category::Encoders,
        icon: IconName::AngleBrackets,
        name_id: "tool-html",
        desc_id: "tool-html.desc",
        keywords: &["html", "entity", "entities", "escape", "实体"],
    },
    ToolMeta {
        id: ToolId::Gzip,
        category: Category::Encoders,
        icon: IconName::FileArchive,
        name_id: "tool-gzip",
        desc_id: "tool-gzip.desc",
        keywords: &["gzip", "gz", "compress", "decompress", "deflate", "压缩"],
    },
    ToolMeta {
        id: ToolId::Jwt,
        category: Category::Encoders,
        icon: IconName::Key,
        name_id: "tool-jwt",
        desc_id: "tool-jwt.desc",
        keywords: &[
            "jwt", "token", "jws", "hs256", "rs256", "es256", "jwk", "auth", "bearer", "令牌",
        ],
    },
    ToolMeta {
        id: ToolId::CertInspector,
        category: Category::Encoders,
        icon: IconName::FileLock,
        name_id: "tool-cert-inspector",
        desc_id: "tool-cert-inspector.desc",
        keywords: &[
            "x509",
            "cert",
            "certificate",
            "pem",
            "der",
            "crt",
            "ssl",
            "tls",
            "san",
            "证书",
        ],
    },
    ToolMeta {
        id: ToolId::Qr,
        category: Category::Encoders,
        icon: IconName::Smartphone,
        name_id: "tool-qr",
        desc_id: "tool-qr.desc",
        keywords: &["qr", "qrcode", "barcode", "二维码"],
    },
    ToolMeta {
        id: ToolId::Escape,
        category: Category::Encoders,
        icon: IconName::Quote,
        name_id: "tool-escape",
        desc_id: "tool-escape.desc",
        keywords: &["escape", "unescape", "string", "unicode", "sql", "转义"],
    },
    // Formatters
    ToolMeta {
        id: ToolId::JsonFormatter,
        category: Category::Formatters,
        icon: IconName::Braces,
        name_id: "tool-json-formatter",
        desc_id: "tool-json-formatter.desc",
        keywords: &["json", "format", "pretty", "minify", "tree", "格式化"],
    },
    ToolMeta {
        id: ToolId::SqlFormatter,
        category: Category::Formatters,
        icon: IconName::Database,
        name_id: "tool-sql-formatter",
        desc_id: "tool-sql-formatter.desc",
        keywords: &["sql", "query", "format", "database", "数据库"],
    },
    ToolMeta {
        id: ToolId::XmlFormatter,
        category: Category::Formatters,
        icon: IconName::FileCode,
        name_id: "tool-xml-formatter",
        desc_id: "tool-xml-formatter.desc",
        keywords: &["xml", "html", "svg", "format", "minify", "格式化"],
    },
    // Generators
    ToolMeta {
        id: ToolId::Hash,
        category: Category::Generators,
        icon: IconName::Hash,
        name_id: "tool-hash",
        desc_id: "tool-hash.desc",
        keywords: &[
            "hash", "checksum", "md5", "sha1", "sha256", "sha512", "sha3", "crc32", "hmac", "哈希",
            "摘要", "校验",
        ],
    },
    ToolMeta {
        id: ToolId::Uuid,
        category: Category::Generators,
        icon: IconName::Asterisk,
        name_id: "tool-uuid",
        desc_id: "tool-uuid.desc",
        keywords: &["uuid", "guid", "ulid", "id", "v4", "v7", "生成"],
    },
    ToolMeta {
        id: ToolId::Lorem,
        category: Category::Generators,
        icon: IconName::AlignJustify,
        name_id: "tool-lorem",
        desc_id: "tool-lorem.desc",
        keywords: &["lorem", "ipsum", "placeholder", "dummy", "text", "假文"],
    },
    ToolMeta {
        id: ToolId::Password,
        category: Category::Generators,
        icon: IconName::LockKeyhole,
        name_id: "tool-password",
        desc_id: "tool-password.desc",
        keywords: &["password", "passphrase", "secret", "random", "密码"],
    },
    ToolMeta {
        id: ToolId::JsonToCode,
        category: Category::Generators,
        icon: IconName::Code,
        name_id: "tool-json-to-code",
        desc_id: "tool-json-to-code.desc",
        keywords: &[
            "json",
            "code",
            "type",
            "typescript",
            "rust",
            "struct",
            "go",
            "python",
            "dataclass",
            "代码",
            "类型",
        ],
    },
    // Graphics
    ToolMeta {
        id: ToolId::Color,
        category: Category::Graphics,
        icon: IconName::Palette,
        name_id: "tool-color",
        desc_id: "tool-color.desc",
        keywords: &[
            "color", "colour", "hex", "rgb", "hsl", "hsv", "cmyk", "wcag", "颜色", "色板",
        ],
    },
    ToolMeta {
        id: ToolId::ColorBlindness,
        category: Category::Graphics,
        icon: IconName::Eye,
        name_id: "tool-color-blindness",
        desc_id: "tool-color-blindness.desc",
        keywords: &[
            "color",
            "blindness",
            "accessibility",
            "a11y",
            "protanopia",
            "deuteranopia",
            "tritanopia",
            "色盲",
            "无障碍",
        ],
    },
    // Testers
    ToolMeta {
        id: ToolId::Regex,
        category: Category::Testers,
        icon: IconName::Regex,
        name_id: "tool-regex",
        desc_id: "tool-regex.desc",
        keywords: &["regex", "regexp", "pattern", "match", "replace", "正则"],
    },
    ToolMeta {
        id: ToolId::JsonPath,
        category: Category::Testers,
        icon: IconName::Filter,
        name_id: "tool-json-path",
        desc_id: "tool-json-path.desc",
        keywords: &["jsonpath", "json", "query", "path", "rfc9535", "查询"],
    },
    // Text
    ToolMeta {
        id: ToolId::TextUtils,
        category: Category::Text,
        icon: IconName::Type,
        name_id: "tool-text-utils",
        desc_id: "tool-text-utils.desc",
        keywords: &[
            "text",
            "case",
            "camel",
            "snake",
            "kebab",
            "sort",
            "dedup",
            "stats",
            "word",
            "count",
            "大小写",
            "文本",
            "统计",
            "排序",
        ],
    },
    ToolMeta {
        id: ToolId::TextDiff,
        category: Category::Text,
        icon: IconName::Compare,
        name_id: "tool-text-diff",
        desc_id: "tool-text-diff.desc",
        keywords: &["diff", "compare", "patch", "对比", "差异"],
    },
    ToolMeta {
        id: ToolId::ListCompare,
        category: Category::Text,
        icon: IconName::SplitView,
        name_id: "tool-list-compare",
        desc_id: "tool-list-compare.desc",
        keywords: &[
            "list",
            "set",
            "union",
            "intersect",
            "diff",
            "集合",
            "交集",
            "并集",
        ],
    },
    ToolMeta {
        id: ToolId::Markdown,
        category: Category::Text,
        icon: IconName::Markdown,
        name_id: "tool-markdown",
        desc_id: "tool-markdown.desc",
        keywords: &["markdown", "md", "preview", "render", "预览"],
    },
];

/// Returns static metadata for `id`.
pub fn meta(id: ToolId) -> &'static ToolMeta {
    TOOLS
        .iter()
        .find(|m| m.id == id)
        .expect("every ToolId must be present in TOOLS")
}

/// Whether a tool should appear in menus and search. The original standalone QR tool was
/// replaced by QR Template Studio; its registry entry stays for old-config compatibility.
pub fn is_visible(id: ToolId) -> bool {
    id != ToolId::Qr
}

/// Iterates over tools that should be shown to the user.
pub fn visible_tools() -> impl Iterator<Item = &'static ToolMeta> {
    TOOLS.iter().filter(|m| is_visible(m.id))
}

/// Iterates over visible tools belonging to `category`.
pub fn tools_in(category: Category) -> impl Iterator<Item = &'static ToolMeta> {
    visible_tools().filter(move |m| m.category == category)
}

/// Searches tools by localized name, description, category name, key, and keywords.
///
/// Prefix matches on the localized name rank first, followed by substring name matches,
/// keyword/key matches, and description/category matches.
pub fn search(query: &str) -> Vec<ToolId> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return visible_tools().map(|m| m.id).collect();
    }

    let mut scored: Vec<(u8, usize, ToolId)> = Vec::new();
    for (index, item) in TOOLS.iter().enumerate() {
        if !is_visible(item.id) {
            continue;
        }
        let name = i18n::msg(item.name_id).to_string().to_lowercase();
        let desc = i18n::msg(item.desc_id).to_string().to_lowercase();
        let cat = i18n::msg(item.category.label_id())
            .to_string()
            .to_lowercase();

        let score = if name.starts_with(&q) {
            0
        } else if name.contains(&q) {
            1
        } else if item.id.key().contains(&q)
            || item.keywords.iter().any(|k| k.to_lowercase().contains(&q))
        {
            2
        } else if desc.contains(&q) || cat.contains(&q) {
            3
        } else {
            continue;
        };
        scored.push((score, index, item.id));
    }

    scored.sort_by_key(|&(rank, index, _)| (rank, index));
    scored.into_iter().map(|(_, _, id)| id).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn all_tool_keys_are_unique_and_roundtrip() {
        let mut keys = HashSet::new();
        for item in TOOLS {
            assert!(
                keys.insert(item.id.key()),
                "duplicate key {}",
                item.id.key()
            );
            assert_eq!(ToolId::from_key(item.id.key()), Some(item.id));
            assert_eq!(meta(item.id).id, item.id);
        }
        assert_eq!(TOOLS.len(), 35);
    }

    #[test]
    fn retired_qr_tool_is_hidden_from_menus_and_search() {
        assert!(!is_visible(ToolId::Qr));
        assert!(visible_tools().all(|m| m.id != ToolId::Qr));
        assert!(!tools_in(Category::Encoders).any(|m| m.id == ToolId::Qr));
        let hits = search("二维码");
        assert!(!hits.contains(&ToolId::Qr));
        assert!(hits.contains(&ToolId::QrTemplate));
    }

    #[test]
    fn search_ranks_prefix_matches_first() {
        crate::i18n::translations().install();
        let results = search("base64");
        assert!(results.len() >= 2);
        assert!(matches!(
            results[0],
            ToolId::Base64Text | ToolId::Base64Image
        ));

        let jwt = search("jwt");
        assert_eq!(jwt.first(), Some(&ToolId::Jwt));

        let empty = search("zzz-nonexistent-tool-xyz");
        assert!(empty.is_empty());
    }
}
