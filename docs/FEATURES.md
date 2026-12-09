# Feature status

Implemented: Rust native desktop UI; Mac-inspired graphite/lime design; Windows
dark caption/backdrop where supported; input-driven hover/selection transitions;
reduced-motion support; local vault; nested note listing; filenames filter; create,
rename and recoverable trash; editable Pages blocks; Markdown, Split and Preview;
selection formatting; code fences; conservative cURL formatting; JavaScript,
TypeScript, Java, Kotlin, JSON and URL colors; theme-aware code; clipboard PNG
attachments; existing local images; autosave; prior page revisions and restore.

Not implemented: full inline attributed-text editor; image drag/resize; pasting
Explorer file-image objects; vault-wide content search; external edit merging;
file watching; Mermaid rendering; source side-by-side diff/history comparisons;
focus sprints; task dashboard; HTML/PDF export; Mac global capture shortcuts;
Cloud/iCloud sync or a Mac private-settings importer. Normal Markdown remains
portable, with attachments copied along with notes.

Windows clipboard behavior, display scaling, native file dialogs and visual
polish should be reviewed directly on your Windows computer. No measured speedup
or complete feature parity is claimed for this preview.
