param([string]$Scratch = "C:\tmp\lumoz-$PID")
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
Set-Location $PSScriptRoot
New-Item -ItemType Directory -Force -Path "$Scratch/tests" | Out-Null
$env:TMP=$env:TEMP=$Scratch
$env:CARGO_INCREMENTAL='0'
$env:CARGO_TARGET_DIR="$Scratch/target"
java "-Djava.awt.headless=true" design/Glass.java
javac -encoding UTF-8 -d "$Scratch/tests" android/src/Packet.java tests/Trace.java
java -cp "$Scratch/tests" local.lumoz.Trace
cargo test --locked --release
cargo build --locked --release
Copy-Item "$Scratch/target/release/lumoz.exe" release/Lumoz.exe -Force
& ./build-android.ps1 -Scratch $Scratch
