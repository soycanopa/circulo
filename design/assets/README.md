# Assets

Images and SVGs that only the designs use. Images added in Elyx are saved here.

`workspaces/` holds the filled icons a workspace can use: `dot`, `home` and `briefcase` are ours, the rest is Iconoir (MIT, see `icons/LICENSE`).

The app's own icons stay in `crates/ui/assets/icons/`, and designs can import
them from there: `import "crates/ui/assets/icons/folder.svg" as folderIcon`.
