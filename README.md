# Lumoz

Two desk lights in one small Windows widget. The top row controls a Lotus ELK-BULB2 64
over Bluetooth LE. The bottom row controls a USB SkyDIMO SK0134 through SkyDIMO Core.
An Android home screen widget controls the Lotus strip from your phone.

<img src="docs/lumoz.png" width="360" alt="Lumoz with power and brightness controls for both lights"> <img src="docs/quick-colors.png" width="360" alt="SkyDIMO quick colors in place of its brightness presets">

## Configure your lights

This project targets the hardware above. Before [building](#build-both-clients), run the following once.

```powershell
Copy-Item devices.example.properties devices.properties
```

Edit `devices.properties` in the project root. Leave unused devices blank.

- Set `LOTUS_ADDRESS` to the Bluetooth address shown by a BLE scanner for your controller. Use six colon-separated hexadecimal pairs.
- Set `SKYDIMO_SERIAL` to the device serial. You can find it at the end of the `Skydimo-Skydimo_SK0134-<serial>.json` filename in `%APPDATA%\com.skydimo.desktop\devices`.

Rebuild after changing these values. Git ignores the local file. Keep your builds private since the EXE embeds both identifiers and the APK embeds the Bluetooth address.

## Android

Open Lumoz and allow Nearby devices. Choose a style under Widget style.
All Lumoz widgets on this phone use the selected style.
Tap Add to Home screen if the widget is missing. The default size is 4 by 2.
On an existing 4 by 3 widget, drag the lower resize handle up one row to reclaim space.
Tap a free part of the panel to reopen the app. Use its sliders for exact brightness or warmth.
The app shows local settings, with initial values of 100% and 75%.

## Windows

Open release/Lumoz.exe after building.
The upper row controls Lotus, the lower one SkyDIMO. Both have On, Off and five brightness presets.
Click the symbol beside SkyDIMO to replace its brightness presets with 11 quick colors.
Choose a swatch to apply SingleColor. The plus button opens the full Windows color picker.
Press Escape or click the symbol again to return to brightness without sending a command.
Right-click and open Color button to choose Dot, Swatches, Spectrum or Chevron.
Dot shows the saved SingleColor setting.
Brightness and power leave the selected effect intact.
Button fills are fixed. A brief green outline confirms a successful command.
All four desktop finishes use the same positions.
Right-click the widget or press 1 through 4 to change style.
Drag the outer edge to move it. Use Tab or the arrow keys to select a button, then Space or Enter.
Right-click the widget or its notification area icon for **All lights on** and **All lights off**.
The two commands run independently for Lotus and SkyDIMO.
Lumoz has a system tray icon while the widget is visible or hidden.
Escape, closing the widget and minimizing hide it in the system tray.
Click the tray icon or launch Lumoz again to show it. Choose **Exit** to stop Lumoz.

**Start with Windows** is off by default. Enable it from either menu to start in the
tray at sign-in for the current Windows user. It registers this copy of Lumoz with
the `--tray` argument. Turn it off before moving the executable.
Starting Lumoz does not send any lighting commands.
The window saves its position and style in %LOCALAPPDATA%/Lumoz/widget.txt.
The glass effect uses translucent artwork and highlights. No wallpaper access or live blur.

### Automation

Run the executable with one command to send it without opening a window.

```powershell
.\release\Lumoz.exe on
.\release\Lumoz.exe off
.\release\Lumoz.exe brightness 60
.\release\Lumoz.exe warmth 75
.\release\Lumoz.exe probe
.\release\Lumoz.exe sky on
.\release\Lumoz.exe sky off
.\release\Lumoz.exe sky brightness 60
.\release\Lumoz.exe sky color FF1A1A
.\release\Lumoz.exe sky probe
```

Brightness accepts 1 to 100. Warmth accepts 0 to 100, from cool to warm.
SkyDIMO colors use six hexadecimal RGB digits. Commands without a device name still control Lotus.
Exit codes are 0 for success, 1 for communication errors and 2 for invalid input.
Probe checks availability without sending a lighting command.
To wait only for Lumoz in PowerShell, use the process handle. Waiting for the whole process tree
also waits for SkyDIMO Core if Lumoz started it.

```powershell
$p = Start-Process .\release\Lumoz.exe -ArgumentList 'sky brightness 75' -PassThru
$p.WaitForExit()
$p.ExitCode
```

## Connection

Close Lotus LampX before using Lumoz. The strip handles one connection at a time.
If needed, wait a few seconds before switching devices.
The controller acknowledges a GATT write. It does not report a reliable live brightness or power state.
The power buttons always send an explicit On or Off command.
Both clients write to FFF3 on FFF0. Tests use command bytes observed on this controller in Lotus LampX 5.23.02.

The SK0134 tested here exposes a [CH340 USB serial controller](https://skydimo.com/en/faq). SkyDIMO Core lists only the serial controller for this strip. Direct Bluetooth control from Android is unverified, so the Android widget controls Lotus only.

Tested with SkyDIMO 3.0.2 installed in `C:\Program Files\Skydimo`.
The first SkyDIMO command reuses Core or launches it in Simple mode in the background.
Lumoz locates its local [WebSocket API](https://developer.skydimo.com/docs/api/websocket-overview)
by the process owning the control socket. It matches the device by serial number, targets out1
and checks [effect commands](https://developer.skydimo.com/docs/api/commands/effects) against the returned state.
The vendor software handles USB and its own preferences. Lumoz does not edit its settings files.

## Build both clients

Use PowerShell 7 on Windows, Rust MSVC, the Windows SDK (rc.exe), JDK 17, Android SDK 36 with build tools 36.0.0,
ANDROID_HOME and an existing Android debug keystore at %USERPROFILE%/.android/debug.keystore.
Close the running Windows widget before rebuilding.

```powershell
./build.ps1
```

The script generates artwork with design/Glass.java, tests both packet encoders,
checks Windows button geometry and emits the preview, EXE and debug-key-signed APK in release/.
Generated Windows pixel data in art/ must be regenerated with the Java tool before a standalone cargo build.
The APK targets Android 12 and newer. Use the same keystore for updates.
