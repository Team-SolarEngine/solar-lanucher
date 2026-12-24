# Solar Launcher Changelog

## 0.8.11 **[ IN DEVELOPMENT ]**

### Added
- Better terminal logging with better snackbar calling.

### Fixed
- New line terminal bug in unix
- Flatpak's deeplink and opening a game/mod issue. [Documented right here](https://github.com/Team-SolarEngine/solar-lanucher/wiki/Flatpak).

### Misc
- Change License to GNU GPL 3.0
- **Localization**
  - Updated Indonesian

## 0.8.10

### Added
- In-app terminal instead of using the system's terminal.
- A start/stop like Steam for instances.

### Misc
- Opens explorer if Execute Command is empty.
- A more verbose error if 3 fields are empty in Local.svelte

## 0.8.9

### Added
- Improved system control bar with shortcuts

### Misc
- Added version to Version.svelte despite being ratelimited.
- **Localization**
  - Updated Indonesian
  - Updated Turkish
  - Updated lolcat
  - Updated Malay
  - Updated Belgium

## 0.8.8

### Added
- Custom system window control buttons.
- Switch the buttons up/down in OrganizeInstnaces to Drag and Drop

### Fixed
- Adding a new instnace doesn't show up in OrganizeInstances
  - This also fixes Edit and Delete.

### Misc
- It's now called `Solar Launcher` instead of `solarlauncher`.
- Default window is set to 1280x720
- Minimum size is set to 800x600

## 0.8.7

### Added
- Sounds for clicking and using keyboard.
- Drag and drop opens a new instnace
- Updated Indonesia translation (Thanks; MTGM!)
- Done and fail chime for downloading

### Fixed
- Newly organized instance correctly opens the right main content.
- Flatpak's file system not working correctly

### Misc
- Most components now use `getContext` and `setContext` for contributors.

## 0.8.6

### Added
- Organizing instances
- Searching instances
- Updated Turkey, Belgium, Indonesia translation (Thanks; BaranMuzu, VideoBot, MTGM!)
- Better error system
- Italian translation (by Sely)
- Able to disable sounds from settings

### Fixed
- Erroring on Downloading shows you a notification

## 0.8.5

### Added
- Remade all splash text
- Added a little secret to splash text
- Made explorer better for new users!
- Button to open documentation, or discord server

### Fixed
- Broken rate-limited text
- Unorganized settings menu
- Splash text will now align properly

## 0.8.4

### Fixed
- Fixed Belgium translation
- Fixed `currentLanguage` set to `en` if not found.

## 0.8.3

### Fixed
- Fixed the first time setup
- Fix the GameBanana deeplink not finding instances
- Fixed the sidebar not refreshing after a new instance is added
- Fix deleting a instance shortcut

## 0.8.2

### Fixed
- Returns a error [from the start](https://music.apple.com/my/song/from-the-start/1682357121) at a start of a GB/GH download if you don't have 7z and you're downloading not a .zip file.
- **[ UNIX ]** Opens only one terminal instead of looping until all terminal is opened.

### Misc
- Cleaned up 50%(?) of the code.
- Removed useless imports

## 0.8.1

### Added
- Indonesia translation (by [MTGM](https://github.com/sirthegamercoder))

### Fixed
- Wrong url to download 7z from GitHub raw binary

## 0.8.0

### Added
- First time setup
- `7z` for uncompressing. Uses `zip` crate for fallback if not found.
- Localization for 5 languages! (You can contribute to add your langauge. Wink wink.)
  - English (by [Daveberry](https://codedave.pages.dev/))
  - Malay (by [Daveberry](https://codedave.pages.dev/))
  - Belgium (by [VideoBot](https://video-bot.netlify.app/))
  - Turkie (by [VideoBot](https://video-bot.netlify.app/))
  - lolcat (by [CharGoldenYT](https://github.com/chargoldenyt))

### Fixed
- Explorer not hiding after saving

## 0.7.2

### Fixed
- **[ WINDOWS ]** Fixed opening folder
- Fixed "Open Editor" in all platforms
- Classes overlap for `CardApp.svelte` and `MainContent.svelte`
- Fix download modal not closing after error

### Removed
- Removed `codeEditor` default value
- Webview popup for right clicking the `+` button

## 0.7.1

### Added
- Click-to-preview description

### Fixed
- Cleaner overflow word wrapping in description
- Cleaner description rendering (tranctuate, HTML rendering)
- Scrolling in main content
- `CardApp.svelte` in `GameBananaMod.svelte`, `DragAndDrop.svelte`, and `SectionsDisplay.svelte` no longer has a button to start
- Added `max-width` of 600px to `DragAndDrop.svelte`
- Deleting shortcut and/or instance at the dropdown works as expected.
- **[ LINUX ]** Running apps (explorer, editor, etc...) shouldn't freeze the app
- **[ WINDOWS ]** Mods with special characters gets filtered for folder name

## 0.7.0

### Added
- Animations transitions between pages.
- Added refresh to mods section.
- Dedicated dialog for Mods, Addons, and Content.
- Warning label if the mod is uncompatible for FNF from GameBanana.
- Switched the overflow menu for Settings and GitHub to just buttons.
  - This fixes the issue with macOS.
- Added a editor shortcut if you're a FNF modder.
- Option to delete a shortcut, or the shortcut and instance together.
- Ability to transfer a mod to another instance.

### Fixed
- Favourite Path uses a Button to fill the input field.

### Misc
- Flexible `toggle_mod` for other future added engines.
- Added error return if anything goes wrong.
- Added OS detection.
- Code cleanup

## 0.6.0

### Added
- Sidebar collapsing
  - PSA: please for the love of god don't make a issue that the text on the sidebar fucks up. I KNOW IT DOES.
- Favourite path saving
  - Saves the favourite path for each instance so it can be restored on the component being mounted.
- Splash text just like minecraft!
- A 10% chance of having a funny misspelled word in the empty main content.
- Extra repositories for installing your preferred engine.
- If your description it will be displayed as HTML in a card below the mods section.
  - This only works IF README.md and Changelog.md doesn't exist in that working directory

## Misc
- Combine `imagesrc.ts` with `sys.ts`
- A dedicated website for Solar Launcher; https://team-solarengine.github.io/solar-lanucher/
  - self promo teehee https://github.com/daveberrys/READMEtoWebsite

## 0.5.1

### Added
- System notification when a download finishes.
- Instance selection for GameBanana mods.
  - Pick which instance's mods folder the mod gets downloaded into.
- Folder/file explorer when adding or editing an instance.

### Fixed
- Mods section overflowing.
- Linux launches failing when the executable lacked permissions.
- Engine folder conflicts when downloading.
  - Folders are now date-stamped to avoid clashing with existing ones.
- GameBanana and drag-and-drop not showing newly added instances.

### Removed
- Native file explorer opening when Engine Downloads or Gamebanana are done.

## 0.5.0

### Added
- Native folder/file selection for GameBanana and GitHub.
- Mod sections in the main content.
  - Supports multiple engines by detecting `pack.json`.
  - Toggle mods on and off with a checkbox.
  - Move mods to `disabled-mods` when toggled off.
- Drag-and-drop feature to copy mods into your instances.
  - Shows an overlay while dragging.
  - Lets you pick a custom folder or one of your instances.
- Compact mode for the sidebar.

### Changed
- Full start extras in the main content.
- Cleaner implementation for README and Changelog rendering.

### Fixed
- TS errors and unneeded imports.

## 0.4.1

### Fixed
- Windows' path issue with backslashes and forwardslashes.

## 0.4.0

### Added
- Icons and GameBanana in the PromptForNew popup.
- Deeplinks with `solar-launch://` protocol support.
  - Usage; `solar-launch://gb-mods/{gamebanana-mod-id}`
- Automatically downloading in the app and putting it in your preferred folder.
- Use snackbars for error messages.

### Changed
- Rendering w/o banner in the Main content would center the thing you'd see to launch the game.
  - With README.md and Changelog.md alongside, the content is rendered but not being centered y-axis.

## 0.3.0

### Added
- A way to download engines!
  - Currently supports;
    - Solar Engine
    - Codename Engine
    - Psych Engine
    - Funkin
- Option to use `Local` for putting in your FNF instance, or `Download` to download FNF Engines.
- Added a GitHub Token option.

## 0.2.2

### Fixed
- Sidebar being all janky and not wanting to scroll at the bottom.

## 0.2.1

### Fixed
- Default pet icon now uses `images/sussy.png` when no icon URL is provided
- Windows's `C:\` path in case of future breaks
- Made README.md and Changelog.md scrollable.

### Misc
- Changed Version.svelte's `else` to something sensible.

## 0.2.0

### Added
- Local icon, banner and pet via path instead of using URLs
- Unix `Open in Terminal` now actually functions with specific supported terminal

### Fixes
- README.md and Changelog.md is now dependent. When one is missing and the other is present, only the present one is rendered.

## 0.1.1

### Added
- Version checker to check your version against the latest tag release.

### Fixed
- Last child of CardApp menu goes up instead of down
- Fix z-index StartExtra goes below CardApp

## 0.1.0
Initial release

---

For **developers**, please use this format;
```markdown
## {version}
### Added
- {lists of added}

### Updated
- {lists of updated}

### Fixed
- {lists of fixed}

### Removed
- {lists of removed}

### Misc
- {lists of misc}
```
