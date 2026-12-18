# FeatherKit 工具名称、描述及工具内部文案（zh-CN）

# 转换器
tool-json-yaml = JSON ↔ YAML
    .desc = 在 JSON 与 YAML 之间互相转换并保持键顺序。
tool-json-toml = JSON ↔ TOML
    .desc = 在 JSON 对象与 TOML 配置文件之间双向转换。
tool-csv-json = CSV ↔ JSON
    .desc = RFC 4180 CSV 与 JSON 双向转换，支持原生表格预览。
tool-timestamp = 时间戳转换
    .desc = 双向转换 Unix 时间戳与可读日期，支持多时区。
tool-number-base = 进制转换
    .desc = 支持任意精度与负数的二、八、十、十六进制互转。
tool-cron = Cron 解析
    .desc = 解析 Cron 表达式并预览未来多次触发时间。
tool-ip-cidr = IP / CIDR 子网计算
    .desc = 计算 IPv4/IPv6 网段范围、掩码、归属测试与子网拆分。
tool-chmod = Chmod 权限计算
    .desc = 在勾选矩阵、八进制数字与 ls -l 符号权限之间实时互转。
tool-query-to-json = Query 转 JSON
    .desc = 将 URL 或查询字符串中的 GET 参数转换为 JSON 对象。

# 编码 / 解码
tool-base64-text = Base64 文本
    .desc = 编解码 UTF-8 文本，支持 URL-Safe 与二进制十六进制预览。
tool-base64-image = Base64 图片
    .desc = 图片文件与 Base64 互转，支持 PNG/JPEG 原生预览与保存。
tool-url = URL 编解码
    .desc = 对 URL 组件、完整链接或表单进行百分号编解码并解析参数。
tool-html = HTML 实体
    .desc = 编解码 HTML 特殊字符与非 ASCII 数字实体。
tool-gzip = GZip 压缩
    .desc = 将文本 GZip 压缩为 Base64 或解压 GZip 数据并展示压缩率。
tool-jwt = JWT 调试器
    .desc = 解析 JWT 声明，支持 HS/RS/ES（密钥、PEM、JWK）验签与编码生成。
tool-cert-inspector = X.509 证书解析
    .desc = 解析 PEM/DER 证书的主体、签发者、SAN、有效期与指纹。
tool-qr = 二维码生成
    .desc = 生成可配置纠错等级与尺寸的二维码并导出 PNG。
tool-qr-template = 二维码模板工作台
    .desc = 保存占位符模板、截图解码，点击生成后记录二维码内容。
tool-escape = 字符串转义
    .desc = 支持 JSON、C/JS、Unicode 与 SQL 风格的字符串转义与反转义。

# 格式化
tool-json-formatter = JSON 格式化
    .desc = 格式化、压缩、校验 JSON，并提供原生树视图浏览。
tool-sql-formatter = SQL 格式化
    .desc = 美化 SQL 查询，支持自定义缩进与关键字大小写。
tool-xml-formatter = XML 格式化
    .desc = 美化或压缩 XML 文档，保留注释与 CDATA。

# 生成器
tool-hash = 哈希 / 校验和
    .desc = 计算文本或文件的 MD5、SHA-1/2/3、CRC32 与 HMAC，支持校验比对。
tool-uuid = UUID / ULID 生成
    .desc = 批量生成 UUID v4/v7、ULID 或 Nil，并解析已有 UUID 信息。
tool-lorem = Lorem Ipsum 假文
    .desc = 生成拉丁文或中文占位词、句子与段落。
tool-password = 密码生成
    .desc = 使用密码学安全随机数生成强密码并评估熵强度。
tool-json-to-code = JSON → 代码类型
    .desc = 从 JSON 自动推导并生成 TypeScript、Rust、Go 与 Python 类型定义。

# 图形
tool-color = 颜色转换
    .desc = 拾色并互转 HEX/RGB/HSL/HSV/CMYK，检查 WCAG 对比度与色阶。
tool-color-blindness = 色盲视觉模拟
    .desc = 模拟 7 种常见色觉障碍下的颜色与 PNG 图像显示效果。

# 测试器
tool-regex = 正则测试
    .desc = 实时测试正则表达式，查看高亮预览、捕获分组与替换结果。
tool-json-path = JSONPath 测试
    .desc = 使用 RFC 9535 JSONPath 表达式查询 JSON 数据。

# 文本
tool-text-utils = 文本工具
    .desc = 转换命名大小写、排序去重等行处理，并统计字数与阅读时长。
tool-text-diff = 文本对比
    .desc = 对比两段文本的行、词或字符级差异并高亮变更。
tool-list-compare = 列表比较
    .desc = 计算两个列表的差集、交集与并集。
tool-markdown = Markdown 预览
    .desc = 编辑 Markdown 并使用原生组件实时渲染预览。

# Base64 文本
base64-mode = 转换模式
base64-url-safe = URL 安全字符表
base64-url-safe-desc = 使用 '-' 和 '_' 替代 '+' 和 '/'。
base64-no-pad = 省略填充符
base64-no-pad-desc = 不在末尾附加 '=' 填充字符。
base64-binary-notice = 解码结果（{ $bytes } 字节）不是有效 UTF-8 文本，以下展示十六进制预览。

# JSON 格式化
json-sort-keys = 按键名排序
json-sort-keys-desc = 递归按字母顺序排列所有 JSON 对象的键。
json-view-text = 文本
json-view-tree = 树视图
json-tree-truncated = 为保证流畅渲染，树视图仅展示前 { $limit } 个节点。
json-tree-empty = 输入有效 JSON 即可浏览其树形结构。
json-tree-search = 筛选键名、值或路径…
json-tree-no-match = 没有匹配当前筛选条件的节点。
json-tree-copy-path = 复制 JSONPath
json-tree-copy-value = 复制节点 JSON

# JSON <-> YAML
json-yaml-direction = 转换方向
json-yaml-j2y = JSON → YAML
json-yaml-y2j = YAML → JSON
json-yaml-json-indent = JSON 缩进

# URL 编解码
url-mode-component = 组件（encodeURIComponent）
url-mode-full = 完整 URL（encodeURI）
url-mode-form = 表单（空格转为 '+'）
url-parsed-title = URL 结构解析
url-part = 部分
url-value = 值
url-query-params = 查询参数
url-param-key = 参数名
url-param-value = 参数值

# HTML 实体
html-scope = 编码范围
html-scope-special = 仅特殊字符（< > & " '）
html-scope-non-ascii = 特殊字符 + 全部非 ASCII（数字实体）

# JWT 调试器
jwt-tab-decode = 解码与验签
jwt-tab-encode = 编码生成
jwt-token = JWT 令牌
jwt-header = Header 头部
jwt-payload = Payload 载荷
jwt-claims = 标准声明
jwt-claim-name = 声明
jwt-claim-value = 原始值
jwt-claim-info = 说明
jwt-expired = 已过期
jwt-not-yet-valid = 尚未生效
jwt-active = 有效期内
jwt-verify-section = 签名校验
jwt-algorithm = 签名算法
jwt-secret = 密钥
jwt-secret-placeholder = 输入 HMAC 签名密钥…
jwt-secret-base64 = 密钥为 Base64 编码
jwt-pubkey = 公钥（PEM / X.509 证书 / JWK）
jwt-pubkey-hint = 支持 SPKI PUBLIC KEY、RSA PUBLIC KEY、X.509 CERTIFICATE PEM，以及 JWK / JWKS JSON。
jwt-sig-valid = 签名有效
jwt-sig-invalid = 签名无效
jwt-sig-unverified = 输入密钥或公钥以校验签名
jwt-sig-unsupported = 暂不支持该算法的离线验签（当前支持 HS256/384/512、RS256/384/512、ES256/384）。

# 哈希 / 校验和
hash-tab-text = 文本
hash-tab-file = 文件
hash-algorithms = 算法选择
hash-hmac = HMAC 模式
hash-hmac-desc = 使用密钥计算带密钥的 HMAC 摘要（不含 CRC32）。
hash-hmac-key = HMAC 密钥
hash-hmac-key-placeholder = 输入密钥…
hash-pick-file = 选择文件
hash-file-selected = { $name }（{ $size }）
hash-file-hint = 点击选择文件，或直接将文件拖入窗口以计算哈希。
hash-verify = 校验期望值
hash-verify-placeholder = 粘贴期望的哈希值，匹配的行将高亮显示…
hash-matched = 匹配成功
hash-no-match = 未匹配到相同摘要

# UUID / ULID
uuid-version = ID 类型
uuid-count = 生成数量
uuid-hyphens = 包含连字符
uuid-braces = 添加花括号
uuid-inspect-section = 解析 UUID
uuid-inspect-placeholder = 粘贴 UUID 以查看版本、变体与时间戳…
uuid-inspect-version = 版本
uuid-inspect-variant = 变体
uuid-inspect-timestamp = 内嵌时间（v7）
uuid-inspect-standard = 标准格式

# 时间戳转换
ts-unix-input = Unix 时间戳
ts-unix-placeholder = 如 1700000000 或 1700000000000
ts-unit = 时间戳单位
ts-unit-auto = 自动识别
ts-unit-sec = 秒 (s)
ts-unit-ms = 毫秒 (ms)
ts-unit-us = 微秒 (µs)
ts-unit-ns = 纳秒 (ns)
ts-date-input = 日期时间字符串
ts-date-placeholder = 如 2026-12-05 14:30:00 或 2026-12-05T14:30:00Z
ts-now = 当前时间
ts-timezone = 目标时区
ts-out-local = 本地时间
ts-out-selected-tz = 目标时区时间
ts-out-utc-iso = UTC (ISO 8601)
ts-out-rfc3339 = RFC 3339
ts-out-rfc2822 = RFC 2822
ts-out-unix-s = Unix 秒
ts-out-unix-ms = Unix 毫秒
ts-out-relative = 相对时间
ts-out-weekday = 星期
ts-out-day-of-year = 年内第几天
ts-out-iso-week = ISO 周数

# 进制转换
numbase-input = 数值输入
numbase-input-placeholder = 如 255、0xFF、0b11111111、-42
numbase-input-base = 输入进制
numbase-auto = 自动识别（0x / 0b / 0o / 十进制）
numbase-bin = 二进制 (BIN)
numbase-oct = 八进制 (OCT)
numbase-dec = 十进制 (DEC)
numbase-hex = 十六进制 (HEX)
numbase-group = 分组显示
numbase-group-desc = 每 4 位（十进制每 3 位）插入空格以便阅读。

# 正则测试
regex-pattern = 正则表达式
regex-pattern-placeholder = 如 (?P<user>\w+)@(?P<host>[\w.-]+)
regex-flag-i = 忽略大小写 (?i)
regex-flag-m = 多行模式 (?m)
regex-flag-s = 点号匹配换行 (?s)
regex-flag-x = 忽略空白与注释 (?x)
regex-flag-u = 非贪婪 / 反转贪婪 (?U)
regex-no-lookaround = 基于 Rust regex 引擎（线性时间防回溯；暂不支持环视断言与反向引用）。
regex-test-text = 测试文本
regex-matches-count = 共 { $count } 处匹配
regex-preview = 匹配高亮预览
regex-preview-truncated = 预览已截断至前 5,000 字符 / 500 处匹配。
regex-col-index = 序号
regex-col-match = 匹配文本
regex-col-range = 起止位置
regex-col-groups = 捕获分组
regex-replace-section = 替换
regex-replace-placeholder = 支持 $1、$2、${name}…
regex-replace-output = 替换结果
regex-presets = 常用预设
regex-preset-email = 电子邮箱
regex-preset-url = HTTP / HTTPS 链接
regex-preset-ipv4 = IPv4 地址
regex-preset-iso-date = ISO 日期 (YYYY-MM-DD)
regex-preset-semver = 语义化版本号
regex-preset-uuid = UUID
regex-preset-hex-color = 十六进制颜色
regex-preset-cn-phone = 中国大陆手机号
regex-cheatsheet = 正则语法速查
regex-cheatsheet-classes = 字符类：. 任意字符 | \d 数字 | \w 单词字符 | \s 空白 | [a-z] 范围 | [^0-9] 取反
regex-cheatsheet-quantifiers = 量词与锚点：* 0+ | + 1+ | ? 0/1 | {"{"}n,m{"}"} 次数 | *? +? 惰性 | ^ 行首 $ 行尾 \b 词边界
regex-cheatsheet-groups = 分组：(abc) 捕获 | (?P<name>abc) 命名捕获 | (?:abc) 非捕获 | a|b 分支选择

# 文本工具
textu-case-group = 大小写与命名转换
textu-case-upper = 全大写
textu-case-lower = 全小写
textu-case-title = 标题大小写
textu-case-sentence = 句首大写
textu-case-camel = 小驼峰
textu-case-pascal = 大驼峰
textu-case-snake = 蛇形命名
textu-case-constant = 常量命名
textu-case-kebab = 短横线命名
textu-case-dot = 点分命名
textu-line-group = 行处理
textu-other-group = 其他变换
textu-stats-group = 文本统计
textu-apply-input = 将输出填回输入
textu-sort-asc = 升序 A → Z
textu-sort-desc = 降序 Z → A
textu-sort-natural = 自然排序
textu-reverse-lines = 反转行序
textu-dedup = 去除重复行
textu-remove-empty = 移除空行
textu-trim-lines = 去除行首尾空白
textu-shuffle = 随机打乱
textu-line-numbers = 添加行号
textu-reverse-text = 反转字符
textu-to-halfwidth = 全角 → 半角
textu-to-fullwidth = 半角 → 全角
textu-stat-chars = 字符数
textu-stat-nonws = 非空白字符
textu-stat-bytes = UTF-8 字节
textu-stat-words = 单词数
textu-stat-lines = 行数
textu-stat-paragraphs = 段落数
textu-stat-cjk = 中文字符
textu-stat-read-time = 预计阅读时长

# GZip 压缩
gzip-compress = 压缩
gzip-decompress = 解压
gzip-mode-tip = 压缩：文本 → Base64 GZip；解压：Base64 GZip → 文本
gzip-level = 压缩级别
gzip-ratio = 压缩率：{ $ratio }%
gzip-sizes = { $orig } → { $comp }

# 字符串转义
escape-action-escape = 转义
escape-action-unescape = 反转义
escape-style = 转义风格
escape-style-json = JSON 字符串
escape-style-cjs = C / JavaScript
escape-style-unicode = Unicode（\uXXXX）
escape-style-sql = SQL 单引号

# SQL 格式化
sql-uppercase = 关键字大写
sql-uppercase-desc = 将 SQL 保留关键字转为全大写。
sql-lines-between = 查询间空行数

# Lorem Ipsum 假文
lorem-unit = 生成单位
lorem-words = 单词 / 词组
lorem-sentences = 句子
lorem-paragraphs = 段落
lorem-count = 数量
lorem-lang = 语言
lorem-lang-latin = 拉丁文
lorem-lang-chinese = 中文假文
lorem-start-classic = 以 "Lorem ipsum…" 开头

# 密码生成
pwd-length = 密码长度
pwd-count = 生成数量
pwd-chars = 字符集
pwd-upper = A–Z
pwd-lower = a–z
pwd-digits = 0–9
pwd-symbols = 符号
pwd-exclude-ambiguous = 排除易混淆字符
pwd-exclude-ambiguous-desc = 移除外观相似字符（0, O, 1, l, I, |）。
pwd-custom-symbols = 自定义符号集
pwd-entropy = 熵值 { $bits } bits
pwd-weak = 弱
pwd-fair = 一般
pwd-good = 良好
pwd-strong = 强
pwd-very-strong = 极强

# 颜色转换
color-picker-label = 拾色器
color-input-label = 颜色值输入
color-input-placeholder = #4F46E5、rgb(79, 70, 229)、hsl(243, 75%, 59%) 或 CSS 颜色名…
color-formats = 颜色格式
color-contrast = WCAG 对比度
color-wcag-aa-large = AA 大字号
color-wcag-fail = 不达标
color-on-white = 白色背景 (#FFFFFF)
color-on-black = 黑色背景 (#000000)
color-shades = 明暗色阶（点击选用）

# Cron 解析
cron-expr = Cron 表达式
cron-expr-placeholder = 如 */15 * * * *
cron-with-seconds = 包含秒字段（6 段式）
cron-count = 展示触发次数
cron-meaning = 自然语言说明
cron-next-runs = 未来触发时间
cron-col-index = 序号
cron-col-time = 本地时间
cron-col-relative = 相对时间
cron-col-weekday = 星期
cron-field-second = 秒
cron-field-minute = 分钟
cron-field-hour = 小时
cron-field-dom = 日
cron-field-month = 月
cron-field-dow = 星期
cron-token-any = 任意值（{ $range }）
cron-token-step = 在 { $range } 内每隔 { $step }
cron-token-stepped = 带步长的范围：{ $value }
cron-token-list = 指定列表：{ $value }
cron-token-range = 范围（含两端）：{ $value }
cron-token-exact = 固定为 { $value }（可选 { $range }）
cron-fields = 字段解析
cron-col-field = 字段
cron-col-expr = 原值
cron-col-desc = 含义
cron-cheatsheet = 语法速查
cron-cheatsheet-body = * 任意值  |  , 枚举列表 (1,3,5)  |  - 范围 (1-5)  |  / 步长 (*/15)  |  MON-FRI 工作日

# 文本对比
diff-old = 原文
diff-new = 新文
diff-granularity = 对比粒度
diff-line = 按行
diff-word = 按词
diff-char = 按字符
diff-ignore-case = 忽略大小写
diff-ignore-ws = 忽略行首尾空白
diff-identical = 两段文本完全一致。
diff-summary = +{ $added } / −{ $removed }

# 列表比较
listcmp-list-a = 列表 A
listcmp-list-b = 列表 B
listcmp-ignore-case = 忽略大小写
listcmp-trim = 去除首尾空白
listcmp-dedup = 去除重复项
listcmp-only-a = 仅 A ({ $count })
listcmp-only-b = 仅 B ({ $count })
listcmp-intersection = 交集 ({ $count })
listcmp-union = 并集 ({ $count })

# Markdown 预览
md-editor = Markdown 源码
md-preview = 原生预览
md-empty = 在左侧输入 Markdown 即可查看实时原生渲染预览。

# JSONPath 测试
jpath-query = JSONPath 表达式（RFC 9535）
jpath-query-placeholder = 如 $.store.book[*].author
jpath-matches = 共匹配 { $count } 项
jpath-suggest-title = 当前文档中的路径
jpath-suggest-empty = 没有匹配的路径。输入有效 JSON 后即可查看建议。
jpath-suggest-expand = 显示数组下标而非 [*]

# 二维码生成
qr-content = 编码内容
qr-ec = 纠错等级
qr-ec-l = 低 (L · 7%)
qr-ec-m = 中 (M · 15%)
qr-ec-q = 较高 (Q · 25%)
qr-ec-h = 高 (H · 30%)
qr-size = 输出尺寸 (px)
qr-margin = 静区边距 (模块数)
qr-save-png = 保存 PNG
qr-empty = 在上方输入文本以生成二维码预览。

# Base64 图片
b64img-tab-to-b64 = 文件 → Base64
b64img-tab-to-img = Base64 → 图片
b64img-pick-image = 选择图片文件
b64img-data-uri = 包含 Data URI 前缀
b64img-data-uri-desc = 在头部附加 data:image/...;base64,。
b64img-drop-hint = 点击选择图片文件，或直接将图片拖入窗口。
b64img-no-preview = 原生预览支持 PNG 与 JPEG，其他格式可查看元信息并保存为文件。
b64img-save-image = 保存图片

# JSON <-> TOML
json-toml-j2t = JSON → TOML
json-toml-t2j = TOML → JSON

# CSV <-> JSON
csv-c2j = CSV → JSON
csv-j2c = JSON → CSV
csv-delimiter = 分隔符
csv-delim-comma = 逗号 (,)
csv-delim-semicolon = 分号 (;)
csv-delim-tab = 制表符 (\t)
csv-delim-pipe = 竖线 (|)
csv-header = 首行为表头
csv-header-desc = 将 CSV 第一行作为 JSON 对象的键名。
csv-infer = 自动推断类型
csv-infer-desc = 自动识别数字、布尔值与 null，而非全部保留为字符串。
csv-view-text = 文本
csv-view-table = 表格预览
csv-table-empty = 输入有效 CSV 或 JSON 即可预览表格。
csv-table-truncated = 仅预览前 { $rows } 行 × { $cols } 列。

# IP / CIDR 子网计算
ipcidr-input = IP / CIDR 输入
ipcidr-input-placeholder = 如 192.168.10.42/24、10.0.0.1 255.255.0.0 或 2001:db8::/64
ipcidr-overview = 子网信息
ipcidr-canonical = 标准 CIDR
ipcidr-network = 网络地址
ipcidr-broadcast = 广播地址
ipcidr-usable-range = 可用主机范围
ipcidr-netmask = 子网掩码
ipcidr-wildcard = 通配符掩码
ipcidr-total = 总地址数
ipcidr-usable = 可用主机数
ipcidr-integer = 整数表示
ipcidr-binary-ip = 二进制 IP
ipcidr-binary-mask = 二进制掩码
ipcidr-class-loopback = 回环地址
ipcidr-class-private = 私有地址
ipcidr-class-link-local = 链路本地
ipcidr-class-cgnat = 运营商 NAT (RFC 6598)
ipcidr-class-doc = 文档示例网段
ipcidr-class-multicast = 组播地址
ipcidr-class-broadcast = 广播地址
ipcidr-class-unspecified = 未指定地址
ipcidr-class-ula = 唯一本地地址 (ULA)
ipcidr-class-public = 公网地址
ipcidr-contains-section = IP 归属检测
ipcidr-contains-placeholder = 输入待测 IP 地址以判断是否属于该子网…
ipcidr-contains-yes = 属于此子网
ipcidr-contains-no = 不在此子网
ipcidr-split-section = 子网拆分
ipcidr-split-prefix = 目标前缀
ipcidr-split-summary = 共 { $total } 个子网（展示前 { $shown } 个）
ipcidr-col-cidr = 子网 CIDR
ipcidr-col-range = 可用范围
ipcidr-col-broadcast = 广播地址

# Chmod 权限计算
chmod-input = 权限输入
chmod-input-placeholder = 如 755、0644、rwxr-xr-x 或 -rw-r--r--
chmod-filename = 目标路径
chmod-filename-placeholder = script.sh
chmod-matrix = 权限矩阵
chmod-col-scope = 角色
chmod-read = 读取 (4)
chmod-write = 写入 (2)
chmod-exec = 执行 (1)
chmod-owner = 所有者 (u)
chmod-group = 所属组 (g)
chmod-other = 其他用户 (o)
chmod-special = 特殊权限位
chmod-setuid = SetUID (4000)
chmod-setgid = SetGID (2000)
chmod-sticky = 粘滞位 Sticky (1000)
chmod-presets = 常用预设
chmod-results = 计算结果
chmod-octal = 八进制
chmod-octal-padded = 4 位八进制
chmod-symbolic = 符号模式 (ls -l)
chmod-clause = 符号表达式
chmod-cmd = Shell 命令

# X.509 证书解析
cert-input = PEM 证书内容
cert-select = 证书 #{ $index } / 共 { $total } 张
cert-open-file = 打开证书文件
cert-status-valid = 有效（剩余 { $days } 天）
cert-status-expired = 已过期（过期 { $days } 天）
cert-status-not-yet = 尚未生效（{ $days } 天后）
cert-summary = 证书概览
cert-version = 版本
cert-serial = 序列号
cert-sig-alg = 签名算法
cert-subject = 主体 (Subject)
cert-issuer = 签发者 (Issuer)
cert-not-before = 生效时间
cert-not-after = 过期时间
cert-pubkey = 公钥信息
cert-ca = 基本约束
cert-ca-yes = CA 证书
cert-ca-no = 终端实体证书（非 CA）
cert-san = 使用者备用名称 (SAN)
cert-key-usage = 密钥用途
cert-eku = 增强密钥用途
cert-fingerprints = 证书指纹
cert-empty = 粘贴 PEM 证书内容，或拖入 .pem / .crt / .der 文件即可解析。

# JSON -> 代码类型
jcode-lang = 目标语言
jcode-root = 根类型名称
jcode-all-opt = 全部可选
jcode-all-opt-desc = 将生成的全部字段标记为可选 / 可空。

# 色盲视觉模拟
cb-kind = 色觉障碍类型
cb-kind-protanopia = 红色盲 (Protanopia)
cb-kind-protanomaly = 红色弱 (Protanomaly)
cb-kind-deuteranopia = 绿色盲 (Deuteranopia)
cb-kind-deuteranomaly = 绿色弱 (Deuteranomaly)
cb-kind-tritanopia = 蓝色盲 (Tritanopia)
cb-kind-tritanomaly = 蓝色弱 (Tritanomaly)
cb-kind-achromatopsia = 全色盲 (Achromatopsia)
cb-open-png = 打开 PNG 图片
cb-reset-chart = 恢复测试色卡
cb-save-png = 保存模拟 PNG
cb-original = 原图
cb-simulated = 模拟效果
cb-palette-section = 单色模拟对比
cb-palette-input = 测试颜色
cb-palette-orig = 原始 HEX
cb-palette-sim = 模拟 HEX

# Query 转 JSON
queryjson-mode-auto = 自动
queryjson-mode-url = 完整 URL
queryjson-mode-raw = 查询字符串

# 二维码模板工作台
qrt-templates = 模板库
qrt-templates-empty = 暂无模板。在第 2 步底部为当前文本命名并保存，即可复用为模板。
qrt-template-save-caption = 保存为模板
qrt-template-name-placeholder = 新模板名称
qrt-template-save = 保存模板
qrt-template-delete = 删除
qrt-template-delete-row = 删除此模板
qrt-template-saved = 模板已保存
qrt-template-deleted = 模板已删除
qrt-template-select-placeholder = 搜索或选择模板
qrt-content = 模板文本
qrt-content-hint = 使用双花括号字段作占位符，然后在下方填写对应的值。
qrt-fields = 字段取值
qrt-field-placeholder = 内容
qrt-settings = 生成选项
qrt-preview = 二维码预览
qrt-pending = 待生成
qrt-generated = 二维码已生成
qrt-preview-content = 实际编码内容
qrt-copy-content = 复制
qrt-history-hint = 点击生成后记录 · 最多保留 { $max } 条
qrt-history-clear = 清空历史
qrt-history-cleared = 历史已清空
qrt-history = 生成历史
qrt-history-plain = 普通文本
qrt-history-empty = 暂无历史。点击「生成二维码」后才会记录，单击记录可载入内容。
qrt-history-delete-row = 删除此记录
qrt-history-deleted = 历史记录已删除
qrt-decode-title = 截图解码
qrt-decode-hint = 用系统截图工具截取二维码，然后粘贴或打开图片即可读取其内容。
qrt-decode-clipboard = 从剪贴板粘贴
qrt-decode-clipboard-empty = 剪贴板中没有图片，请先截图。
qrt-decode-open = 打开图片
qrt-decode-none = 未在图片中检测到二维码。
qrt-decode-applied = 内容已填入编辑器
qrt-decode-copy = 复制识别出的文本
qrt-decode-new-tab = 在新标签页中打开识别结果
qrt-step-template = 选择模板
qrt-step-content = 填写内容
qrt-step-options = 选项与生成
qrt-step-decode = 截图解码
qrt-generate = 生成二维码
qrt-template-count = 已保存 { $count } 个 · 可按名称搜索
