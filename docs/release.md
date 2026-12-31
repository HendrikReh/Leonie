# Releasing a version

The app, the page and the profile are public. Publish only on the owner's explicit request, and treat every pushed commit, picture and text as public.

## Prepare

1. Raise `version` in `Cargo.toml` and run `cargo check` so that `Cargo.lock` follows.
2. Begin `CHANGELOG.md` with a dated section `## 0.9.1 · 24.01.2027` in German. Name what is still unverified.
3. Update the [player guide](anleitung.md), `pages/help.html` and the version and links in `pages/index.html`.
4. Refresh the pictures with `just pages` when the game looks different. The script uses disposable profiles. Look at every picture before committing it.
5. Run `just verify-local`, `just test-profiles`, `just test-paths` and `cargo audit`.
6. Commit. The release refuses a dirty checkout, a missing changelog section and an existing tag.

## Build

`just package` builds `target/package/Leonie & Ina.app` for this Mac. `just release` does the same with a Developer ID signature, sends the app to Apple for notarization and writes the ZIP. It uploads nothing to GitHub. The certificate stays in the keychain. The notary credentials need one setup with `xcrun notarytool store-credentials`, and `NOTARY_PROFILE` selects another profile.

[tools/package.py](../tools/package.py) holds the list of runtime files. It fails on an unexpected or missing file, on a path of the build machine inside the program and on playtest code. Voices, music, sounds and signs are part of the program. Library licenses come from [tools/notices.py](../tools/notices.py).

Start the finished app once outside the checkout with an empty home folder, so that the family save stays untouched:

```bash
HOME="$(mktemp -d)" "target/package/Leonie & Ina.app/Contents/MacOS/Leonie"
```

The packaged app accepts no `LEONIE_DATA_DIR`. It uses the same save folder as `Mein Kinderzimmer.command`.

## Publish

1. Push `master`. The workflow [pages.yml](../.github/workflows/pages.yml) publishes `pages/` when something in it changed.
2. Tag the released commit `v<version>`, push the tag and create the GitHub release with the ZIP and its SHA-256.
3. Download the ZIP from GitHub, compare the checksum and check it with `spctl --assess --type execute --verbose`.
4. Open the page and follow each link.
5. Update the entry in the GitHub profile when the short description changed.

Beads stay local. `bd dolt push` would publish the private notes together with the repository.
