this is where a human readable documents about this project

- high level documentation, not a deep technical document.
- used as referenced for implementing features.
- readable by user, future developer, or PM

# Workflow
1. [design canvas](https://claude.ai/artifact/CSWZV7db8gdscf19q3kQzZ): the UI reference. Design changes are made there first
2. this doc `docs/*`: synthesized from the canvas and developer's feedback. may explain non visual requirement that cannot be described in the canvas
3. `src` and `src-tauri`: implements the canvas and `docs`

# Sync
- if user ask to sync design, read the canvas and compare it against this `docs` dir.
- try to get the design diff from below LAST COMMIT SYNC to current HEAD
- docs reference can also be a document and other sources other than the canvas
- you must inform any conflicting requirement and adjust docs as needed, preventing future agent confusion



## LAST COMMIT SYNC
```
9d325fa
```
> update this part after sync
