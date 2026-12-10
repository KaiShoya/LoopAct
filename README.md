# LoopAct

[日本語](README.ja.md)

LoopAct repeats mouse clicks or key presses at an interval you choose. Press F6 to start or stop while using another app. You can change the shortcut in LoopAct.

## Get LoopAct

LoopAct targets **macOS 26 or later on Apple Silicon** and **Windows 11 on x64**.

The v0.1.0 installers are built and awaiting hands-on testing. You can [build and run LoopAct from source](#run-from-source) now. After publication, the installers will be available on [GitHub Releases](https://github.com/KaiShoya/LoopAct/releases).

- **macOS:** Open the `.dmg` and copy LoopAct to Applications. macOS may block the first launch because the app is not notarized. [Apple’s guide to opening apps](https://support.apple.com/102445)
- **Windows:** Run the `-setup.exe` installer. The unsigned build may show a SmartScreen warning or be blocked by Smart App Control. The installer is in Japanese. You can switch the app to English after launch. [Microsoft’s Smart App Control FAQ](https://support.microsoft.com/en-gb/windows/security/threat-malware-protection/smart-app-control-frequently-asked-questions)

Installation and basic operation still need hands-on testing on both platforms. Updates from v0.1.0 will be tested with a later release. [Verification record](docs/06_execution/verification.md)

## Repeat a click or key press

1. On macOS, grant LoopAct Accessibility permission. Use **Open System Settings** in the app, then enable LoopAct under **Privacy & Security → Accessibility**. [Apple’s Accessibility permission guide](https://support.apple.com/guide/mac-help/mh43185/mac)
2. Choose **Click** or **Key press**. For clicks, choose left, right or middle, single or double, and either the current cursor position or a fixed point on screen. For key presses, record a key with any modifiers you want to send.
3. Set the interval and choose when to stop. For a first test, try **500 ms** and a count of **3**. You can also stop after a set time or keep repeating until you stop it yourself.
4. Bring the target app to the front, move the cursor if needed, and press **F6**. While LoopAct is running, press **F6** again or choose **Stop** in LoopAct or its tray menu. Check the status before pressing F6 if you set a count or time limit. Once LoopAct stops, F6 starts a new run.

In fixed position mode, use **Pick on screen** and click the point you want. Press Esc or right-click to cancel. The picker closes after about 30 seconds.

Closing the settings window leaves LoopAct running in the macOS menu bar or Windows system tray. Choose **Open settings** to reopen the window or **Quit LoopAct** to exit.

## Save a setup or change the language

Use **Save current settings** to name a preset. Apply it from the list when you want to reuse it. You can also rename or delete it there.

Open the **…** menu in the top right and choose **App settings**. Use **Start/stop hotkey** to change F6. LoopAct pauses the shortcut while you record a key. If the new shortcut cannot be registered, LoopAct keeps the previous setting.

Under **Language**, choose **System default**, **日本語** or **English**. System default uses Japanese when your OS language is Japanese and English otherwise. The installed version is shown at the bottom of App settings.

## Limits

- LoopAct repeats one action at a time. The minimum interval is **10 ms**. At short intervals, the receiving app may interpret single clicks as double-clicks.
- Input goes to the foreground app. On Windows, LoopAct may be unable to send input to apps running as administrator.

## Local data and updates

Repeat settings, shortcuts, presets and language preferences stay on your device. LoopAct does not log or transmit the clicks and keys it sends. [Settings file location](docs/03_spec/settings.md#保存先)

LoopAct contacts GitHub to check for updates after startup. You can also choose **Check for updates** from the **…** menu or the tray menu. LoopAct installs an update when you choose **Update and restart**.

## Run from source

Install the Node.js version pinned in [`.node-version`](.node-version), Rust stable and the tools for your OS. [Tauri development prerequisites](https://v2.tauri.app/start/prerequisites/)

Run these commands from the repository root.

```sh
npm ci
npm run desktop:dev
```

On macOS, if you prefer to launch and grant Accessibility permission to a `.app` bundle, run `npm run desktop:build` and open `src-tauri/target/release/bundle/macos/LoopAct.app`. On Windows, run `npm run desktop:build:windows` to build a local installer.

Run the frontend and Rust tests with these commands.

```sh
npm test
cargo test --manifest-path src-tauri/Cargo.toml
```

The app uses Tauri and Rust for desktop integration, and React and TypeScript for the interface. The project documentation is mainly in Japanese. [Project docs](docs/README.md) · [Release guide](docs/06_execution/releases.md) · [Report an issue](https://github.com/KaiShoya/LoopAct/issues)

## License

[MIT](LICENSE)
