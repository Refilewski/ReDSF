#!/bin/zsh
# Makes ReDSF.app for this Mac and puts it into /Applications: ./app.sh [FOLDER]
# Needs: brew install rust shaderc spirv-cross sdl3. For the user's own Macs only, see LICENSE.md. Nothing of the game goes into it.
# Settings, keys and logs of the application: ~/Library/Application Support/ReDSF (data::own); those beside target/release/ReDSF are copied there once.
set -e
cd "${0:A:h}"; to=${1:-/Applications}/ReDSF.app; id=org.redsf.engine; version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1); sdl=$(brew --prefix sdl3); least=$(vtool -show-build $sdl/lib/libSDL3.0.dylib | awk '/minos/ {print $2; exit}')
if [[ -e $to && $(defaults read "$to/Contents/Info" CFBundleIdentifier 2>/dev/null) != $id ]]; then echo "$to is something else, nothing was done"; exit 1; fi
if pgrep -qf "$to/Contents/MacOS/ReDSF"; then echo "ReDSF is running: close it first"; exit 1; fi
cargo build --release --locked

work=$(mktemp -d); trap 'rm -rf "$work"' EXIT; app=$work/ReDSF.app; mkdir -p $app/Contents/{MacOS,Resources,Frameworks} $work/ReDSF.iconset
cp target/release/ReDSF $app/Contents/MacOS/; cp -L $sdl/lib/libSDL3.0.dylib $app/Contents/Frameworks/; chmod u+w $app/Contents/Frameworks/*; install_name_tool -id @rpath/libSDL3.0.dylib $app/Contents/Frameworks/libSDL3.0.dylib 2>/dev/null
cp ../LICENSE.md $app/Contents/Resources/; cp $sdl/LICENSE.txt $app/Contents/Resources/SDL3-LICENSE.txt
swift icon.swift ../../docs/icon.png $work/ReDSF.iconset; iconutil -c icns $work/ReDSF.iconset -o $app/Contents/Resources/ReDSF.icns
cat > $app/Contents/Info.plist <<X
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>ReDSF</string>
<key>CFBundleIdentifier</key><string>$id</string>
<key>CFBundleName</key><string>ReDSF</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleIconFile</key><string>ReDSF</string>
<key>CFBundleShortVersionString</key><string>${version%%-*}</string>
<key>CFBundleVersion</key><string>${version%%-*}</string>
<key>LSMinimumSystemVersion</key><string>$least</string>
<key>LSApplicationCategoryType</key><string>public.app-category.racing-games</string>
<key>LSSupportsGameMode</key><true/>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
X
plutil -lint -s $app/Contents/Info.plist
codesign -f -s - $app/Contents/Frameworks/libSDL3.0.dylib; codesign -f -s - $app; codesign --verify --strict $app

home="$HOME/Library/Application Support/ReDSF"; mkdir -p "$home"
for f in game-folder graphics keys window sound controls wheel; do if [[ -f target/release/$f.txt && ! -e "$home/$f.txt" ]]; then cp target/release/$f.txt "$home/"; fi; done
[[ -e $to ]] && rm -r "$to"; ditto $app "$to"; touch "$to"; echo "$to, $(du -sh "$to" | cut -f1)"
