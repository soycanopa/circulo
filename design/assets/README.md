# Assets

Images and SVGs that only the designs use. Images added in Elyx are saved here.

`workspaces/` holds the filled icons a workspace can use: `dot`, `home` and `briefcase` are ours, the rest is Iconoir (MIT, see `icons/LICENSE`).

`profile/` holds an example year for the profile page; the app draws the real one.

`menubar/` holds the menu bar icon's states, 18 by 18 and in one colour, drawn for Circulo.

`folder/` holds the workspace folder's back, front and edge, drawn for Circulo.

The app's own icons stay in `crates/ui/assets/icons/`, and designs can import
them from there: `import "crates/ui/assets/icons/folder.svg" as folderIcon`.
