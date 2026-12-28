# Check every download against the version in the page metadata.
set -eu
page="$SITE/index.html"
version=$(sed -n 's/.*"softwareVersion": "\([0-9.]*\)".*/\1/p' "$page")
test -n "$version"
base="https://github.com/BatchRouter/KeyWiz/releases/download/v$version"
for file in \
    KeyWiz-Setup.ewz \
    KeyWiz-windows-x64.zip \
    KeyWiz-windows-arm64.zip \
    keywiz-windows-x64-setup.exe \
    keywiz-windows-arm64-setup.exe \
    keywiz-linux-x64.deb \
    keywiz-linux-x64.rpm \
    keywiz-linux-x64.AppImage \
    KeyWiz-linux-x64.tar.gz \
    install.sh \
    install.ps1 \
    SHA256SUMS
do
    grep -Fq "$base/$file" "$page" || { echo "Missing download for $file at v$version" >&2; exit 1; }
done
