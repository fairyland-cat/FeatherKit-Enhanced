# FeatherKit Tool names, descriptions, and per-tool strings (en-US)

# Converters
tool-json-yaml = JSON ↔ YAML
    .desc = Convert between JSON and YAML while preserving key order.
tool-json-toml = JSON ↔ TOML
    .desc = Convert between JSON objects and TOML configuration files.
tool-csv-json = CSV ↔ JSON
    .desc = Convert between RFC 4180 CSV and JSON with native table preview.
tool-timestamp = Timestamp Converter
    .desc = Convert Unix timestamps and human-readable dates across time zones.
tool-number-base = Number Base Converter
    .desc = Convert arbitrary-precision numbers between BIN, OCT, DEC, and HEX.
tool-cron = Cron Parser
    .desc = Parse cron expressions and preview upcoming execution times.
tool-ip-cidr = IP / CIDR Calculator
    .desc = Calculate IPv4/IPv6 subnets, address ranges, containment, and splits.
tool-chmod = Chmod Calculator
    .desc = Convert Unix file permissions between checkboxes, octal, and symbolic modes.
tool-query-to-json = Query to JSON
    .desc = Convert GET query parameters from a URL or query string into a JSON object.

# Encoders / Decoders
tool-base64-text = Base64 Text
    .desc = Encode and decode UTF-8 text or inspect binary Base64 payloads.
tool-base64-image = Base64 Image
    .desc = Convert image files to Base64 data URIs and preview decoded images.
tool-url = URL Encoder / Decoder
    .desc = Percent-encode or decode URLs and inspect query parameters.
tool-html = HTML Entities
    .desc = Encode or decode HTML special characters and numeric entities.
tool-gzip = GZip Compressor
    .desc = Compress text to Base64 GZip or decompress GZip payloads.
tool-jwt = JWT Debugger
    .desc = Decode, verify HS/RS/ES signatures (secret, PEM, or JWK), and encode JWTs.
tool-cert-inspector = X.509 Certificate Inspector
    .desc = Inspect PEM/DER certificates: subject, issuer, SANs, validity, and fingerprints.
tool-qr = QR Code Generator
    .desc = Generate crisp QR codes with configurable error correction and PNG export.
tool-qr-template = QR Template Studio
    .desc = Save templates with placeholders, decode screenshots, and record codes only when you generate them.
tool-escape = String Escape / Unescape
    .desc = Escape or unescape strings for JSON, C/JS, Unicode, and SQL.

# Formatters
tool-json-formatter = JSON Formatter
    .desc = Format, minify, validate, and browse JSON documents as a tree.
tool-sql-formatter = SQL Formatter
    .desc = Format SQL queries with customizable indentation and keyword casing.
tool-xml-formatter = XML Formatter
    .desc = Pretty-print or minify XML documents while preserving comments and CDATA.

# Generators
tool-hash = Hash / Checksum
    .desc = Compute MD5, SHA-1/2/3, CRC32, and HMAC digests for text or files.
tool-uuid = UUID / ULID Generator
    .desc = Generate UUID v4/v7, ULID, or Nil IDs and inspect existing UUIDs.
tool-lorem = Lorem Ipsum
    .desc = Generate Latin or Chinese placeholder words, sentences, and paragraphs.
tool-password = Password Generator
    .desc = Generate cryptographically strong passwords with entropy estimation.
tool-json-to-code = JSON → Code Types
    .desc = Generate TypeScript, Rust, Go, and Python types directly from JSON.

# Graphics
tool-color = Color Converter
    .desc = Pick colors, convert between HEX/RGB/HSL/HSV/CMYK, and check WCAG contrast.
tool-color-blindness = Color Blindness Simulator
    .desc = Preview how colors and PNG images appear under 7 color vision deficiencies.

# Testers
tool-regex = Regex Tester
    .desc = Test regular expressions with live highlights, capture groups, and replacement.
tool-json-path = JSONPath Tester
    .desc = Query JSON documents with RFC 9535 JSONPath expressions.

# Text
tool-text-utils = Text Utilities
    .desc = Transform text case, manipulate lines, and view live text statistics.
tool-text-diff = Text Diff
    .desc = Compare two texts with line, word, or character diff highlighting.
tool-list-compare = List Compare
    .desc = Find unique items, intersections, and unions between two line lists.
tool-markdown = Markdown Preview
    .desc = Write Markdown and preview rendered blocks natively.

# Base64 Text
base64-mode = Conversion Mode
base64-url-safe = URL-Safe Alphabet
base64-url-safe-desc = Use '-' and '_' instead of '+' and '/'.
base64-no-pad = Omit Padding
base64-no-pad-desc = Do not append trailing '=' padding characters.
base64-binary-notice = Decoded payload ({ $bytes } bytes) is not valid UTF-8. Showing hexadecimal preview below.

# JSON Formatter
json-sort-keys = Sort Object Keys
json-sort-keys-desc = Recursively sort all object keys alphabetically.
json-view-text = Text
json-view-tree = Tree
json-tree-truncated = Tree view shows the first { $limit } nodes for smooth rendering.
json-tree-empty = Enter valid JSON to browse its tree structure.
json-tree-search = Filter keys, values, or paths…
json-tree-no-match = No nodes match the current filter.
json-tree-copy-path = Copy JSONPath
json-tree-copy-value = Copy node JSON

# JSON <-> YAML
json-yaml-direction = Conversion Direction
json-yaml-j2y = JSON → YAML
json-yaml-y2j = YAML → JSON
json-yaml-json-indent = JSON Indentation

# URL Encoder / Decoder
url-mode-component = Component (encodeURIComponent)
url-mode-full = Full URL (encodeURI)
url-mode-form = Form (space as '+')
url-parsed-title = Parsed URL Components
url-part = Component
url-value = Value
url-query-params = Query Parameters
url-param-key = Parameter
url-param-value = Value

# HTML Entities
html-scope = Encoding Scope
html-scope-special = Special Characters Only (< > & " ')
html-scope-non-ascii = Special + Non-ASCII (Numeric Entities)

# JWT Debugger
jwt-tab-decode = Decode & Verify
jwt-tab-encode = Encode
jwt-token = JWT Token
jwt-header = Header
jwt-payload = Payload
jwt-claims = Standard Claims
jwt-claim-name = Claim
jwt-claim-value = Value
jwt-claim-info = Interpretation
jwt-expired = Expired
jwt-not-yet-valid = Not yet valid
jwt-active = Active
jwt-verify-section = Signature Verification
jwt-algorithm = Algorithm
jwt-secret = Secret Key
jwt-secret-placeholder = Enter HMAC signing secret…
jwt-secret-base64 = Secret is Base64 encoded
jwt-pubkey = Public Key (PEM / X.509 / JWK)
jwt-pubkey-hint = Supports SPKI PUBLIC KEY, RSA PUBLIC KEY, X.509 CERTIFICATE PEM, JWK, and JWKS JSON.
jwt-sig-valid = Signature Verified
jwt-sig-invalid = Invalid Signature
jwt-sig-unverified = Enter key to verify
jwt-sig-unsupported = Verification for this algorithm is not supported offline yet (supports HS256/384/512, RS256/384/512, ES256/384).

# Hash / Checksum
hash-tab-text = Text
hash-tab-file = File
hash-algorithms = Algorithms
hash-hmac = HMAC Mode
hash-hmac-desc = Compute keyed HMAC digests using a secret key (CRC32 excluded).
hash-hmac-key = HMAC Secret Key
hash-hmac-key-placeholder = Enter secret key…
hash-pick-file = Choose File
hash-file-selected = { $name } ({ $size })
hash-file-hint = Choose a file or drag and drop one onto this window to hash it.
hash-verify = Verify Expected Digest
hash-verify-placeholder = Paste an expected hash to highlight a matching algorithm…
hash-matched = Matched
hash-no-match = No matching digest

# UUID / ULID
uuid-version = ID Type
uuid-count = Count
uuid-hyphens = Include Hyphens
uuid-braces = Wrap in Braces
uuid-inspect-section = Inspect UUID
uuid-inspect-placeholder = Paste a UUID to inspect its version, variant, and timestamp…
uuid-inspect-version = Version
uuid-inspect-variant = Variant
uuid-inspect-timestamp = Embedded Timestamp (v7)
uuid-inspect-standard = Canonical Form

# Timestamp Converter
ts-unix-input = Unix Timestamp
ts-unix-placeholder = e.g. 1700000000 or 1700000000000
ts-unit = Timestamp Unit
ts-unit-auto = Auto Detect
ts-unit-sec = Seconds (s)
ts-unit-ms = Milliseconds (ms)
ts-unit-us = Microseconds (µs)
ts-unit-ns = Nanoseconds (ns)
ts-date-input = Date / Time String
ts-date-placeholder = e.g. 2026-12-05 14:30:00 or 2026-12-05T14:30:00Z
ts-now = Now
ts-timezone = Target Time Zone
ts-out-local = Local Time
ts-out-selected-tz = Target Zone Time
ts-out-utc-iso = UTC (ISO 8601)
ts-out-rfc3339 = RFC 3339
ts-out-rfc2822 = RFC 2822
ts-out-unix-s = Unix Seconds
ts-out-unix-ms = Unix Milliseconds
ts-out-relative = Relative Time
ts-out-weekday = Day of Week
ts-out-day-of-year = Day of Year
ts-out-iso-week = ISO Week

# Number Base Converter
numbase-input = Number Input
numbase-input-placeholder = e.g. 255, 0xFF, 0b11111111, -42
numbase-input-base = Input Base
numbase-auto = Auto (0x / 0b / 0o / dec)
numbase-bin = Binary (Base 2)
numbase-oct = Octal (Base 8)
numbase-dec = Decimal (Base 10)
numbase-hex = Hexadecimal (Base 16)
numbase-group = Group Digits
numbase-group-desc = Insert spaces every 4 digits (or 3 for decimal) for readability.

# Regex Tester
regex-pattern = Regular Expression
regex-pattern-placeholder = e.g. (?P<user>\w+)@(?P<host>[\w.-]+)
regex-flag-i = Case insensitive (?i)
regex-flag-m = Multi-line (?m)
regex-flag-s = Dot matches newline (?s)
regex-flag-x = Ignore whitespace (?x)
regex-flag-u = Ungreedy / swap greed (?U)
regex-no-lookaround = Powered by Rust regex (linear-time guaranteed; lookaround and backreferences are not supported).
regex-test-text = Test Text
regex-matches-count = { $count } matches
regex-preview = Highlighted Matches
regex-preview-truncated = Preview truncated to first 5,000 characters / 500 matches.
regex-col-index = #
regex-col-match = Match
regex-col-range = Span
regex-col-groups = Capture Groups
regex-replace-section = Replace
regex-replace-placeholder = Supports $1, $2, ${name}…
regex-replace-output = Replaced Output
regex-presets = Presets
regex-preset-email = Email Address
regex-preset-url = HTTP / HTTPS URL
regex-preset-ipv4 = IPv4 Address
regex-preset-iso-date = ISO Date (YYYY-MM-DD)
regex-preset-semver = Semantic Version
regex-preset-uuid = UUID
regex-preset-hex-color = HEX Color
regex-preset-cn-phone = Chinese Mobile Phone
regex-cheatsheet = Regex Syntax Quick Reference
regex-cheatsheet-classes = Classes: . any | \d digit | \w word | \s space | [a-z] set | [^0-9] negated
regex-cheatsheet-quantifiers = Quantifiers: * 0+ | + 1+ | ? 0/1 | {"{"}n,m{"}"} range | *? +? lazy | ^ $ \b anchors
regex-cheatsheet-groups = Groups: (abc) capture | (?P<name>abc) named | (?:abc) non-capturing | a|b alternation

# Text Utilities
textu-case-group = Case Conversion
textu-case-upper = UPPER
textu-case-lower = lower
textu-case-title = Title Case
textu-case-sentence = Sentence case
textu-case-camel = camelCase
textu-case-pascal = PascalCase
textu-case-snake = snake_case
textu-case-constant = CONSTANT_CASE
textu-case-kebab = kebab-case
textu-case-dot = dot.case
textu-line-group = Line Operations
textu-other-group = Other Transforms
textu-stats-group = Statistics
textu-apply-input = Use Output as Input
textu-sort-asc = Sort A → Z
textu-sort-desc = Sort Z → A
textu-sort-natural = Natural Sort
textu-reverse-lines = Reverse Lines
textu-dedup = Deduplicate
textu-remove-empty = Remove Empty
textu-trim-lines = Trim Lines
textu-shuffle = Shuffle
textu-line-numbers = Number Lines
textu-reverse-text = Reverse Text
textu-to-halfwidth = Fullwidth → Halfwidth
textu-to-fullwidth = Halfwidth → Fullwidth
textu-stat-chars = Characters
textu-stat-nonws = Non-whitespace
textu-stat-bytes = UTF-8 Bytes
textu-stat-words = Words
textu-stat-lines = Lines
textu-stat-paragraphs = Paragraphs
textu-stat-cjk = CJK Chars
textu-stat-read-time = Est. Read Time

# GZip
gzip-compress = Compress
gzip-decompress = Decompress
gzip-mode-tip = Compress: Text → Base64 GZip · Decompress: Base64 GZip → Text
gzip-level = Compression Level
gzip-ratio = Ratio: { $ratio }%
gzip-sizes = { $orig } → { $comp }

# String Escape
escape-action-escape = Escape
escape-action-unescape = Unescape
escape-style = Escape Style
escape-style-json = JSON String
escape-style-cjs = C / JavaScript
escape-style-unicode = Unicode (\uXXXX)
escape-style-sql = SQL Single Quotes

# SQL Formatter
sql-uppercase = Uppercase Keywords
sql-uppercase-desc = Convert SQL reserved keywords to UPPERCASE.
sql-lines-between = Blank Lines Between Queries

# Lorem Ipsum
lorem-unit = Unit
lorem-words = Words
lorem-sentences = Sentences
lorem-paragraphs = Paragraphs
lorem-count = Count
lorem-lang = Language
lorem-lang-latin = Latin
lorem-lang-chinese = Chinese
lorem-start-classic = Start with "Lorem ipsum…"

# Password Generator
pwd-length = Length
pwd-count = Count
pwd-chars = Character Sets
pwd-upper = A–Z
pwd-lower = a–z
pwd-digits = 0–9
pwd-symbols = Symbols
pwd-exclude-ambiguous = Exclude Ambiguous
pwd-exclude-ambiguous-desc = Omit visually similar characters (0, O, 1, l, I, |).
pwd-custom-symbols = Symbol Set
pwd-entropy = { $bits } bits entropy
pwd-weak = Weak
pwd-fair = Fair
pwd-good = Good
pwd-strong = Strong
pwd-very-strong = Very Strong

# Color Converter
color-picker-label = Pick Color
color-input-label = Color Input
color-input-placeholder = #4F46E5, rgb(79, 70, 229), hsl(243, 75%, 59%), or CSS name…
color-formats = Color Formats
color-contrast = WCAG Contrast
color-wcag-aa-large = AA Large
color-wcag-fail = Fail
color-on-white = On White (#FFFFFF)
color-on-black = On Black (#000000)
color-shades = Tints & Shades (click to select)

# Cron Parser
cron-expr = Cron Expression
cron-expr-placeholder = e.g. */15 * * * *
cron-with-seconds = Include Seconds Field (6-part)
cron-count = Upcoming Executions
cron-meaning = Human Summary
cron-next-runs = Next Scheduled Runs
cron-col-index = #
cron-col-time = Local Time
cron-col-relative = Relative
cron-col-weekday = Weekday
cron-field-second = Second
cron-field-minute = Minute
cron-field-hour = Hour
cron-field-dom = Day of Month
cron-field-month = Month
cron-field-dow = Day of Week
cron-token-any = Every value ({ $range })
cron-token-step = Every { $step } step(s) in { $range }
cron-token-stepped = Stepped range: { $value }
cron-token-list = Specific list: { $value }
cron-token-range = Inclusive range: { $value }
cron-token-exact = At { $value } (valid: { $range })
cron-fields = Field Breakdown
cron-col-field = Field
cron-col-expr = Token
cron-col-desc = Meaning
cron-cheatsheet = Syntax Quick Reference
cron-cheatsheet-body = * any value  |  , value list (1,3,5)  |  - range (1-5)  |  / step (*/15)  |  MON-FRI weekdays

# Text Diff
diff-old = Original Text
diff-new = Modified Text
diff-granularity = Granularity
diff-line = Line
diff-word = Word
diff-char = Character
diff-ignore-case = Ignore Case
diff-ignore-ws = Ignore Leading/Trailing Whitespace
diff-identical = Texts are identical.
diff-summary = +{ $added } / −{ $removed }

# List Compare
listcmp-list-a = List A
listcmp-list-b = List B
listcmp-ignore-case = Ignore Case
listcmp-trim = Trim Whitespace
listcmp-dedup = Deduplicate
listcmp-only-a = Only in A ({ $count })
listcmp-only-b = Only in B ({ $count })
listcmp-intersection = Intersection ({ $count })
listcmp-union = Union ({ $count })

# Markdown Preview
md-editor = Markdown Source
md-preview = Native Preview
md-empty = Start typing Markdown to see the live native preview.

# JSONPath
jpath-query = JSONPath Expression (RFC 9535)
jpath-query-placeholder = e.g. $.store.book[*].author
jpath-matches = { $count } matches
jpath-suggest-title = Paths in this document
jpath-suggest-empty = No matching paths. Enter valid JSON to see suggestions.
jpath-suggest-expand = Show array indices instead of [*]

# QR Code
qr-content = Content
qr-ec = Error Correction
qr-ec-l = Low (7%)
qr-ec-m = Medium (15%)
qr-ec-q = Quartile (25%)
qr-ec-h = High (30%)
qr-size = Output Size (px)
qr-margin = Quiet Zone (modules)
qr-save-png = Save PNG
qr-empty = Enter text above to generate a QR code.

# Base64 Image
b64img-tab-to-b64 = File → Base64
b64img-tab-to-img = Base64 → Image
b64img-pick-image = Choose Image File
b64img-data-uri = Include Data URI Prefix
b64img-data-uri-desc = Prepend data:image/...;base64, header.
b64img-drop-hint = Choose an image file or drag and drop one onto the window.
b64img-no-preview = Preview supports PNG and JPEG. You can still inspect metadata and save the decoded file.
b64img-save-image = Save Image

# JSON <-> TOML
json-toml-j2t = JSON → TOML
json-toml-t2j = TOML → JSON

# CSV <-> JSON
csv-c2j = CSV → JSON
csv-j2c = JSON → CSV
csv-delimiter = Delimiter
csv-delim-comma = Comma (,)
csv-delim-semicolon = Semicolon (;)
csv-delim-tab = Tab (\t)
csv-delim-pipe = Pipe (|)
csv-header = First Row Header
csv-header-desc = Use the first CSV row as JSON object keys.
csv-infer = Infer Types
csv-infer-desc = Parse numbers, booleans, and null instead of keeping all values as strings.
csv-view-text = Text
csv-view-table = Table Preview
csv-table-empty = Enter valid CSV or JSON to preview the table.
csv-table-truncated = Showing the first { $rows } rows × { $cols } columns.

# IP / CIDR Calculator
ipcidr-input = IP / CIDR Input
ipcidr-input-placeholder = e.g. 192.168.10.42/24, 10.0.0.1 255.255.0.0, or 2001:db8::/64
ipcidr-overview = Subnet Details
ipcidr-canonical = Canonical CIDR
ipcidr-network = Network Address
ipcidr-broadcast = Broadcast Address
ipcidr-usable-range = Usable Host Range
ipcidr-netmask = Subnet Mask
ipcidr-wildcard = Wildcard Mask
ipcidr-total = Total Addresses
ipcidr-usable = Usable Hosts
ipcidr-integer = Integer Value
ipcidr-binary-ip = Binary IP
ipcidr-binary-mask = Binary Mask
ipcidr-class-loopback = Loopback
ipcidr-class-private = Private
ipcidr-class-link-local = Link-Local
ipcidr-class-cgnat = CGNAT (RFC 6598)
ipcidr-class-doc = Documentation
ipcidr-class-multicast = Multicast
ipcidr-class-broadcast = Broadcast
ipcidr-class-unspecified = Unspecified
ipcidr-class-ula = Unique Local (ULA)
ipcidr-class-public = Public
ipcidr-contains-section = IP Containment Check
ipcidr-contains-placeholder = Enter an IP address to test membership in this subnet…
ipcidr-contains-yes = Inside Subnet
ipcidr-contains-no = Outside Subnet
ipcidr-split-section = Subnet Split
ipcidr-split-prefix = Target Prefix
ipcidr-split-summary = { $total } subnets (showing { $shown })
ipcidr-col-cidr = Subnet CIDR
ipcidr-col-range = Usable Range
ipcidr-col-broadcast = Broadcast

# Chmod Calculator
chmod-input = Mode Input
chmod-input-placeholder = e.g. 755, 0644, rwxr-xr-x, or -rw-r--r--
chmod-filename = Target Path
chmod-filename-placeholder = script.sh
chmod-matrix = Permission Matrix
chmod-col-scope = Scope
chmod-read = Read (4)
chmod-write = Write (2)
chmod-exec = Execute (1)
chmod-owner = Owner (u)
chmod-group = Group (g)
chmod-other = Other (o)
chmod-special = Special Bits
chmod-setuid = SetUID (4000)
chmod-setgid = SetGID (2000)
chmod-sticky = Sticky Bit (1000)
chmod-presets = Common Presets
chmod-results = Computed Modes
chmod-octal = Octal
chmod-octal-padded = 4-Digit Octal
chmod-symbolic = Symbolic (ls -l)
chmod-clause = Symbolic Clause
chmod-cmd = Shell Command

# X.509 Certificate Inspector
cert-input = PEM Certificate
cert-select = Certificate #{ $index } of { $total }
cert-open-file = Open Certificate File
cert-status-valid = Valid ({ $days }d left)
cert-status-expired = Expired ({ $days }d ago)
cert-status-not-yet = Not yet valid (in { $days }d)
cert-summary = Certificate Summary
cert-version = Version
cert-serial = Serial Number
cert-sig-alg = Signature Algorithm
cert-subject = Subject
cert-issuer = Issuer
cert-not-before = Valid From
cert-not-after = Valid Until
cert-pubkey = Public Key
cert-ca = Basic Constraints
cert-ca-yes = CA Certificate
cert-ca-no = End-Entity (Not CA)
cert-san = Subject Alternative Names
cert-key-usage = Key Usage
cert-eku = Extended Key Usage
cert-fingerprints = Fingerprints
cert-empty = Paste a PEM certificate or drop a .pem / .crt / .der file to inspect it.

# JSON -> Code Types
jcode-lang = Language
jcode-root = Root Type Name
jcode-all-opt = All Optional
jcode-all-opt-desc = Mark every generated field as optional / nullable.

# Color Blindness Simulator
cb-kind = Vision Deficiency
cb-kind-protanopia = Protanopia (Red-Blind)
cb-kind-protanomaly = Protanomaly (Red-Weak)
cb-kind-deuteranopia = Deuteranopia (Green-Blind)
cb-kind-deuteranomaly = Deuteranomaly (Green-Weak)
cb-kind-tritanopia = Tritanopia (Blue-Blind)
cb-kind-tritanomaly = Tritanomaly (Blue-Weak)
cb-kind-achromatopsia = Achromatopsia (Monochrome)
cb-open-png = Open PNG
cb-reset-chart = Test Chart
cb-save-png = Save Simulated PNG
cb-original = Original
cb-simulated = Simulated
cb-palette-section = Single Color Simulation
cb-palette-input = Test Color
cb-palette-orig = Original HEX
cb-palette-sim = Simulated HEX

# Query to JSON
queryjson-mode-auto = Auto
queryjson-mode-url = Full URL
queryjson-mode-raw = Query String

# QR Template Studio
qrt-templates = Template library
qrt-templates-empty = No templates yet. Name the current text at the bottom of step 2 to save it as a template.
qrt-template-save-caption = Save as template
qrt-template-name-placeholder = New template name
qrt-template-save = Save template
qrt-template-delete = Delete
qrt-template-delete-row = Delete this template
qrt-template-saved = Template saved
qrt-template-deleted = Template deleted
qrt-template-select-placeholder = Search or select a template
qrt-content = Template text
qrt-content-hint = Use {"{"}{"{"}field{"}"}{"}"} placeholders, then fill in the values below.
qrt-fields = Field values
qrt-field-placeholder = Value
qrt-settings = Generation options
qrt-preview = QR preview
qrt-pending = Pending generation
qrt-generated = QR code generated
qrt-preview-content = Encoded content
qrt-copy-content = Copy
qrt-history-hint = Recorded on generate · keeps the latest { $max }
qrt-history-clear = Clear history
qrt-history-cleared = History cleared
qrt-history = Generation history
qrt-history-plain = Plain text
qrt-history-empty = No history yet. Press "Generate QR code" to add a record.
qrt-history-delete-row = Delete this record
qrt-history-deleted = History record deleted
qrt-decode-title = Decode screenshot
qrt-decode-hint = Take a screenshot with your system tool, then paste it or open an image to read its QR content.
qrt-decode-clipboard = Paste from clipboard
qrt-decode-clipboard-empty = No image found on the clipboard. Take a screenshot first.
qrt-decode-open = Open image
qrt-decode-none = No QR code detected in the image.
qrt-decode-applied = Content applied to editor
qrt-decode-copy = Copy decoded text
qrt-decode-new-tab = Open decoded text in a new tab
qrt-step-template = Choose a template
qrt-step-content = Fill in content
qrt-step-options = Options and generate
qrt-step-decode = Decode screenshot
qrt-generate = Generate QR code
qrt-template-count = { $count } saved · search by name
