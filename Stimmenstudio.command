#!/bin/zsh
set -eu
cd -- "${0:A:h}"
app="$PWD/target/Leonies Stimmenstudio.app"
exe="$app/Contents/MacOS/Studio"
if [[ ! -x "$exe" || tools/Studio.swift -nt "$exe" || src/voice.rs -nt "$exe" || "$0" -nt "$exe" ]]; then
    mkdir -p "$app/Contents/"{MacOS,Resources}
    /usr/bin/awk -F'"' '/^    [A-Za-z]+, Leonie, "/ { gsub(/^ +|,.*$/, "", $1); print $1 "\t" $2 }' src/voice.rs > "$app/Contents/Resources/lines.tsv"
    test -s "$app/Contents/Resources/lines.tsv"
    cat > "$app/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>CFBundleName</key><string>Leonies Stimmenstudio</string>
<key>CFBundleIdentifier</key><string>local.leonie.stimmenstudio</string>
<key>CFBundleExecutable</key><string>Studio</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleVersion</key><string>1</string>
<key>NSMicrophoneUsageDescription</key><string>Deine Aufnahme wird nur auf diesem Mac für das Spiel Leonie und Ina verwendet.</string>
</dict></plist>
PLIST
    /usr/bin/swiftc -swift-version 5 tools/Studio.swift -o "$exe"
    /usr/bin/codesign --force --sign - "$app"
fi
if [[ "${1:-}" == "--build" ]]; then exit 0; fi
/usr/bin/open "$app"
