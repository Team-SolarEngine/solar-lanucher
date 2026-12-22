# Summary

<!--
If you're doing a Feature/Bug PR, focus on `Feature/Bug PR`.

If you're doing a Localization PR, focus on `Localization PR`.
-->

## Changes
- [ Place your changes here... ]

## Testing
This proves that you have done testing for the app so in the future, it does not break.

### Feature/Bug PR
- [ ] `pnpm run tauri build` and compiles without issues.
- [ ] Rummaging through the app trying to bug it.
- [ ] Testing other localization and using `python scripts/add_localization`.

### Localization PR
- [ ] I added my language with my language code and thumbnail from [wikipedia](https://www.wikipedia.org/) in `LocalizationMenu.svelte`. (Only for translations that hasn't had one.)

## Checklist
A list of checklist before you do a pull request.

### Feature/Bug PR
- [ ] Updated `CHANGELOGS.md` for contributors and users.
- [ ] I followed `CONTRIBUTING.md`.
- [ ] My commits names make sense.
- [ ] Secrets or unrelated changes is not included.

### Localization PR
- [ ] Checking for empty keys by doing `CTRL` + `F` and doing `''` and `""` to check if there's any empty values.
- [ ] The wording is the same as the english localization. (eg; `Active terminal` -> `Aktif terminal`.)
- [ ] I did not touch any other languages except my own language.

## Screenshots or recordings.
<!-- If not available, then put "Not available", and explain why. -->