# Personal source build

Branch: `personal/local-customizations`. Upstream base: `13de858d5cfb8dd2ad0220d68f43d0e925769cff` (workspace 0.21.0).

Updates are reviewed centrally; installed binaries change only with owner approval.
No startup/manual updater, update popup or self-update helper is active. The old update
command remains an inert compatibility handler. Active Discord links are removed from
About and the macOS menu. There is no account button to remove in this revision.
Attribution, licenses and contributors remain intact.

After an approved upstream merge, run the centralized policy checker and
`cargo test -p cadcraft-ui-egui centrally_managed_updates`, plus the workspace checks.
Build both native binaries from the resulting pinned commit and retain provenance/hashes.
