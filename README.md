New idea:
- don't use Tauri
- use Electron to build an desktop app, based on js. It doesn't actually run anything, just generates a json file
- build a CLI using rust (clap crate) to run that json file, and allow embedded js via BoaJS
