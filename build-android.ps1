param([string]$Scratch = "C:\tmp\lumoz-$PID")
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
Set-Location $PSScriptRoot
$work = Join-Path $Scratch ("apk-" + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path "$work/classes","$work/dex","$work/gen","release" -Force | Out-Null
$env:TMP=$env:TEMP=$work
$bt = "$env:ANDROID_HOME/build-tools/36.0.0"
$jar = "$env:ANDROID_HOME/platforms/android-36/android.jar"
& "$bt/aapt2.exe" compile --dir android/res -o "$work/res.zip"
& "$bt/aapt2.exe" link -I $jar --manifest android/AndroidManifest.xml --java "$work/gen" -o "$work/raw.apk" "$work/res.zip"
$address = ''
if (Test-Path -LiteralPath 'devices.properties') {
    $properties = Get-Content -Raw -LiteralPath 'devices.properties' | ConvertFrom-StringData
    $address = ([string]$properties.LOTUS_ADDRESS).Trim().ToUpperInvariant()
}
if ($address -and $address -notmatch '^(?:[0-9A-F]{2}:){5}[0-9A-F]{2}$') {
    throw 'Expected LOTUS_ADDRESS in XX:XX:XX:XX:XX:XX format'
}
Set-Content -LiteralPath "$work/gen/DeviceConfig.java" -Encoding ascii -Value (
    'package local.lumoz; final class DeviceConfig { static final String ADDRESS = "' + $address + '"; }'
)
$sources = (Get-ChildItem android/src,"$work/gen" -Recurse -Filter *.java).FullName
javac -encoding UTF-8 --release 11 -classpath "$jar" -d "$work/classes" $sources
jar cf "$work/classes.jar" -C "$work/classes" .
& "$bt/d8.bat" --min-api 31 --lib $jar --output "$work/dex" "$work/classes.jar"
jar uf "$work/raw.apk" -C "$work/dex" classes.dex
& "$bt/zipalign.exe" -f 4 "$work/raw.apk" "$work/aligned.apk"
& "$bt/apksigner.bat" sign --ks "$HOME/.android/debug.keystore" --ks-pass pass:android --out release/Lumoz.apk "$work/aligned.apk"
& "$bt/apksigner.bat" verify release/Lumoz.apk
Get-Item release/Lumoz.apk | Select-Object Name,Length
