#!/bin/bash
# Build APK Oasis tanpa Gradle: aapt2 + javac + d8 + zipalign + apksigner.
# Toolchain pinjam dari Caravan (JDK + SDK lokal workspace).
set -e
cd "$(dirname "$0")"
TOOLS="$HOME/workspace/caravan/android/tools"
export JAVA_HOME="$TOOLS/jdk"
export PATH="$JAVA_HOME/bin:$PATH"
BT=$(ls -d "$TOOLS"/sdk/build-tools/*/ | head -1)
ANDROID_JAR="$TOOLS/sdk/platforms/android-34/android.jar"
mkdir -p build/classes build/dex dist
"$BT/aapt2" compile --dir res -o build/res.zip
"$BT/aapt2" link -o build/unsigned.apk -I "$ANDROID_JAR" \
  --manifest AndroidManifest.xml build/res.zip --java build/gen
find src build/gen -name "*.java" > build/sources.txt
"$JAVA_HOME/bin/javac" -encoding UTF-8 -source 8 -target 8 -classpath "$ANDROID_JAR" \
  -d build/classes @build/sources.txt
"$BT/d8" --lib "$ANDROID_JAR" --min-api 26 --output build/dex \
  $(find build/classes -name "*.class")
cp build/unsigned.apk build/with-dex.apk
cd build/dex && zip -q ../with-dex.apk classes.dex && cd ../..
"$BT/zipalign" -f 4 build/with-dex.apk build/aligned.apk
if [ ! -f oasis.keystore ]; then
  "$JAVA_HOME/bin/keytool" -genkeypair -keystore oasis.keystore -alias oasis \
    -keyalg RSA -keysize 2048 -validity 10000 \
    -storepass oasis-bywan -keypass oasis-bywan \
    -dname "CN=Oasis, O=Bywan, C=ID"
fi
"$BT/apksigner" sign --ks oasis.keystore --ks-pass pass:oasis-bywan \
  --key-pass pass:oasis-bywan --out dist/Oasis.apk build/aligned.apk
"$BT/apksigner" verify --print-certs dist/Oasis.apk | head -3
ls -l dist/Oasis.apk
sha256sum dist/Oasis.apk
